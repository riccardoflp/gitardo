import { type BannerButton, bisectBanner } from '../shared/bisectTests';
import type { RepoState } from '../shared/protocol';
import { Icon } from './Icon';
import { act } from './menus';
import { post } from './vscode';

/**
 * Shown while a bisect is in progress: says what git needs next and takes the answer for the commit that is checked
 * out, or a test to run at each commit; while a test of `bisect.run` runs it says so, with **Show the log** and **Stop**.
 */
export function BisectBanner({ state, busy, testing, onShow }: { state: RepoState; busy: boolean; testing?: boolean; onShow?(hash: string): void }) {
  const banner = bisectBanner(state.bisect, state.head.commit, testing === true);
  if (!banner) return null;
  const { found } = banner;
  const answer = (mark: 'good' | 'bad' | 'skip') => () => act({ kind: 'bisect', mark });
  const buttons: Record<BannerButton, { label: string; title?: string; run(): void; always?: boolean } | null> = {
    show: found && onShow ? { label: 'Show', run: () => onShow(found), always: true } : null,
    run: { label: 'Run a test…', title: 'git bisect run', run: () => act({ kind: 'bisectRun' }) },
    good: { label: 'Good', title: 'git bisect good', run: answer('good') },
    bad: { label: 'Bad', title: 'git bisect bad', run: answer('bad') },
    skip: { label: 'Skip', title: 'git bisect skip: this commit cannot be tested', run: answer('skip') },
    log: { label: 'Show the log', run: () => post({ type: 'command', command: 'showLog' }), always: true },
    stop: { label: 'Stop', title: 'Ends the test. The bisect stays where it is.', run: () => act({ kind: 'bisectStop' }), always: true },
    end: { label: 'End', title: 'git bisect reset', run: () => act({ kind: 'bisectReset' }) },
  };
  return (
    <div className="banner bisect" role="status">
      <Icon name="search" />
      <span className="grow">{banner.says}</span>
      {banner.buttons.map((name) => {
        const button = buttons[name];
        return (
          button && (
            <button key={name} className="button" disabled={busy && !button.always} onClick={button.run} title={button.title}>
              {button.label}
            </button>
          )
        );
      })}
    </div>
  );
}
