import { describe, expect, it, vi } from 'vitest';
import { engineRuns, explainRun } from '../src/engine/actions';
import { type ExplainTarget, isOneCommit, markdownBlocks, otherQuestion, sentWords, spansOf, writtenBy } from '../src/shared/explain';
import type { Action, RepoState } from '../src/shared/protocol';

// The menus post what is chosen to the extension; here they are only read.
const posted = vi.hoisted(() => [] as unknown[]);
vi.mock('../src/webview/vscode', () => ({ post: (message: unknown) => posted.push(message) }));
const { explainEntries } = await import('../src/webview/menus');

/** The words of the entries of a menu that are there. */
const labels = (entries: ReturnType<typeof explainEntries>) => entries.flatMap((entry) => (entry && entry !== 'separator' ? [entry.label] : []));

describe('What the tab of an explanation says was sent (explain.page)', () => {
  it('says the commits and the characters of the diff, with the language model of VS Code in place of the AI provider', () => {
    expect(sentWords({ commits: 1, hasMoreCommits: false, diffCharacters: 2310, diffSent: 2310 })).toBe(
      'Sent to the language model of VS Code: the message of 1 commit and its diff, 2,310 characters.',
    );
    expect(sentWords({ commits: 3, hasMoreCommits: false, diffCharacters: 12400, diffSent: 12400 })).toBe(
      'Sent to the language model of VS Code: the messages of 3 commits and their diff, 12,400 characters.',
    );
  });

  it('says that a diff was cut, and that older commits were left out', () => {
    expect(sentWords({ commits: 3, hasMoreCommits: false, diffCharacters: 152311, diffSent: 40000 })).toBe(
      'Sent to the language model of VS Code: the messages of 3 commits and the first 40,000 of the 152,311 characters of their diff.',
    );
    expect(sentWords({ commits: 100, hasMoreCommits: true, diffCharacters: 10, diffSent: 10 })).toContain('the messages of the newest 100 commits and their diff');
  });

  it('names the model that wrote the answer, and says it can be wrong', () => {
    expect(writtenBy('Fast model')).toBe('Written by Fast model from what was sent. It can be wrong: check it against the changes.');
  });
});

describe('The Markdown of an answer, read into what the tab draws (explain.page)', () => {
  it('reads a sentence, a list with bold and code, and a heading of release notes', () => {
    const blocks = markdownBlocks('Adds a **parser**.\n\n- `parser.rs` parses\n  the input.\n- The notes say so.\n\n### Added\n\n1. One\n2. Two');
    expect(blocks).toEqual([
      { kind: 'paragraph', spans: [{ text: 'Adds a ' }, { text: 'parser', bold: true }, { text: '.' }] },
      {
        kind: 'list',
        ordered: false,
        items: [[{ text: 'parser.rs', code: true }, { text: ' parses' }, { text: ' ' }, { text: 'the input.' }], [{ text: 'The notes say so.' }]],
      },
      { kind: 'heading', level: 3, spans: [{ text: 'Added' }] },
      { kind: 'list', ordered: true, items: [[{ text: 'One' }], [{ text: 'Two' }]] },
    ]);
  });

  it('keeps what a model writes as HTML as text, and links only to addresses of the web', () => {
    expect(spansOf('<img src=x onerror=alert(1)> and [docs](https://example.com/a) and [bad](javascript:alert(1))')).toEqual([
      { text: '<img src=x onerror=alert(1)> and ' },
      { text: 'docs', href: 'https://example.com/a' },
      { text: ' and [bad](javascript:alert(1))' },
    ]);
  });

  it('shows a block of code whose fence has not closed yet, while the answer comes', () => {
    expect(markdownBlocks('So:\n```rust\nfn parse() {}')).toEqual([
      { kind: 'paragraph', spans: [{ text: 'So:' }] },
      { kind: 'code', text: 'fn parse() {}' },
    ]);
  });
});

describe('Explain with AI in the menus (explain.changes, explain.release-notes)', () => {
  const rows = [{ hash: 'c3' }, { hash: 'b2' }, { hash: 'a1' }] as RepoState['rows'];

  it('offers a commit Explain with AI alone, and commits selected the draft of release notes too', () => {
    expect(labels(explainEntries({ commits: ['a1'] }))).toEqual(['Explain with AI']);
    expect(labels(explainEntries({ commits: ['a1', 'b2'] }))).toEqual(['Explain with AI', 'Draft release notes with AI']);
  });

  it('offers a branch and a remote branch both, with the dots of an entry that asks first', () => {
    for (const on of [{ branch: 'feature' }, { remoteBranch: 'origin/feature' }]) {
      expect(labels(explainEntries(on))).toEqual(['Explain with AI…', 'Draft release notes with AI…']);
    }
  });

  it('posts the action of the entry chosen, which runs the operation of the engine on the commits newest first', () => {
    posted.length = 0;
    const [, notes] = explainEntries({ commits: ['a1', 'c3'] });
    if (notes && notes !== 'separator') notes.run?.();
    const action: Action = { kind: 'explain', on: { commits: ['a1', 'c3'] }, notes: true };
    expect(posted).toEqual([{ type: 'action', action }]);
    expect(engineRuns(action, { rows } as RepoState)).toEqual([{ feature: 'explain.release-notes', target: { kind: 'commits', commits: ['c3', 'a1'] } }]);
  });

  it('runs explain.changes on one commit, on a branch and on a remote branch', () => {
    expect(explainRun({ commits: ['a1'] }, false, rows)).toEqual({ feature: 'explain.changes', target: { kind: 'commit', commit: 'a1' } });
    expect(explainRun({ branch: 'feature' }, false, rows)).toEqual({ feature: 'explain.changes', target: { kind: 'branch', name: 'feature' } });
    expect(explainRun({ remoteBranch: 'origin/feature' }, true, rows)).toEqual({
      feature: 'explain.release-notes',
      target: { kind: 'remoteBranch', name: 'origin/feature' },
    });
  });
});

describe('The other question of the same commits (explain.page)', () => {
  const range: ExplainTarget = { title: 'feature since main', asks: 'changes', subject: { kind: 'range', from: 'a', to: 'b', mode: 'sinceDiverged' } };

  it('asks the release notes of what was explained, and what the notes were drafted of does', () => {
    expect(otherQuestion(range)).toEqual({ ...range, asks: 'releaseNotes' });
    expect(otherQuestion(otherQuestion(range))).toEqual(range);
  });

  it('is not offered for one commit', () => {
    expect(isOneCommit({ kind: 'commits', commits: ['a'] })).toBe(true);
    expect(isOneCommit({ kind: 'commits', commits: ['a', 'b'] })).toBe(false);
    expect(isOneCommit(range.subject)).toBe(false);
  });
});
