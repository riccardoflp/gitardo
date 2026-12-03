/**
 * Milestone M57 as the extension runs it on Gitardo's engine: **Explain with AI** on a commit and the draft of release
 * notes of a branch, from the entry of a menu to the follow-up that opens the tab and to `read/explain.ask`, which asks
 * a fake language model in VS Code's place.
 */
import { describe, expect, it } from 'vitest';
import { engineRuns } from '../src/engine/actions';
import type { FollowUp, LanguageModelRequest, LanguageModelResult } from '../src/engine/messages';
import type { ExplainTarget } from '../src/shared/explain';
import { git } from './git';
import { answering, built, choice, cleanUpAfterEach, client, commitFile, engineState, memoryLog, repository } from './engine/harness';
import { engineSettings } from '../src/engine/settings';

cleanUpAfterEach();

/** A language model that answers every question with the same text, in two pieces, and keeps what it was asked. */
function fakeModel(answer: string, refused?: string) {
  const asked: LanguageModelRequest[] = [];
  return {
    asked,
    languageModels: async () => [{ id: 'fast', name: 'Fast model' }],
    languageModel: async (request: LanguageModelRequest, onText: ((text: string) => void) | undefined): Promise<LanguageModelResult> => {
      asked.push(request);
      if (refused) return { refused };
      onText?.(answer.slice(0, Math.floor(answer.length / 2)));
      onText?.(answer);
      return { text: answer, model: 'Fast model' };
    },
  };
}

/** `main`, and `feature` with two commits above it, checked out. */
async function branched(): Promise<string> {
  const root = await repository();
  await git(root, ['switch', '--quiet', '-c', 'feature']);
  await commitFile(root, 'parser.rs', 'fn parse() {}\n', 'Add the parser');
  await commitFile(root, 'notes.md', 'JSON\n', 'Say what it reads');
  return root;
}

const commitOf = async (root: string, ref: string) => (await git(root, ['rev-parse', ref])).stdout.trim();
const settings = () => engineSettings({}, new Set(), {}, 0);
const explained = (followUps: FollowUp[]) => (followUps.find((followUp) => followUp.kind === 'explain') as { target: ExplainTarget } | undefined)?.target;

describe.skipIf(!built)('Explain with AI, through the engine', { timeout: 120_000 }, () => {
  it('opens the tab on a commit with Explain with AI, asks the first model once and answers its Markdown with what was sent', async () => {
    const root = await branched();
    const head = await commitOf(root, 'HEAD');
    const before = (await git(root, ['reflog', '--all'])).stdout;
    const model = fakeModel('```markdown\nSays what the parser reads.\n```');
    const engine = client(memoryLog(), settings(), model);
    const runs = engineRuns({ kind: 'explain', on: { commits: [head] } }, await engineState(root));
    const [{ feature, target }] = runs!;
    const asker = answering({});
    const { finished, followUps } = await engine.runFeature({ repository: root, feature, target, answers: {} }, asker);
    expect(finished.kind, JSON.stringify(finished)).toBe('ran');
    expect(asker.confirmed).toHaveLength(0);
    const opened = explained(followUps);
    expect(opened).toEqual({ title: `Commit ${head.slice(0, 7)}`, asks: 'changes', subject: { kind: 'commits', commits: [head] } });
    expect(model.asked).toHaveLength(0);
    const shown: string[] = [];
    const answer = await engine.askExplain(root, opened!, (text) => shown.push(text));
    expect(model.asked).toHaveLength(1);
    expect(model.asked[0]).toMatchObject({ purpose: 'explain', model: null, effort: null });
    const prompt = model.asked[0].messages[0].text;
    expect(prompt).toContain('Say what it reads');
    expect(prompt).toContain('+JSON');
    expect(prompt).not.toContain('Add the parser');
    expect(shown.at(-1)).toBe('```markdown\nSays what the parser reads.\n```');
    expect(answer).toMatchObject({ kind: 'answered', markdown: 'Says what the parser reads.', model: 'Fast model', sent: { commits: 1, hasMoreCommits: false } });
    expect((await git(root, ['reflog', '--all'])).stdout).toBe(before);
    expect((await git(root, ['status', '--porcelain'])).stdout).toBe('');
  });

  it('asks where a branch started with main first, and drafts the release notes of its two commits', async () => {
    const root = await branched();
    const model = fakeModel('### Added\n\n- A parser of JSON.');
    const engine = client(memoryLog(), settings(), model);
    const runs = engineRuns({ kind: 'explain', on: { branch: 'feature' }, notes: true }, await engineState(root));
    const [{ feature, target }] = runs!;
    const asker = answering({ 'explain.since': (question) => question.default ?? choice('refs/heads/main')() });
    const { finished, followUps } = await engine.runFeature({ repository: root, feature, target, answers: {} }, asker);
    expect(finished.kind, JSON.stringify(finished)).toBe('ran');
    expect(asker.asked.map((question) => [question.title, question.default])).toEqual([
      ['Where feature started', { kind: 'choice', identifier: 'refs/heads/main' }],
    ]);
    const opened = explained(followUps);
    expect(opened).toMatchObject({ title: 'feature since main', asks: 'releaseNotes', subject: { kind: 'range', mode: 'sinceDiverged' } });
    const answer = await engine.askExplain(root, opened!, () => undefined);
    expect(model.asked[0].messages[0].text.startsWith('You draft the release notes of a project')).toBe(true);
    expect(answer).toMatchObject({ kind: 'answered', markdown: '### Added\n\n- A parser of JSON.', sent: { commits: 2 } });
  });

  it('says what VS Code refuses in its words, and asks no model when there is nothing to explain', async () => {
    const root = await branched();
    const [main, feature] = [await commitOf(root, 'main'), await commitOf(root, 'feature')];
    const none = 'No language model is available in VS Code. Install an extension that provides one, such as GitHub Copilot.';
    const model = fakeModel('', none);
    const engine = client(memoryLog(), settings(), model);
    const commit: ExplainTarget = { title: 'Commit', asks: 'changes', subject: { kind: 'commits', commits: [feature] } };
    expect(await engine.askExplain(root, commit, () => undefined)).toEqual({ kind: 'failed', message: none });
    const nothing: ExplainTarget = { title: 'main since feature', asks: 'changes', subject: { kind: 'range', from: feature, to: main, mode: 'sinceDiverged' } };
    expect(await engine.askExplain(root, nothing, () => undefined)).toEqual({
      kind: 'failed',
      message: 'There is nothing to explain: no commit and no change.',
    });
    expect(model.asked).toHaveLength(1);
  });
});
