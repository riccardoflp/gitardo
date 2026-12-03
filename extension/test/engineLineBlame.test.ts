/**
 * `read/review.line-blame` asked as the review of the conflicts asks it (protocol 1.16, milestone M53): the lines of
 * each version of a conflict of a merge, each with who last changed it, found again by the hint of a line shown.
 */
import * as fs from 'node:fs';
import * as path from 'node:path';
import { describe, expect, it } from 'vitest';
import { conflictPlans } from '../src/engine/conflictPlans';
import { Reads } from '../src/engine/reads';
import { blameOf, type ShownConflict } from '../src/shared/lineBlame';
import { proposalLines } from '../src/shared/proposalLines';
import { fingerprint, reviewFiles } from '../src/shared/review';
import { git } from './git';
import { built, cleanUpAfterEach, client, commitFile, repository } from './engine/harness';

cleanUpAfterEach();

describe.skipIf(!built)('Who last changed the lines of a conflict, through the engine', { timeout: 60_000 }, () => {
  it('answers the lines of each version of a conflict of a merge, and the hint of a line proposed finds its commit', async () => {
    const root = await repository();
    await commitFile(root, 'one.txt', 'a\nb\nc\nd\n', 'Add the files');
    await git(root, ['checkout', '--quiet', '-b', 'feature/map-view']);
    await commitFile(root, 'one.txt', 'a\nb\nC\nd\n', 'Draw the map');
    await git(root, ['checkout', '--quiet', 'main']);
    await commitFile(root, 'one.txt', 'a\nB\nc\nd\n', 'Fix the parser');
    await git(root, ['merge', 'feature/map-view']).catch(() => undefined);
    expect(fs.readFileSync(path.join(root, 'one.txt'), 'utf8')).toContain('<<<<<<<');

    const reads = new Reads(() => client());
    const [plan] = await conflictPlans(reads, { root }, ['one.txt']);
    const print = fingerprint(plan.text, plan.conflicts[0]);
    const summaries = async (version: 'current' | 'incoming' | 'base') =>
      (await reads.reviewLineBlame({ root }, 'one.txt', print, version)).lines.map((line) => [line.text, line.blame?.summary ?? null]);
    expect(await summaries('current')).toEqual([
      ['B', 'Fix the parser'],
      ['c', 'Add the files'],
    ]);
    expect(await summaries('incoming')).toEqual([
      ['b', 'Add the files'],
      ['C', 'Draw the map'],
    ]);
    expect(await summaries('base')).toEqual([
      ['b', 'Add the files'],
      ['c', 'Add the files'],
    ]);
    expect((await reads.reviewLineBlame({ root }, 'one.txt', '0000000000000000', 'current')).lines).toEqual([]);

    // The rules propose `B` and `C`: the second line proposed comes from the incoming side, and is its second line.
    const asked = { answer: () => undefined, asking: () => undefined };
    const [conflict] = reviewFiles([plan], true, asked)[0].conflicts;
    expect(conflict.proposal?.text).toBe('B\nC\n');
    const shown: ShownConflict = {
      regionAbove: conflict.line - 1 - (conflict.proposal?.from ?? conflict.line - 1),
      lines: proposalLines(conflict.region.ours, conflict.region.theirs, conflict.proposal?.text ?? '', conflict.base),
    };
    const incoming = await reads.reviewLineBlame({ root }, 'one.txt', print, 'incoming');
    const blame = blameOf({ part: 'proposed', index: 1 }, 'C', shown, incoming);
    expect(blame?.summary).toBe('Draw the map');
    expect(blame?.author).toBe('Gitardo Test');
    expect(blame?.hash).toBe((await git(root, ['rev-parse', 'feature/map-view'])).stdout.trim());
  });
});
