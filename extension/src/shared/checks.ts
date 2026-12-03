/**
 * The checks of commits on GitHub (`github.read-commit-checks`): what the engine read of them, which commits a graph
 * asks for (`github.checks-to-ask`), and the words of the mark of a row and of the lines of the details
 * (`github.check-mark`, `github.checks-in-details`). The same rules as `model::github` of the engine.
 */

/** How a check of a commit went. */
export type CheckState = 'failed' | 'running' | 'passed' | 'skipped';

/** What the checks of a commit say together. */
export type ChecksState = 'passed' | 'failed' | 'running';

/** A check of a commit: a check run, or a commit status. */
export interface CheckRun {
  name: string;
  state: CheckState;
  /** Its page on GitHub, when it has one. */
  url: string | null;
}

/** What GitHub says of the checks of one commit. */
export interface ChecksOfCommit {
  state: ChecksState | null;
  runs: CheckRun[];
}

/** What GitHub said of a commit, and when, in seconds. */
export interface KeptChecks {
  checks: ChecksOfCommit;
  askedAt: number;
}

/** What a graph knows of the checks of the commits of its repository. */
export interface ChecksKept {
  byCommit: ReadonlyMap<string, KeptChecks>;
  /** Whether a request runs. */
  asking: boolean;
  /** When the last request failed, in seconds; null when the last one did not. */
  failedAt: number | null;
}

/** How many commits one request asks the checks of. */
export const CHECKS_PER_REQUEST = 50;
/** How old, in seconds, the answer of a commit whose checks run is before it is asked again. */
export const RUNNING_AGAIN_AFTER = 60;
/** How old, in seconds, the answer of a commit with no checks is before it is asked again. */
export const NONE_AGAIN_AFTER = 300;
/** How long, in seconds, nothing is asked after a request that failed. */
export const QUIET_AFTER_FAILURE = 120;
/** How many checks the details list by name. */
export const LISTED_CHECKS = 10;

const ORDER: readonly CheckState[] = ['failed', 'running', 'passed', 'skipped'];
const HASH = /^(?:[0-9a-f]{40}|[0-9a-f]{64})$/;

/** What the graph shows, and what is known already. */
export interface ChecksWanted {
  /** The commits of the rows drawn, in their order. */
  inSight: readonly string[];
  selected: string | null;
  /** The commits known not to be pushed. */
  unpushed: { has(hash: string): boolean };
  kept: ChecksKept;
  /** The moment, in seconds. */
  now: number;
}

/**
 * The commits to ask GitHub the checks of now: the one selected first, then those in sight, each when it is pushed and
 * not known, or known long enough ago for what was said; at most 50, and none while a request runs or for 120 seconds
 * after one that failed.
 */
export function checksToAsk({ inSight, selected, unpushed, kept, now }: ChecksWanted): string[] {
  if (kept.asking || (kept.failedAt !== null && now - kept.failedAt < QUIET_AFTER_FAILURE)) return [];
  const wants = (hash: string) => {
    const known = kept.byCommit.get(hash);
    if (!known) return true;
    const age = now - known.askedAt;
    if (known.checks.state === 'running') return age >= RUNNING_AGAIN_AFTER;
    return known.checks.state === null && age >= NONE_AGAIN_AFTER;
  };
  const asked: string[] = [];
  for (const hash of selected === null ? inSight : [selected, ...inSight]) {
    if (asked.length === CHECKS_PER_REQUEST) break;
    if (HASH.test(hash) && !unpushed.has(hash) && wants(hash) && !asked.includes(hash)) asked.push(hash);
  }
  return asked;
}

/** The checks of a commit, when GitHub said it has some. */
export function checksOf(kept: ChecksKept, hash: string): ChecksOfCommit | undefined {
  const checks = kept.byCommit.get(hash)?.checks;
  return checks && (checks.state !== null || checks.runs.length > 0) ? checks : undefined;
}

/** The count of each state that has some, those that failed first: `1 failed, 1 running, 3 passed`. */
export function checksSummary(checks: ChecksOfCommit): string {
  const parts = ORDER.map((state) => [checks.runs.filter((run) => run.state === state).length, state] as const)
    .filter(([count]) => count > 0)
    .map(([count, state]) => `${count} ${state}`);
  return parts.length ? parts.join(', ') : (checks.state ?? 'none');
}

/** The hint of the mark of a commit: `Checks on GitHub: 1 failed, 3 passed`. */
export const checksHint = (checks: ChecksOfCommit): string => `Checks on GitHub: ${checksSummary(checks)}`;

/** The checks as the details list them: those that failed first, then those that run, passed and were skipped. */
export function listedChecks(checks: ChecksOfCommit): CheckRun[] {
  return ORDER.flatMap((state) => checks.runs.filter((run) => run.state === state));
}
