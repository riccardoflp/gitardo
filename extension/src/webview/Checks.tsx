import { useCallback, useEffect, useRef, useState } from 'react';
import { type CheckState, type ChecksKept, type ChecksOfCommit, type KeptChecks, LISTED_CHECKS, checksHint, checksSummary, checksToAsk, listedChecks } from '../shared/checks';
import { Icon } from './Icon';
import { onMessage, post } from './vscode';

/** The Codicon of each state of a check, and of the checks of a commit together. */
const ICONS: Record<CheckState, string> = { failed: 'error', running: 'clock', passed: 'check', skipped: 'circle-slash' };

/** What a graph knows of the checks of the commits of a repository. */
interface Store extends ChecksKept {
  root: string | null;
  byCommit: Map<string, KeptChecks>;
}

const empty = (root: string | null): Store => ({ root, byCommit: new Map(), asking: false, failedAt: null });

/**
 * The checks of the commits of the repository a graph shows, as GitHub says they went (`github.check-mark`): what was
 * answered is kept while the repository is shown, and `ask` asks for the commits of the rows drawn that are not known
 * (`github.checks-to-ask`), one request at a time, only for a repository on GitHub. The extension answers nothing read
 * while VS Code has no session for GitHub, and nothing is asked again for two minutes. What may still change is
 * forgotten when `fresh` changes: the pull requests read again, as after a fetch, a pull or a push.
 */
export function useChecks(root: string | null, onGitHub: boolean, fresh: unknown) {
  const store = useRef<Store>(empty(root));
  const [kept, setKept] = useState<ChecksKept>(store.current);
  if (store.current.root !== root) store.current = empty(root);
  useEffect(() => {
    for (const [hash, known] of store.current.byCommit) if (known.checks.state === null || known.checks.state === 'running') store.current.byCommit.delete(hash);
    setKept({ ...store.current });
  }, [fresh, root]);
  useEffect(
    () =>
      onMessage((message) => {
        if (message.type !== 'checks' || message.root !== store.current.root) return;
        const now = Date.now() / 1000;
        store.current.asking = false;
        store.current.failedAt = message.checks === null ? now : null;
        for (const [hash, checks] of Object.entries(message.checks ?? {})) store.current.byCommit.set(hash, { checks, askedAt: now });
        setKept({ ...store.current });
      }),
    [],
  );
  const ask = useCallback(
    (inSight: readonly string[], selected: string | null, unpushed: { has(hash: string): boolean }) => {
      if (!onGitHub) return;
      const hashes = checksToAsk({ inSight, selected, unpushed, kept: store.current, now: Date.now() / 1000 });
      if (!hashes.length) return;
      store.current.asking = true;
      post({ type: 'getChecks', hashes });
    },
    [onGitHub],
  );
  return { kept, ask };
}

/**
 * The mark of the checks of a commit after its message, on its row of the graph (`github.check-mark`): the icon of how
 * they went, in its color, with a hint that counts them. A click on it selects the row, whose details list the checks.
 */
export function CheckMark({ checks }: { checks: ChecksOfCommit | undefined }) {
  if (!checks?.state) return null;
  const hint = checksHint(checks);
  return (
    <span className={`check-mark ${checks.state}`} title={hint} role="img" aria-label={hint}>
      <Icon name={ICONS[checks.state]} />
    </span>
  );
}

/**
 * The checks of a commit by name, in its details (`github.checks-in-details`): a line **Checks** that counts them, then
 * each with the icon of how it went, those that failed first, a link when it has a page on GitHub; the first 10, and
 * how many more there are.
 */
export function ChecksLines({ checks }: { checks: ChecksOfCommit | undefined }) {
  if (!checks) return null;
  const listed = listedChecks(checks);
  return (
    <>
      <dt>Checks</dt>
      <dd className="checks">
        <div className={`check ${checks.state ?? 'skipped'}`}>
          {checks.state && <Icon name={ICONS[checks.state]} />} {checksSummary(checks)}
        </div>
        {listed.slice(0, LISTED_CHECKS).map((run, index) => (
          <div key={index} className={`check ${run.state}`} aria-label={`${run.name}: ${run.state}`}>
            <Icon name={ICONS[run.state]} />
            {run.url ? (
              <button className="link" title="Open it on GitHub" onClick={() => post({ type: 'openUrl', url: run.url ?? '' })}>
                {run.name}
              </button>
            ) : (
              <span>{run.name}</span>
            )}
          </div>
        ))}
        {listed.length > LISTED_CHECKS && <div className="check more">and {listed.length - LISTED_CHECKS} more</div>}
      </dd>
    </>
  );
}
