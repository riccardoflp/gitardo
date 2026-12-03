/**
 * What the hint of a line of a side says in the Flow Merge, and which of the lines the engine answered a line of a
 * pane is (`merge-view.line-blame`, D96): the unit tests of the runs of `src/shared/lineBlame.ts`, with no engine.
 */
import { describe, expect, it } from 'vitest';
import { hintWords, runBlameOf, runHas, type LineCommit, type RunLines } from '../src/shared/lineBlame';

const HASH = 'abc1234def5678900000000000000000000000ff';
/** A commit of Ann Lee, three days before the moment the tests say the dates from. */
const NOW = 1_800_000_000;
const ann: LineCommit = { hash: HASH, author: 'Ann Lee', date: NOW - 3 * 86400, summary: 'Fix the parser' };
const first: LineCommit = { hash: 'f'.repeat(40), author: 'Test Author', date: NOW - 400 * 86400, summary: 'Add the files' };

/** Lines 201 to 204 of a version, the second of them Ann Lee's and the last in no commit as it is shown. */
const run: RunLines = {
  first: 201,
  lines: [
    { text: 'keep', blame: first },
    { text: '  mine', blame: ann },
    { text: 'below', blame: first },
    { text: 'not committed so', blame: null },
  ],
};

describe('Who last changed a line of a pane of the Flow Merge', () => {
  it('says who last changed a line of a side in the words of the hint of the review, and links to its commit in the graph', () => {
    const words = hintWords(null, runBlameOf(202, 'mine', [run]), NOW);
    expect(words.first).toBeNull();
    expect(words.said).toBe('Ann Lee, 3 days ago • Fix the parser');
    expect(words.dated).toMatch(/ UTC · abc1234$/);
    expect(words.link).toBe('Show abc1234 in the graph');
    expect(words.hash).toBe(HASH);
  });

  it('finds a line in the run that has it, by its place in the version', () => {
    const earlier: RunLines = { first: 1, lines: [{ text: 'keep', blame: ann }] };
    expect(runBlameOf(201, 'keep', [earlier, run])).toBe(first);
    expect(runBlameOf(1, 'keep', [earlier, run])).toBe(ann);
    expect(runHas(run, 204) && !runHas(run, 205) && !runHas(run, 200)).toBe(true);
  });

  it('says nothing of a line no run has, of one with no blame, and of one the pane shows with another text', () => {
    expect(runBlameOf(205, 'keep', [run])).toBeNull();
    expect(runBlameOf(204, 'not committed so', [run])).toBeNull();
    expect(runBlameOf(202, 'theirs', [run])).toBeNull();
    expect(runBlameOf(202, 'mine', [])).toBeNull();
    expect(hintWords(null, null, NOW).said).toBeNull();
  });
});
