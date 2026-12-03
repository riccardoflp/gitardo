import { ago } from './blameFormat';
import type { LineOrigin, ProposalLines } from './proposalLines';

// Who last changed a line of a conflict, as the hint of the review says it (`review.line-blame`, D95): which version of
// the file a line shown is in, which of the lines the engine answered for that version it is, and the words of the
// hint. Where the lines are in the commits, and the blame itself, are the engine's (`review.blame-places`).

/** A version git keeps of a file in conflict. */
export type BlameVersion = 'current' | 'incoming' | 'base';

/** The commit that last changed a line. */
export interface LineCommit {
  hash: string;
  author: string;
  /** When its author made it, in seconds. */
  date: number;
  summary: string;
}

/**
 * The lines of a conflict in one version of its file, as the engine answers them: those of the stretch of the rules
 * where they found it, those between the markers otherwise, each with the commit that last changed it, or null; and how
 * many of them are before the first line between the markers.
 */
export interface VersionLines {
  above: number;
  lines: { text: string; blame: LineCommit | null }[];
}

/** A line the review shows of a conflict. */
export type ShownLine =
  /** A line proposed, by its place among them. */
  | { part: 'proposed'; index: number }
  /** A line of the column of a side, by its place among the lines the proposal takes the place of. */
  | { part: 'column'; side: 'ours' | 'theirs'; index: number }
  /** A line between the markers of a side shown as it is, by its place among them. */
  | { part: 'side'; side: 'ours' | 'theirs'; index: number }
  /** A line of what a side changed of the base: one it kept or wrote, by its place in the side, or one it took out, in the base. */
  | { part: 'change'; side: 'ours' | 'theirs'; kind: 'same' | 'removed' | 'added'; index: number }
  /** A line of the base, by its place among them. */
  | { part: 'base'; index: number };

/** What of a conflict tells where its lines shown are. */
export interface ShownConflict {
  /** How many of the lines the proposal takes the place of are before the first marker. */
  regionAbove: number;
  /** Where each line proposed comes from, when something is proposed. */
  lines: ProposalLines | null;
}

const VERSION_OF_SIDE = { ours: 'current', theirs: 'incoming' } as const;

/** The version the lines of an origin are in: a line of both sides is blamed in the current one (Q1801). */
function versionOfOrigin(origin: LineOrigin | undefined): BlameVersion | null {
  if (origin === 'ours' || origin === 'both') return 'current';
  if (origin === 'theirs') return 'incoming';
  return origin === 'base' ? 'base' : null;
}

/** The version of the file a line shown is in, to ask the engine for; null for a line no commit has, new or blank. */
export function versionOf(line: ShownLine, conflict: ShownConflict): BlameVersion | null {
  switch (line.part) {
    case 'proposed':
      return versionOfOrigin(conflict.lines?.origins[line.index]);
    case 'column':
    case 'side':
      return VERSION_OF_SIDE[line.side];
    case 'change':
      return line.kind === 'removed' ? 'base' : VERSION_OF_SIDE[line.side];
    case 'base':
      return 'base';
  }
}

const same = (one: string, other: string) => one.trim() === other.trim();

/** The one line of a version with a text, the spaces at its ends aside; null when none or several have it. */
function onlyLine(answered: VersionLines, text: string): number | null {
  const found = answered.lines.flatMap((line, index) => (same(line.text, text) ? [index] : []));
  return found.length === 1 ? found[0] : null;
}

/**
 * Which of the lines the engine answered for its version a line shown is, as the engine tells it for the window: a line
 * of a column is counted from the start of the lines the proposal takes the place of, a line between the markers from
 * the first marker, a line of what a side changed and a line of the base by its own place; a line proposed is where it
 * was paired in order, else the one line of its version with its text. Null for a line that is none of them.
 */
export function spotOf(line: ShownLine, text: string, conflict: ShownConflict, answered: VersionLines): number | null {
  const column = (index: number) => answered.above - conflict.regionAbove + index;
  let spot: number | null;
  switch (line.part) {
    case 'column':
      spot = column(line.index);
      break;
    case 'side':
      spot = answered.above + line.index;
      break;
    case 'change':
    case 'base':
      spot = line.index;
      break;
    case 'proposed': {
      const origin = conflict.lines?.origins[line.index];
      const paired =
        origin === 'ours' || origin === 'both'
          ? conflict.lines?.fromOurs.find(([, proposed]) => proposed === line.index)?.[0]
          : origin === 'theirs'
            ? conflict.lines?.toTheirs.find(([proposed]) => proposed === line.index)?.[1]
            : undefined;
      spot = paired === undefined ? onlyLine(answered, text) : column(paired);
      break;
    }
  }
  if (spot === null || spot < 0 || spot >= answered.lines.length) return null;
  // The blame is said only of the line shown: a version read again since may have other lines there.
  return same(answered.lines[spot].text, text) ? spot : null;
}

/** The commit that last changed a line shown, once the engine answered the lines of its version. */
export function blameOf(line: ShownLine, text: string, conflict: ShownConflict, answered: VersionLines | null | undefined): LineCommit | null {
  if (!answered) return null;
  const spot = spotOf(line, text, conflict, answered);
  return spot === null ? null : answered.lines[spot].blame;
}

const two = (value: number) => String(value).padStart(2, '0');
const MONTHS = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'];

/** The date and time of a commit, as `Oct 3, 2026, 14:05 UTC`. */
export function fullDate(seconds: number): string {
  const at = new Date(seconds * 1000);
  return `${MONTHS[at.getUTCMonth()]} ${at.getUTCDate()}, ${at.getUTCFullYear()}, ${two(at.getUTCHours())}:${two(at.getUTCMinutes())} UTC`;
}

/** What the hint of a line says. */
export interface HintWords {
  /** What the line says first: where a line proposed comes from, or which side took the line out. */
  first: string | null;
  /** `<author>, <how long ago> • <summary>`, and under it the date and time and the short hash. */
  said: string | null;
  dated: string | null;
  /** The link that shows the commit in the graph, and its commit. */
  link: string | null;
  hash: string | null;
}

/** The words of the hint of a line: what it says first, then its blame, when it has one. */
export function hintWords(first: string | null, blame: LineCommit | null, now = Date.now() / 1000): HintWords {
  if (!blame) return { first, said: null, dated: null, link: null, hash: null };
  const short = blame.hash.slice(0, 7);
  return {
    first,
    said: `${blame.author}, ${ago(blame.date, now)} • ${blame.summary}`,
    dated: `${fullDate(blame.date)} · ${short}`,
    link: `Show ${short} in the graph`,
    hash: blame.hash,
  };
}

/** What a line a side took out of the base says first. */
export const takenOutBy = (side: string) => `Taken out by ${side}`;

/**
 * The lines of a run of a version of a file in conflict, as the engine answers them for the Flow Merge
 * (`merge-view.read-line-blame`): the line of the version the first of them is at, from 1, and each with the commit
 * that last changed it, or null.
 */
export interface RunLines {
  first: number;
  lines: { text: string; blame: LineCommit | null }[];
}

/** Whether a run answered has a line of the version, from 1. */
export const runHas = (run: RunLines, line: number) => line >= run.first && line < run.first + run.lines.length;

/**
 * The commit that last changed a line of a pane of the Flow Merge, from 1, among the runs the engine answered for its
 * version: said only when the line answered has the text the pane shows, the spaces at the ends aside.
 */
export function runBlameOf(line: number, text: string, runs: readonly RunLines[]): LineCommit | null {
  const run = runs.find((each) => runHas(each, line));
  const answered = run?.lines[line - run.first];
  return answered && same(answered.text, text) ? answered.blame : null;
}
