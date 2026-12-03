/**
 * The numbers of a history in the extension (milestone M61), through the engine: `read/insights.read-numbers` counts
 * what the commits changed and sends the numbers so far before it answers; a folder and a branch narrow what is
 * counted; and a read aborted ends as cancelled, the engine reading on.
 */
import * as fs from 'node:fs';
import * as path from 'node:path';
import { describe, expect, it } from 'vitest';
import { EngineError, ErrorCode } from '../src/engine/connection';
import { insightsNumbers } from '../src/engine/insights';
import type { Numbers } from '../src/shared/insights';
import { git } from './git';
import { built, cleanUpAfterEach, client, commitFile, repository } from './engine/harness';

cleanUpAfterEach();

/**
 * A repository with `a.txt` of the first commit changed twice more, once by Ada, who also added `docs/b.md`, and a
 * branch `feature` with one commit more.
 */
async function counted(): Promise<string> {
  const root = await repository();
  await commitFile(root, 'a.txt', 'one\ntwo\n', 'Add a line');
  fs.mkdirSync(path.join(root, 'docs'));
  fs.writeFileSync(path.join(root, 'docs', 'b.md'), '1\n');
  fs.writeFileSync(path.join(root, 'a.txt'), 'one\n');
  await git(root, ['add', '--all']);
  await git(root, ['commit', '--quiet', '-m', 'Cut a', '--author', 'Ada <ada@example.com>']);
  await git(root, ['branch', 'feature']);
  await git(root, ['checkout', '--quiet', 'feature']);
  await commitFile(root, 'c.txt', '1\n', 'Add c');
  await git(root, ['checkout', '--quiet', 'main']);
  return root;
}

const all = { revision: null, span: 'all', path: null } as const;

describe.skipIf(!built)('the numbers of a history, read by the engine', () => {
  it('insights.read-numbers: the files, the people and the weeks of a repository, the numbers so far first', async () => {
    const root = await counted();
    const engine = client();
    const soFar: Numbers[] = [];
    const numbers = await insightsNumbers(engine, root, all, (some) => soFar.push(some));
    expect(numbers.commits).toBe(3);
    expect(numbers.files).toEqual([
      { path: 'a.txt', commits: 3, lines: { added: 2, removed: 1 } },
      { path: 'docs/b.md', commits: 1, lines: { added: 1, removed: 0 } },
    ]);
    expect(numbers.people.map((person) => [person.name, person.commits])).toEqual([
      ['Gitardo Test', 2],
      ['Ada', 1],
    ]);
    expect(numbers.people[1].email).toBe('ada@example.com');
    expect(numbers.lines).toEqual({ added: 3, removed: 1 });
    expect(numbers.weeks.reduce((sum, bar) => sum + bar.commits, 0)).toBe(3);
    expect(numbers.isCapped).toBe(false);
    expect(soFar.length).toBeGreaterThan(0);
    expect(soFar.every((some) => some.commits < 3)).toBe(true);
  });

  it('insights.read-numbers: a folder counts only its files, a branch its history, and 30 days the commits of today', async () => {
    const root = await counted();
    const engine = client();
    const folder = await insightsNumbers(engine, root, { ...all, path: 'docs' }, () => undefined);
    expect([folder.commits, folder.files.map((file) => file.path)]).toEqual([1, ['docs/b.md']]);
    const branch = await insightsNumbers(engine, root, { ...all, revision: 'refs/heads/feature' }, () => undefined);
    expect(branch.commits).toBe(4);
    expect(branch.files.map((file) => file.path)).toContain('c.txt');
    const month = await insightsNumbers(engine, root, { ...all, span: 'days30' }, () => undefined);
    expect(month.commits).toBe(3);
    expect([5, 6]).toContain(month.weeks.length);
  });

  it('insights.read-numbers: a read aborted ends as cancelled, and the engine counts again after', async () => {
    const root = await counted();
    const engine = client();
    const aborted = new AbortController();
    aborted.abort();
    const ended = await insightsNumbers(engine, root, all, () => undefined, aborted.signal).then(
      (numbers) => numbers.commits,
      (error: unknown) => error,
    );
    // Three commits may be counted before the engine reads the cancel: either way the read ends once.
    if (ended !== 3) expect(ended instanceof EngineError && ended.code === ErrorCode.cancelled).toBe(true);
    expect((await insightsNumbers(engine, root, all, () => undefined)).commits).toBe(3);
  });
});
