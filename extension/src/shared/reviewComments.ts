/**
 * The review comments of a pull request (`github.read-review-comments`), in threads, each about a line of a file, and
 * which threads are on which lines of a file as a tab shows it (`github.place-review-comments`). The same rules as
 * `model::github` of the engine.
 */

/** The side of a diff a thread is on: the version before, or the version after. */
export type ThreadSide = 'old' | 'new';

/** A comment of a thread. */
export interface ReviewComment {
  author: string;
  body: string;
  /** When it was written, in seconds since 1970. */
  createdAt: number;
  url: string;
}

/** A thread of review comments: the first comment on a line, and the replies to it. */
export interface ReviewThread {
  path: string;
  side: ThreadSide;
  /** The number of its line in the file of its side, from 1. */
  line: number;
  /** The text of that line when the comment was written. */
  lineText: string;
  isResolved: boolean;
  isOutdated: boolean;
  comments: ReviewComment[];
}

/** The threads of review comments of a pull request, with its commits. */
export interface ReviewComments {
  commits: string[];
  threads: ReviewThread[];
}

/** A version a tab shows: `live` for the working tree, the index or what is checked out, a commit by its hash, or none. */
export type ShownVersion = 'live' | string | null;

/** A file as a tab shows it, and the threads of the pull request of the branch checked out. */
export interface CommentPlaces {
  review: ReviewComments;
  /** The versions compared: the old one, then the new one. */
  versions: readonly [ShownVersion, ShownVersion];
  /** The path of the file in the old version, then in the new one. */
  paths: readonly [string, string];
  /** The text of the line of a side that has a number, from 1; undefined when the tab does not show that line. */
  lineText(side: ThreadSide, line: number): string | undefined;
}

/** A thread on a line of a file shown. */
export interface PlacedThread {
  thread: ReviewThread;
  side: ThreadSide;
  line: number;
}

/** How many lines of a comment its hint says. */
export const COMMENT_LINES = 12;

/**
 * The threads that are on the lines of a file as a tab shows it: none unless it shows the working tree, the index, what
 * is checked out or a commit of the pull request; then each thread of the file on the line of its side that has its
 * number, when that line has the text the comment was written on, compared without the spaces at its end.
 */
export function placeReviewComments({ review, versions, paths, lineText }: CommentPlaces): PlacedThread[] {
  const isAbout = (version: ShownVersion) => version === 'live' || (version !== null && review.commits.includes(version));
  if (!isAbout(versions[0]) && !isAbout(versions[1])) return [];
  return review.threads.flatMap((thread) => {
    if (thread.path !== (thread.side === 'old' ? paths[0] : paths[1])) return [];
    const shown = lineText(thread.side, thread.line);
    return shown !== undefined && shown.trimEnd() === thread.lineText.trimEnd() ? [{ thread, side: thread.side, line: thread.line }] : [];
  });
}

/**
 * The hint of the mark of a line: each thread, **Resolved** or **Outdated** first when it is, then each comment as
 * `<author> · <date>` with the first lines of its text under it; then **Click to open it on GitHub**.
 */
export function reviewHint(threads: readonly ReviewThread[], date: (seconds: number) => string): string {
  const lines: string[] = [];
  for (const thread of threads) {
    const state = [thread.isResolved && 'Resolved', thread.isOutdated && 'Outdated'].filter(Boolean);
    if (state.length) lines.push(state.join(' · '));
    for (const comment of thread.comments) {
      const text = comment.body.split(/\r?\n/);
      lines.push(`${comment.author} · ${date(comment.createdAt)}`, ...text.slice(0, COMMENT_LINES));
      if (text.length > COMMENT_LINES) lines.push('…');
      lines.push('');
    }
  }
  lines.push('Click to open it on GitHub');
  return lines.join('\n');
}

/** The text of each line of the hunks of a diff, by the number it has before and after, without its sign. */
export function hunkLines(hunks: readonly { header: string; lines: readonly string[] }[]): Record<ThreadSide, Map<number, string>> {
  const texts = { old: new Map<number, string>(), new: new Map<number, string>() };
  for (const hunk of hunks) {
    const match = /^@@ -(\d+)(?:,\d+)? \+(\d+)(?:,\d+)? @@/.exec(hunk.header);
    let before = Number(match?.[1] ?? 0);
    let after = Number(match?.[2] ?? 0);
    for (const line of hunk.lines) {
      const sign = line[0];
      // What git says of a file that does not end with a line break is no line.
      if (sign === '\\') continue;
      if (sign !== '+') texts.old.set(before++, line.slice(1));
      if (sign !== '-') texts.new.set(after++, line.slice(1));
    }
  }
  return texts;
}

/** What a tab gives the diffs of its files to place the threads: the comments, and the two versions it compares. */
export interface ReviewShown {
  comments: ReviewComments;
  versions: readonly [ShownVersion, ShownVersion];
}

/** The threads of a file of a diff shown as hunks, each on the line it was written on. */
export function placedInHunks(review: ReviewShown, paths: readonly [string, string], hunks: readonly { header: string; lines: readonly string[] }[]): PlacedThread[] {
  if (!review.comments.threads.some((thread) => thread.path === paths[0] || thread.path === paths[1])) return [];
  const texts = hunkLines(hunks);
  return placeReviewComments({ review: review.comments, versions: review.versions, paths, lineText: (side, line) => texts[side].get(line) });
}
