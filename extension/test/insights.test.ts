/**
 * What the **Insights** tab says of the numbers the engine counts (`insights.page`, milestone M61): the totals, a row,
 * a bar of the weeks, and what takes the place of the totals while git reads, when a span has no commit and when the
 * read failed. The words are those of the page of Gitardo Desktop.
 */
import { describe, expect, it } from 'vitest';
import {
  FIRST_SPAN,
  INSIGHTS_WORDS,
  SPANS,
  SPAN_WORDS,
  barPart,
  branchName,
  commitsText,
  filesListedText,
  linesText,
  listsFiles,
  peopleListedText,
  summaryLine,
  summaryText,
  titleText,
  weekDate,
  weekText,
  type Numbers,
} from '../src/shared/insights';

/** Monday 23 November 2026 at 00:00 UTC. */
const MONDAY = 1_795_392_000;

const numbers: Numbers = {
  commits: 1234,
  lines: { added: 45_678, removed: 23_456 },
  filesCount: 321,
  peopleCount: 1,
  files: [{ path: 'src/a.rs', commits: 3, lines: { added: 5, removed: 2 } }],
  people: [{ name: 'Ada', email: 'ada@example.com', commits: 3, lines: { added: 5, removed: 2 } }],
  weeks: [{ start: MONDAY, weeks: 1, commits: 3 }],
  isCapped: false,
};

describe('what the Insights tab says of the numbers', () => {
  it('insights.page: the totals have commas and their nouns, as the page of the desktop says them', () => {
    expect(summaryText(numbers)).toBe('1,234 commits by 1 person · 321 files · +45,678 −23,456');
    expect(commitsText(1)).toBe('1 commit');
    expect(linesText({ added: 3, removed: 0 })).toBe('+3 −0');
    expect(titleText('gitardo')).toBe('Insights of gitardo');
    expect(filesListedText(100, 2345)).toBe('The 100 files changed most often of 2,345');
    expect(peopleListedText(100, 1200)).toBe('The 100 people with most commits of 1,200');
  });

  it('insights.page: the line under the head says Reading, the totals as they come, no commit, or what git said', () => {
    expect(summaryLine({ numbers: null, reading: true })).toBe('Reading…');
    expect(summaryLine({ numbers, reading: true })).toBe(`Reading… ${summaryText(numbers)}`);
    expect(summaryLine({ numbers, reading: false })).toBe(summaryText(numbers));
    expect(summaryLine({ numbers: { ...numbers, commits: 0 }, reading: false })).toBe(INSIGHTS_WORDS.noCommits);
    expect(summaryLine({ numbers: null, reading: false, failed: 'fatal: bad revision' })).toBe('fatal: bad revision');
  });

  it('insights.week-bars: a bar says its week in UTC, or how many weeks it is', () => {
    expect(weekDate(MONDAY)).toBe('2026-11-23');
    expect(weekText({ start: MONDAY, weeks: 1, commits: 14 })).toBe('Week of 2026-11-23: 14 commits');
    expect(weekText({ start: MONDAY, weeks: 3, commits: 1 })).toBe('3 weeks from 2026-11-23: 1 commit');
  });

  it('insights.page: a bar is as long as its commits against the most, and never nothing when it has some', () => {
    expect(barPart(10, 10)).toBe(100);
    expect(barPart(5, 10)).toBe(50);
    expect(barPart(1, 1000)).toBe(2);
    expect(barPart(0, 10)).toBe(0);
    expect(barPart(3, 0)).toBe(0);
  });

  it('insights.page: the four spans in their order, 90 days first shown, and the branch by its short name', () => {
    expect(SPANS.map((span) => SPAN_WORDS[span].label)).toEqual(['30 days', '90 days', 'Year', 'All']);
    expect(FIRST_SPAN).toBe('days90');
    expect(branchName(null)).toBe('What is checked out');
    expect(branchName('refs/heads/feature/login')).toBe('feature/login');
    expect(branchName('refs/remotes/origin/main')).toBe('origin/main');
  });

  it('insights.page: a tab of one file leaves the list of files out, one of a folder has it', () => {
    expect(listsFiles({ path: null, numbers })).toBe(true);
    expect(listsFiles({ path: { path: 'src', isFolder: true }, numbers })).toBe(true);
    expect(listsFiles({ path: { path: 'src/a.rs', isFolder: false }, numbers })).toBe(false);
    expect(listsFiles({ path: null, numbers: { ...numbers, files: [] } })).toBe(false);
  });
});
