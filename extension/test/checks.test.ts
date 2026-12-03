/**
 * The checks of commits on GitHub, as the graph asks for them and says them (`github.checks-to-ask`,
 * `github.check-mark`, `github.checks-in-details`): which commits are asked, and the words of the mark and of the
 * details. Nothing is asked of GitHub.
 */
import { describe, expect, it } from 'vitest';
import { type ChecksKept, type ChecksOfCommit, type ChecksState, checksHint, checksOf, checksSummary, checksToAsk, listedChecks } from '../src/shared/checks';

const commit = (number: number) => number.toString(16).padStart(40, '0');

/** What is known when each of some commits was answered a state at a moment. */
function kept(answers: [number, ChecksState | null, number][], more: Partial<ChecksKept> = {}): ChecksKept {
  const byCommit = new Map(answers.map(([number, state, askedAt]) => [commit(number), { checks: { state, runs: [] }, askedAt }]));
  return { byCommit, asking: false, failedAt: null, ...more };
}

const NONE = new Set<string>();

describe('Which commits to ask the checks of (github.checks-to-ask)', () => {
  it('asks the commits in sight not answered, the one selected first', () => {
    const inSight = [1, 2, 3, 4, 5].map(commit);
    const known = kept([
      [1, 'passed', 0],
      [3, 'failed', 0],
    ]);
    expect(checksToAsk({ inSight, selected: commit(4), unpushed: NONE, kept: known, now: 1_000_000 })).toEqual([4, 2, 5].map(commit));
  });

  it('asks neither a commit not pushed nor a row that is no commit', () => {
    const inSight = [commit(1), commit(2), 'worktree'];
    expect(checksToAsk({ inSight, selected: 'worktree', unpushed: new Set([commit(1)]), kept: kept([]), now: 0 })).toEqual([commit(2)]);
  });

  it('asks again checks that run after 60 seconds, and a commit with none after 300', () => {
    const inSight = [commit(1), commit(2)];
    const known = kept([
      [1, 'running', 1000],
      [2, null, 1000],
    ]);
    const asked = (now: number) => checksToAsk({ inSight, selected: null, unpushed: NONE, kept: known, now });
    expect(asked(1059)).toEqual([]);
    expect(asked(1060)).toEqual([commit(1)]);
    expect(asked(1300)).toEqual([commit(1), commit(2)]);
  });

  it('asks the first 50 of 60 commits, and nothing while a request runs or right after one that failed', () => {
    const inSight = Array.from({ length: 60 }, (_, index) => commit(index + 1));
    const ask = (known: ChecksKept, now: number) => checksToAsk({ inSight, selected: null, unpushed: NONE, kept: known, now });
    expect(ask(kept([]), 0)).toEqual(inSight.slice(0, 50));
    expect(ask(kept([], { asking: true }), 0)).toEqual([]);
    expect(ask(kept([], { failedAt: 1000 }), 1119)).toEqual([]);
    expect(ask(kept([], { failedAt: 1000 }), 1120)).toHaveLength(50);
  });
});

describe('The words of the checks (github.check-mark, github.checks-in-details)', () => {
  const checks: ChecksOfCommit = {
    state: 'failed',
    runs: [
      { name: 'build', state: 'passed', url: null },
      { name: 'lint', state: 'failed', url: 'https://github.com/owner/app/runs/2' },
      { name: 'deploy', state: 'skipped', url: null },
      { name: 'test', state: 'running', url: null },
    ],
  };

  it('counts each state that has some, those that failed first, and lists them in that order', () => {
    expect(checksSummary(checks)).toBe('1 failed, 1 running, 1 passed, 1 skipped');
    expect(checksHint(checks)).toBe('Checks on GitHub: 1 failed, 1 running, 1 passed, 1 skipped');
    expect(listedChecks(checks).map((run) => run.name)).toEqual(['lint', 'test', 'build', 'deploy']);
    expect(checksSummary({ state: 'passed', runs: [] })).toBe('passed');
  });

  it('gives no checks for a commit GitHub said has none', () => {
    const known = kept([
      [1, null, 0],
      [2, 'passed', 0],
    ]);
    expect(checksOf(known, commit(1))).toBeUndefined();
    expect(checksOf(known, commit(2))?.state).toBe('passed');
    expect(checksOf(known, commit(3))).toBeUndefined();
  });
});
