/**
 * `read/merge-view.line-blame` asked as the Flow Merge asks it (protocol 1.17, milestone M54): the lines of each
 * version of a file in conflict of a merge around a line, each with who last changed it, found again by the hint of a
 * line of a pane.
 */
import * as fs from 'node:fs';
import * as path from 'node:path';
import { describe, expect, it } from 'vitest';
import { Reads } from '../src/engine/reads';
import { hintWords, runBlameOf } from '../src/shared/lineBlame';
import { git } from './git';
import { built, cleanUpAfterEach, client, commitFile, repository } from './engine/harness';

cleanUpAfterEach();

describe.skipIf(!built)('Who last changed the lines of a version of a file in conflict, through the engine', { timeout: 60_000 }, () => {
  it('answers the lines of each version of a file in conflict of a merge, and the hint of a line of a pane finds its commit', async () => {
    const root = await repository();
    await commitFile(root, 'one.txt', 'a\nb\nc\nd\n', 'Add the files');
    await git(root, ['checkout', '--quiet', '-b', 'feature/map-view']);
    await commitFile(root, 'one.txt', 'a\nb\nC\nd\n', 'Draw the map');
    await git(root, ['checkout', '--quiet', 'main']);
    await commitFile(root, 'one.txt', 'a\nB\nc\nd\n', 'Fix the parser');
    await git(root, ['merge', 'feature/map-view']).catch(() => undefined);
    expect(fs.readFileSync(path.join(root, 'one.txt'), 'utf8')).toContain('<<<<<<<');

    const reads = new Reads(() => client());
    const summaries = async (version: 'current' | 'incoming' | 'base') =>
      (await reads.mergeLineBlame({ root }, 'one.txt', version, 2)).lines.map((line) => [line.text, line.blame?.summary ?? null]);
    expect(await summaries('current')).toEqual([
      ['a', 'Add the files'],
      ['B', 'Fix the parser'],
      ['c', 'Add the files'],
      ['d', 'Add the files'],
    ]);
    expect(await summaries('incoming')).toEqual([
      ['a', 'Add the files'],
      ['b', 'Add the files'],
      ['C', 'Draw the map'],
      ['d', 'Add the files'],
    ]);
    expect((await summaries('base')).map(([, summary]) => summary)).toEqual(Array(4).fill('Add the files'));
    expect(await reads.mergeLineBlame({ root }, 'one.txt', 'current', 40)).toEqual({ first: 0, lines: [] });

    // The third line of the pane of the incoming side, `C`.
    const incoming = await reads.mergeLineBlame({ root }, 'one.txt', 'incoming', 3);
    expect(incoming.first).toBe(1);
    const blame = runBlameOf(3, 'C', [incoming]);
    expect(blame?.author).toBe('Gitardo Test');
    expect(blame?.hash).toBe((await git(root, ['rev-parse', 'feature/map-view'])).stdout.trim());
    expect(hintWords(null, blame).said).toMatch(/^Gitardo Test, .+ • Draw the map$/);
  });
});
