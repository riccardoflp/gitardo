import { useEffect, useState, type MouseEvent } from 'react';
import {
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
  titleText,
  weekDate,
  weekText,
  type InsightsAsk,
  type InsightsInfo,
  type Lines,
  type WeekBar,
} from '../shared/insights';
import { type MenuEntry, useMenu } from './ContextMenu';
import { EntryIcon } from './FileIcon';
import { Icon } from './Icon';
import { onMessage, post } from './vscode';

/** Sends the extension what the tab asks. */
const ask = (asked: InsightsAsk) => post({ type: 'insights', ask: asked });

/** The bar of a row, its commits and its lines, at the right of its name. */
function Counts({ commits, most, lines }: { commits: number; most: number; lines: Lines | null }) {
  return (
    <>
      <span className="insights-track" aria-hidden="true">
        <span className="insights-fill" style={{ width: `${barPart(commits, most)}%` }} />
      </span>
      <span className="insights-commits">{commitsText(commits)}</span>
      <span className="muted insights-lines">{lines ? linesText(lines) : INSIGHTS_WORDS.binary}</span>
    </>
  );
}

/** The commits of each week as bars, oldest at the left, with the day of the first and of the last week under them. */
function Weeks({ weeks }: { weeks: WeekBar[] }) {
  const most = Math.max(1, ...weeks.map((bar) => bar.commits));
  return (
    <section aria-label={INSIGHTS_WORDS.weeks}>
      <h2>{INSIGHTS_WORDS.weeks}</h2>
      <div className="insights-weeks" role="list">
        {weeks.map((bar) => (
          <span key={bar.start} className="insights-week" role="listitem" title={weekText(bar)} aria-label={weekText(bar)}>
            <span className={bar.commits ? 'insights-bar' : 'insights-bar none'} style={{ height: bar.commits ? `${barPart(bar.commits, most)}%` : undefined }} />
          </span>
        ))}
      </div>
      <p className="muted insights-axis">
        <span>{weeks.length ? weekDate(weeks[0].start) : ''}</span>
        <span>{weeks.length > 1 ? weekDate(weeks[weeks.length - 1].start) : ''}</span>
      </p>
    </section>
  );
}

/**
 * The **Insights** tab of a repository (`insights.page`): what the numbers are of and the span in its head, the totals,
 * the commits of each week as bars, the files changed most often and the people. The engine counts everything and the
 * extension sends it here as it comes; a click on a file shows its history in the graph, a click on a person their
 * commits.
 */
export function InsightsApp() {
  const [info, setInfo] = useState<InsightsInfo>();
  const openMenu = useMenu();

  useEffect(() => {
    const stop = onMessage((message) => {
      if (message.type === 'insights') setInfo(message.info);
    });
    post({ type: 'getInsights' });
    return stop;
  }, []);

  if (!info) return <div className="empty">{INSIGHTS_WORDS.reading}</div>;

  const numbers = info.numbers?.commits ? info.numbers : null;
  const menu = (entries: MenuEntry[]) => (event: MouseEvent) => {
    event.preventDefault();
    event.stopPropagation();
    openMenu(event, entries);
  };
  const branches: MenuEntry[] = [
    { label: INSIGHTS_WORDS.checkedOut, checked: info.branch === null, run: () => ask({ kind: 'branch', branch: null }) },
    'separator',
    ...info.local.map((name) => ({ label: name, checked: info.branch === `refs/heads/${name}`, run: () => ask({ kind: 'branch', branch: `refs/heads/${name}` }) })),
    'separator',
    ...info.remote.map((name) => ({ label: name, checked: info.branch === `refs/remotes/${name}`, run: () => ask({ kind: 'branch', branch: `refs/remotes/${name}` }) })),
  ];
  const fileMenu = (path: string): MenuEntry[] => [
    { label: INSIGHTS_WORDS.showFileHistory, feature: 'file-history.file', run: () => ask({ kind: 'fileHistory', path }) },
    { label: INSIGHTS_WORDS.ofThisFile, run: () => ask({ kind: 'ofFile', path }) },
    'separator',
    { label: INSIGHTS_WORDS.openFile, icon: 'OPEN_FILE', run: () => ask({ kind: 'openFile', path }) },
  ];
  const personMenu = (name: string, email: string): MenuEntry[] => [
    { label: INSIGHTS_WORDS.showCommits, icon: 'TIMELINE', run: () => ask({ kind: 'author', name }) },
    { label: INSIGHTS_WORDS.copyEmail, icon: 'COPY', run: () => ask({ kind: 'copyEmail', email }) },
  ];
  /** A row acts on `Enter` as on a click. */
  const onEnter = (run: () => void) => (event: { key: string }) => {
    if (event.key === 'Enter') run();
  };

  return (
    <main className="setup-page insights-page">
      <header>
        <div className="insights-head">
          <h1>{titleText(info.name)}</h1>
          <button className="button" title={INSIGHTS_WORDS.branchTitle} onClick={menu(branches)}>
            {branchName(info.branch)}
            <Icon name="chevron-down" />
          </button>
          {info.path && (
            <>
              <span className="muted insights-path">{info.path.path}</span>
              <button className="button" title={INSIGHTS_WORDS.wholeRepositoryTitle} onClick={() => ask({ kind: 'wholeRepository' })}>
                {INSIGHTS_WORDS.wholeRepository}
              </button>
            </>
          )}
          <span className="grow" />
          <span className="insights-spans" role="group" aria-label="Span">
            {SPANS.map((span) => (
              <button
                key={span}
                className={span === info.span ? 'button insights-span chosen' : 'button insights-span'}
                aria-pressed={span === info.span}
                title={SPAN_WORDS[span].title}
                onClick={() => span !== info.span && ask({ kind: 'span', span })}
              >
                {SPAN_WORDS[span].label}
              </button>
            ))}
          </span>
          <button className="button" title={INSIGHTS_WORDS.refreshTitle} onClick={() => ask({ kind: 'refresh' })}>
            <Icon name="refresh" />
            {INSIGHTS_WORDS.refresh}
          </button>
        </div>
        <p className={info.failed ? 'note insights-summary' : 'muted insights-summary'}>{summaryLine(info)}</p>
        {numbers?.isCapped && <p className="note">{INSIGHTS_WORDS.capped}</p>}
      </header>

      {numbers && <Weeks weeks={numbers.weeks} />}

      {numbers && listsFiles(info) && (
        <section aria-label={INSIGHTS_WORDS.files}>
          <h2>
            {INSIGHTS_WORDS.files}{' '}
            {numbers.filesCount > numbers.files.length && <span className="muted insights-more">{filesListedText(numbers.files.length, numbers.filesCount)}</span>}
          </h2>
          <ul className="lfs-rows" role="list">
            {numbers.files.map((file) => {
              const history = () => ask({ kind: 'fileHistory', path: file.path });
              return (
                <li key={file.path} className="lfs-row insights-row" tabIndex={0} onClick={history} onKeyDown={onEnter(history)} onContextMenu={menu(fileMenu(file.path))}>
                  <EntryIcon path={file.path} folder={false} />
                  <span className="grow lfs-path">{file.path}</span>
                  <Counts commits={file.commits} most={numbers.files[0].commits} lines={file.lines} />
                </li>
              );
            })}
          </ul>
        </section>
      )}

      {numbers && (
        <section aria-label={INSIGHTS_WORDS.people}>
          <h2>
            {INSIGHTS_WORDS.people}{' '}
            {numbers.peopleCount > numbers.people.length && <span className="muted insights-more">{peopleListedText(numbers.people.length, numbers.peopleCount)}</span>}
          </h2>
          <ul className="lfs-rows" role="list">
            {numbers.people.map((person) => {
              const commits = () => ask({ kind: 'author', name: person.name });
              return (
                <li
                  key={person.name}
                  className="lfs-row insights-row"
                  tabIndex={0}
                  title={person.email}
                  onClick={commits}
                  onKeyDown={onEnter(commits)}
                  onContextMenu={menu(personMenu(person.name, person.email))}
                >
                  <span className="grow lfs-path">{person.name}</span>
                  <Counts commits={person.commits} most={numbers.people[0].commits} lines={person.lines} />
                </li>
              );
            })}
          </ul>
        </section>
      )}
    </main>
  );
}
