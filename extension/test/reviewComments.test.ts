/**
 * The review comments of a pull request on the lines of the diffs of the tab of a commit
 * (`github.place-review-comments`, `github.review-comments`): which threads are on which lines, and what the hint of a
 * mark says. Nothing is asked of GitHub.
 */
import { describe, expect, it } from 'vitest';
import { type ReviewComments, type ReviewThread, type ThreadSide, hunkLines, placeReviewComments, placedInHunks, reviewHint } from '../src/shared/reviewComments';

const A = 'a'.repeat(40);
const B = 'b'.repeat(40);

const thread = (path: string, side: ThreadSide, line: number, lineText: string, more: Partial<ReviewThread> = {}): ReviewThread => ({
  path,
  side,
  line,
  lineText,
  isResolved: false,
  isOutdated: false,
  comments: [{ author: 'ada', body: 'Why?', createdAt: 9, url: 'https://github.com/owner/app/pull/3#discussion_r1' }],
  ...more,
});

const review = (threads: ReviewThread[]): ReviewComments => ({ commits: [A], threads });

const HUNKS = [{ header: '@@ -1,2 +1,2 @@ fn a() {', lines: [' fn a() {', '-    old();', '+    let b = 2;', '\\ No newline at end of file'] }];

describe('The lines the review comments are on (github.place-review-comments)', () => {
  it('reads the text of each line of the hunks by the number it has before and after', () => {
    const texts = hunkLines(HUNKS);
    expect([...texts.old]).toEqual([
      [1, 'fn a() {'],
      [2, '    old();'],
    ]);
    expect(texts.new.get(2)).toBe('    let b = 2;');
  });

  it('places a thread on its line when the line has its text, on its own side, and nowhere otherwise', () => {
    const threads = [
      thread('src/a.rs', 'new', 2, '    let b = 2;'),
      thread('src/a.rs', 'old', 2, '    old();\r'),
      thread('src/a.rs', 'new', 2, 'another line'),
      thread('src/a.rs', 'new', 9, '    let b = 2;'),
      thread('src/b.rs', 'new', 2, '    let b = 2;'),
    ];
    const placed = placedInHunks({ comments: review(threads), versions: [B, A] }, ['src/a.rs', 'src/a.rs'], HUNKS);
    expect(placed.map((each) => [threads.indexOf(each.thread), each.side, each.line])).toEqual([
      [0, 'new', 2],
      [1, 'old', 2],
    ]);
  });

  it('finds each side of a renamed file by its own path', () => {
    const threads = [thread('new.rs', 'new', 1, 'fn a() {'), thread('old.rs', 'old', 1, 'fn a() {'), thread('old.rs', 'new', 1, 'fn a() {')];
    const placed = placedInHunks({ comments: review(threads), versions: [B, A] }, ['old.rs', 'new.rs'], HUNKS);
    expect(placed.map((each) => threads.indexOf(each.thread))).toEqual([0, 1]);
  });

  it('places nothing in a tab between commits that are not of the pull request', () => {
    const comments = review([thread('a.rs', 'new', 1, 'same();')]);
    const places = (versions: readonly [string | null, string | null]) => placeReviewComments({ review: comments, versions, paths: ['a.rs', 'a.rs'], lineText: () => 'same();' });
    expect(places([B, 'c'.repeat(40)])).toEqual([]);
    expect(places([null, null])).toEqual([]);
    expect(places([B, A])).toHaveLength(1);
    expect(places([B, 'live'])).toHaveLength(1);
  });
});

describe('The hint of the mark of a line (github.review-comments)', () => {
  it('says each comment with its author and its date, the state of the thread first, and the click last', () => {
    const long = Array.from({ length: 14 }, (_, index) => `line ${index + 1}`).join('\n');
    const threads = [thread('a.rs', 'new', 1, 'x', { isResolved: true, isOutdated: true }), thread('a.rs', 'new', 1, 'x', { comments: [{ author: 'bob', body: long, createdAt: 10, url: 'https://github.com/x' }] })];
    const hint = reviewHint(threads, (seconds) => `at ${seconds}`).split('\n');
    expect(hint.slice(0, 4)).toEqual(['Resolved · Outdated', 'ada · at 9', 'Why?', '']);
    expect(hint[4]).toBe('bob · at 10');
    expect(hint).toContain('line 12');
    expect(hint).not.toContain('line 13');
    expect(hint.at(-3)).toBe('…');
    expect(hint.at(-1)).toBe('Click to open it on GitHub');
  });
});
