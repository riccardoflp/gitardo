/**
 * The numbers of a history over a span of time (milestone M61, `docs/features/23-insights.md`): what the engine
 * counts from one `git log --numstat` and sends as it counts (`insights.read-numbers`), and what the **Insights** tab
 * shows of them and asks (`insights.page`). Nothing here runs git, and nothing is kept: the engine reads everything.
 */

/** How far back the numbers go, as the engine names the spans. */
export type Span = 'days30' | 'days90' | 'year' | 'all';

/** Every span, in the order the tab offers them. */
export const SPANS: Span[] = ['days30', 'days90', 'year', 'all'];

/** The span a tab opened shows. */
export const FIRST_SPAN: Span = 'days90';

/** The lines some commits added and removed. */
export interface Lines {
  added: number;
  removed: number;
}

/** The numbers of one file. */
export interface FileNumbers {
  /** Its path, the newest it had, from the top of the repository with `/`. */
  path: string;
  commits: number;
  /** Null for a file git took as binary in every commit. */
  lines: Lines | null;
}

/** The numbers of one person. */
export interface PersonNumbers {
  /** Their name, as `.mailmap` gives it. */
  name: string;
  /** The email of their newest commit. */
  email: string;
  commits: number;
  lines: Lines;
}

/** Some weeks in a row, as one bar. */
export interface WeekBar {
  /** The Monday it starts on, at 00:00 UTC, in seconds since 1970. */
  start: number;
  weeks: number;
  commits: number;
}

/** The numbers of a history over a span, as `read/insights.read-numbers` gives them (1.24). */
export interface Numbers {
  commits: number;
  lines: Lines;
  filesCount: number;
  peopleCount: number;
  /** The files changed most often, the first 100. */
  files: FileNumbers[];
  /** The people with most commits, the first 100. */
  people: PersonNumbers[];
  /** The commits of each week, oldest first. */
  weeks: WeekBar[];
  /** Whether the history of the span has more commits than the 100,000 counted. */
  isCapped: boolean;
}

/** What the engine is asked to count. */
export interface NumbersAsked {
  /** The full name of a branch, `refs/heads/main`; null for what is checked out. */
  revision: string | null;
  span: Span;
  /** A folder or a file, from the top of the repository with `/`; null for all of it. */
  path: string | null;
}

/** A folder or a file whose changes alone are counted. */
export interface InsightsPath {
  path: string;
  isFolder: boolean;
}

/** What the **Insights** tab of a repository shows. */
export interface InsightsInfo {
  /** The name of the repository. */
  name: string;
  /** The branch counted, by its full name; null for what is checked out. */
  branch: string | null;
  /** The short names of the local and of the remote branches, which the head offers. */
  local: string[];
  remote: string[];
  path: InsightsPath | null;
  span: Span;
  /** The numbers so far; null before the first ones came. */
  numbers: Numbers | null;
  /** Whether git still prints. */
  reading: boolean;
  /** What git said when the read failed. */
  failed?: string;
}

/** What the tab asks of the extension. */
export type InsightsAsk =
  | { kind: 'span'; span: Span }
  | { kind: 'branch'; branch: string | null }
  | { kind: 'wholeRepository' }
  | { kind: 'refresh' }
  /** A file clicked: its history in the graph. */
  | { kind: 'fileHistory'; path: string }
  /** **Insights of this file**. */
  | { kind: 'ofFile'; path: string }
  | { kind: 'openFile'; path: string }
  /** A person clicked: the commits by that author, as a list in the graph. */
  | { kind: 'author'; name: string }
  | { kind: 'copyEmail'; email: string };

/** The words of the tab, which are those of the page of Gitardo Desktop. */
export const INSIGHTS_WORDS = {
  page: 'Insights',
  checkedOut: 'What is checked out',
  branchTitle: 'Count the history of another branch',
  wholeRepository: 'Whole repository',
  wholeRepositoryTitle: 'Count every file of the repository again',
  refresh: 'Refresh',
  refreshTitle: 'Read the history and count again',
  reading: 'Reading…',
  noCommits: 'No commits in this span.',
  capped: 'Only the newest 100,000 commits of this span are counted.',
  weeks: 'Commits by week',
  files: 'Files changed most often',
  people: 'People',
  binary: 'binary',
  showFileHistory: 'Show file history',
  ofThisFile: 'Insights of this file',
  openFile: 'Open file',
  showCommits: 'Show their commits',
  copyEmail: 'Copy the email',
} as const;

/** A span, on its button, and what the button says under the pointer. */
export const SPAN_WORDS: Record<Span, { label: string; title: string }> = {
  days30: { label: '30 days', title: 'Count the commits of the last 30 days' },
  days90: { label: '90 days', title: 'Count the commits of the last 90 days' },
  year: { label: 'Year', title: 'Count the commits of the last 365 days' },
  all: { label: 'All', title: 'Count the commits of the whole history' },
};

/** A count with a comma between thousands, whatever the language of VS Code: `1,234`. */
const thousands = (count: number) => count.toLocaleString('en-US');

/** A count with its noun: `1 commit`, `1,234 commits`. */
const counted = (count: number, one: string, many: string) => `${thousands(count)} ${count === 1 ? one : many}`;

/** What the head says the numbers are of: `Insights of <repository>`. */
export const titleText = (name: string) => `Insights of ${name}`;

/** The lines added and removed: `+1,234 −56`. */
export const linesText = (lines: Lines) => `+${thousands(lines.added)} −${thousands(lines.removed)}`;

/** The commits of a row: `12 commits`. */
export const commitsText = (commits: number) => counted(commits, 'commit', 'commits');

/** The line under the head: `1,234 commits by 12 people · 321 files · +45,678 −23,456`. */
export const summaryText = (numbers: Numbers) =>
  `${commitsText(numbers.commits)} by ${counted(numbers.peopleCount, 'person', 'people')} · ${counted(numbers.filesCount, 'file', 'files')} · ${linesText(numbers.lines)}`;

/**
 * What the line under the head says: what git said when the read failed; **Reading…** before the first numbers; the
 * totals, after **Reading…** while git still prints; or that the span has no commit.
 */
export function summaryLine(info: Pick<InsightsInfo, 'numbers' | 'reading' | 'failed'>): string {
  if (info.failed) return info.failed;
  const numbers = info.numbers?.commits ? info.numbers : null;
  if (numbers) return info.reading ? `${INSIGHTS_WORDS.reading} ${summaryText(numbers)}` : summaryText(numbers);
  return info.reading ? INSIGHTS_WORDS.reading : INSIGHTS_WORDS.noCommits;
}

/** Said beside the title of a list when it has more than those listed. */
export const filesListedText = (listed: number, all: number) => `The ${listed} files changed most often of ${thousands(all)}`;
export const peopleListedText = (listed: number, all: number) => `The ${listed} people with most commits of ${thousands(all)}`;

/** The day a week starts on, in UTC: `2026-11-23`. */
export const weekDate = (start: number) => new Date(start * 1000).toISOString().slice(0, 10);

/** What the pointer on a bar says: `Week of 2026-11-23: 14 commits`, or `3 weeks from 2026-11-02: 40 commits`. */
export const weekText = (bar: WeekBar) =>
  bar.weeks === 1 ? `Week of ${weekDate(bar.start)}: ${commitsText(bar.commits)}` : `${bar.weeks} weeks from ${weekDate(bar.start)}: ${commitsText(bar.commits)}`;

/** How much of the room a bar takes, in hundredths: its commits against the most, and never nothing when it has some. */
export function barPart(commits: number, most: number): number {
  if (commits <= 0 || most <= 0) return 0;
  return Math.max(2, Math.round((commits / most) * 100));
}

/** The short name of a branch given by its full name, as the button of the head says it. */
export const branchName = (full: string | null) => (full === null ? INSIGHTS_WORDS.checkedOut : full.replace(/^refs\/(heads|remotes)\//, ''));

/** Whether the tab lists the files: not for one file, whose list would be itself. */
export const listsFiles = (info: Pick<InsightsInfo, 'path' | 'numbers'>) => !(info.path && !info.path.isFolder) && !!info.numbers?.files.length;
