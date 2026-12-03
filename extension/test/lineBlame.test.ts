/**
 * What the hint of a line of a conflict says, and which of the lines the engine answered a line shown is
 * (`review.line-blame`, D95): the unit tests of `src/shared/lineBlame.ts`, with no engine.
 */
import { describe, expect, it } from 'vitest';
import { blameOf, fullDate, hintWords, spotOf, takenOutBy, versionOf, type LineCommit, type ShownConflict, type VersionLines } from '../src/shared/lineBlame';
import { proposalLines } from '../src/shared/proposalLines';

const HASH = 'abc1234def5678900000000000000000000000ff';
/** A commit of Ann Lee, three days before the moment the tests say the dates from. */
const NOW = 1_800_000_000;
const ann: LineCommit = { hash: HASH, author: 'Ann Lee', date: NOW - 3 * 86400, summary: 'Fix the parser' };
const bo: LineCommit = { hash: 'b'.repeat(40), author: 'Bo Chen', date: NOW - 3600, summary: 'Draw the map' };
const first: LineCommit = { hash: 'f'.repeat(40), author: 'Test Author', date: NOW - 400 * 86400, summary: 'Add the files' };

/**
 * A conflict whose stretch is `keep / mine 1 / mine 2 / below` on the current side and `keep / theirs / below` on the
 * incoming one, over `keep / old / below`, one line of it above the markers; the rules propose all of it.
 */
const current: VersionLines = { above: 1, lines: [first, ann, ann, first].map((blame, index) => ({ text: ['keep', 'mine 1', 'mine 2', 'below'][index], blame })) };
const incoming: VersionLines = { above: 1, lines: [first, bo, first].map((blame, index) => ({ text: ['keep', 'theirs', 'below'][index], blame })) };
const base: VersionLines = { above: 0, lines: ['keep', 'old', 'below'].map((text) => ({ text, blame: first })) };

/** The conflict with a proposal that takes the place of the whole stretch, or of the markers alone. */
function shown(proposed: string, whole: boolean): ShownConflict {
  const [ours, theirs] = whole ? ['keep\nmine 1\nmine 2\nbelow\n', 'keep\ntheirs\nbelow\n'] : ['mine 1\nmine 2\n', 'theirs\n'];
  return { regionAbove: whole ? 1 : 0, lines: proposalLines(ours, theirs, proposed, 'keep\nold\nbelow\n') };
}

describe('Where a line shown of a conflict is', () => {
  const whole = shown('keep\nmine 1\ntheirs\nold\nwritten();\n\nbelow\n', true);

  it('asks the version a line proposed comes from, the current one for a line of both sides, and none for a new line', () => {
    const version = (index: number) => versionOf({ part: 'proposed', index }, whole);
    expect([0, 1, 2, 3, 4, 5].map(version)).toEqual(['current', 'current', 'incoming', 'base', null, null]);
  });

  it('asks the side for its lines, and the base for a line the side took out and for a line of the base', () => {
    expect(versionOf({ part: 'column', side: 'theirs', index: 0 }, whole)).toBe('incoming');
    expect(versionOf({ part: 'side', side: 'ours', index: 0 }, whole)).toBe('current');
    expect(versionOf({ part: 'change', side: 'ours', kind: 'added', index: 1 }, whole)).toBe('current');
    expect(versionOf({ part: 'change', side: 'ours', kind: 'removed', index: 1 }, whole)).toBe('base');
    expect(versionOf({ part: 'base', index: 1 }, whole)).toBe('base');
  });

  it('finds a line proposed where it was paired, and a line of the base by its text', () => {
    expect(blameOf({ part: 'proposed', index: 1 }, 'mine 1', whole, current)).toBe(ann);
    expect(blameOf({ part: 'proposed', index: 0 }, 'keep', whole, current)).toBe(first);
    expect(blameOf({ part: 'proposed', index: 2 }, 'theirs', whole, incoming)).toBe(bo);
    expect(blameOf({ part: 'proposed', index: 3 }, 'old', whole, base)).toBe(first);
    expect(blameOf({ part: 'proposed', index: 4 }, 'written();', whole, current)).toBeNull();
  });

  it('counts the lines of a column from the start of what the proposal takes the place of', () => {
    expect(spotOf({ part: 'column', side: 'ours', index: 2 }, 'mine 2', whole, current)).toBe(2);
    // A proposal of the AI takes the place of the markers alone: the first line of the column is the first between them.
    const between = shown('mine 1\ntheirs\n', false);
    expect(spotOf({ part: 'column', side: 'ours', index: 0 }, 'mine 1', between, current)).toBe(1);
    expect(spotOf({ part: 'proposed', index: 1 }, 'theirs', between, incoming)).toBe(1);
    expect(spotOf({ part: 'side', side: 'theirs', index: 0 }, 'theirs', between, incoming)).toBe(1);
  });

  it('takes a line of what a side changed and a line of the base by its own place', () => {
    expect(blameOf({ part: 'change', side: 'ours', kind: 'added', index: 2 }, 'mine 2', whole, current)).toBe(ann);
    expect(blameOf({ part: 'change', side: 'ours', kind: 'removed', index: 1 }, 'old', whole, base)).toBe(first);
    expect(blameOf({ part: 'base', index: 2 }, 'below', whole, base)).toBe(first);
  });

  it('says nothing of a line the version has otherwise, of one past its lines, and before the engine answered', () => {
    expect(blameOf({ part: 'column', side: 'ours', index: 1 }, 'edited since', whole, current)).toBeNull();
    expect(blameOf({ part: 'column', side: 'ours', index: 9 }, 'mine 1', whole, current)).toBeNull();
    expect(blameOf({ part: 'column', side: 'ours', index: 1 }, 'mine 1', whole, null)).toBeNull();
    // After a stash applied the incoming side is in no commit: its lines come with no blame.
    const stash: VersionLines = { above: 0, lines: [{ text: 'theirs', blame: null }] };
    expect(blameOf({ part: 'side', side: 'theirs', index: 0 }, 'theirs', shown('theirs\n', false), stash)).toBeNull();
  });

  it('leaves a line proposed that its version has twice without a place', () => {
    const twice: VersionLines = { above: 0, lines: ['}', 'x', '}'].map((text) => ({ text, blame: ann })) };
    const unpaired: ShownConflict = { regionAbove: 0, lines: { origins: ['ours'], fromOurs: [], toTheirs: [] } };
    expect(spotOf({ part: 'proposed', index: 0 }, '}', unpaired, twice)).toBeNull();
    expect(spotOf({ part: 'proposed', index: 0 }, 'x', unpaired, twice)).toBe(1);
  });
});

describe('What the hint of a line says', () => {
  it('says who last changed a line of a side, how long ago and with which commit, and links to it in the graph', () => {
    expect(hintWords(null, ann, NOW)).toEqual({
      first: null,
      said: 'Ann Lee, 3 days ago • Fix the parser',
      dated: `${fullDate(ann.date)} · abc1234`,
      link: 'Show abc1234 in the graph',
      hash: HASH,
    });
    expect(fullDate(1_735_689_660)).toBe('Jan 1, 2025, 00:01 UTC');
  });

  it('says where a line proposed comes from first, and its blame under it', () => {
    const words = hintWords('From feature/map-view', bo, NOW);
    expect([words.first, words.said]).toEqual(['From feature/map-view', 'Bo Chen, 1 hour ago • Draw the map']);
  });

  it('says of a new line that it is new, and nothing else', () => {
    expect(hintWords('New: neither side has this line', null, NOW)).toEqual({ first: 'New: neither side has this line', said: null, dated: null, link: null, hash: null });
  });

  it('says which side took a line out, and under it who had written the line', () => {
    const words = hintWords(takenOutBy('main'), first, NOW);
    expect([words.first, words.said]).toEqual(['Taken out by main', 'Test Author, 1 year ago • Add the files']);
  });

  it('says nothing of a line of a side with no blame', () => {
    expect(hintWords(null, null, NOW)).toEqual({ first: null, said: null, dated: null, link: null, hash: null });
  });
});
