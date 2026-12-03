import { useCallback, useEffect, useMemo, useRef, useState, type CSSProperties, type MouseEvent } from 'react';
import { mergedCommits } from '../shared/graph';
import { WORKTREE, type CommitDetail, type Comparison, type Filter, type Loading, type Row, type Search, type TabKept } from '../shared/protocol';
import { checkedOutBranch, stashName } from '../shared/state';
import type { ShownState } from '../shared/stateParts';
import { BisectBanner } from './BisectBanner';
import { CommitList, useTrace } from './CommitList';
import type { Label, SelectMode } from './CommitLabels';
import { buildLabels, labelParts, unpushedOf } from './labels';
import { Compare } from './Compare';
import { useMenu } from './ContextMenu';
import { checksOf } from '../shared/checks';
import { useChecks } from './Checks';
import { Detail } from './Detail';
import { workingMarks } from './FileRow';
import { FilterBar } from './FilterBar';
import { Icon } from './Icon';
import { OperationBanner } from './OperationBanner';
import { WorktreeBanner } from './WorktreeBanner';
import { RebaseEditor } from './RebaseEditor';
import { RefsTree } from './RefsTree';
import { Sash } from './Sash';
import { Toolbar } from './Toolbar';
import { dragging } from './drag';
import {
  branchMenu,
  canCherryPick,
  canFormatPatch,
  canReword,
  canSquash,
  cherryPickMany,
  commitMenu,
  dropMenu,
  formatPatch,
  openBranch,
  openRemoteBranch,
  remoteBranchMenu,
  selectionMenu,
  squash,
  stashMenu,
  tagMenu,
  upstreamEntries,
  type Comparing,
} from './menus';
import { ALL_FOLDED, foldedAmong, foldMerge, NO_FOLDS, recallFolds, rememberFolds, withoutGone, type Folds } from './folds';
import { keptViews } from './kept';
import { addedUnder, listingOf } from './pages';
import { type Loaded, Placeholder, loadedOf } from './Placeholder';
import { receive } from './received';
import { loadUiState, onMessage, post, saveUiState } from './vscode';

const NONE: ReadonlySet<string> = new Set();
/** What a repository that is not a shallow clone has of the commits whose parents were not fetched. */
const NO_SHALLOW: readonly string[] = [];
/**
 * The widths of the panes beside the commits, in pixels, until they are dragged to others. The graph chooses its own,
 * and the details have a height instead when they are under the commits, where they start with half of the view.
 */
const WIDTHS: { refsWidth: number; detailWidth: number; graphWidth: number | null; detailHeight: number | null } = {
  refsWidth: 210,
  detailWidth: 320,
  graphWidth: null,
  detailHeight: null,
};

/** A search of the whole history, and the commits git found for it: null while it is looking. */
interface Find {
  search: Search;
  hashes: string[] | null;
  more: boolean;
  /** Git refused it: asking again would only be refused again. */
  failed?: boolean;
}

/** Whether the page is a tab of the graph in the editor, which VS Code brings back after a reload. */
const IN_TAB = document.body.dataset.tab === 'graph';
/** Whether that tab is the one that follows the repository chosen, not one kept on a repository (`repo.tab-follows`). */
const FOLLOWS = document.body.dataset.follows === 'true';

/** A filter as a tab keeps it: the names a file had before are found again when it is read. */
const withoutRenames = (filter: Filter | null): Filter | null => {
  if (filter?.kind !== 'path' || !filter.renamedFrom) return filter;
  const { renamedFrom: _found, ...kept } = filter;
  return kept;
};

const sameSearch = (one: Search, other: Search) => one.kind === other.kind && one.query === other.query;

/** What the graph shows of a repository beside its commits, kept while another is shown (`repo.keep-open`). */
interface Shown {
  selected: string | null;
  marked: ReadonlySet<string>;
  detail: CommitDetail | null;
  find: Find | null;
  comparing: Comparing | null;
  comparison: Comparison | null;
}

/** `compact` is the graph as it fits in the side bar: the commits and their details, with the references left to the view beside it. */
export function App({ compact = false }: { compact?: boolean }) {
  const [state, setState] = useState<ShownState | null>(null);
  const [loaded, setLoaded] = useState<Loaded>(false);
  const [selected, setSelected] = useState<string | null>(null);
  // The commits selected together with Ctrl or Shift. Empty when only `selected` is.
  const [marked, setMarked] = useState<ReadonlySet<string>>(NONE);
  const [detail, setDetail] = useState<CommitDetail | null>(null);
  const [busy, setBusy] = useState<string | null>(null);
  /** Whether the operation running is a test of `bisect.run` whose plan was confirmed. */
  const [testing, setTesting] = useState(false);
  const [loading, setLoading] = useState<Loading | null>(null);
  const [query, setQuery] = useState('');
  const [find, setFind] = useState<Find | null>(null);
  const [reveal, setReveal] = useState<{ hash: string } | null>(null);
  const [rebase, setRebase] = useState<Row[] | null>(null);
  // The commit whose message is being changed in the details.
  const [editing, setEditing] = useState<string | null>(null);
  const [comparing, setComparing] = useState<Comparing | null>(null);
  const [comparison, setComparison] = useState<Comparison | null>(null);
  const [{ refsWidth, detailWidth, graphWidth, detailHeight }, setWidths] = useState(() => loadUiState(WIDTHS));
  const resize = (changed: Partial<typeof WIDTHS>) => setWidths((widths) => ({ ...widths, ...changed }));
  // The references can be put away, to leave their room to the commits.
  const [refsHidden, setRefsHidden] = useState(() => loadUiState({ refsHidden: false }).refsHidden);
  const openMenu = useMenu();
  const selectedRef = useRef(selected);
  selectedRef.current = selected;
  const comparingRef = useRef(comparing);
  comparingRef.current = comparing;
  const rootRef = useRef<string | null>(null);
  // Where the reference of notes was at the last state, which tells when the note of the commit selected is read again.
  const notesTipRef = useRef<string | null>(null);
  const findRef = useRef(find);
  findRef.current = find;
  const rowsRef = useRef<Row[]>([]);
  rowsRef.current = state?.rows ?? [];
  // Whether the first commit of what a search finds is to be shown: of a search just asked, not of one repeated.
  const jumpRef = useRef(false);
  // What the repository shown has selected, found and compared, to keep once it is left.
  const shownRef = useRef<Shown>({ selected, marked, detail, find, comparing, comparison });
  shownRef.current = { selected, marked, detail, find, comparing, comparison };

  /** Shows a commit in the detail pane, leaving alone whatever else is selected with it. */
  const show = useCallback((hash: string | null) => {
    setSelected(hash);
    setDetail(null);
    setComparing(null);
    setEditing(null);
    if (hash) post({ type: 'getDetail', hash });
  }, []);

  const select = useCallback(
    (hash: string | null) => {
      setMarked(NONE);
      show(hash);
    },
    [show],
  );

  /** Shows again what a repository kept when it was left: the commits selected, their details, a search, a comparison. */
  const restore = useCallback((kept: Shown) => {
    setSelected(kept.selected);
    setMarked(kept.marked);
    setDetail(kept.detail);
    setFind(kept.find);
    setComparing(kept.comparing);
    setComparison(kept.comparison);
    setEditing(null);
    // The uncommitted changes may be others by now.
    if (kept.selected === WORKTREE) post({ type: 'getDetail', hash: WORKTREE });
  }, []);

  const compare = useCallback((next: Comparing) => {
    setComparing(next);
    setComparison(null);
    post({ type: 'getComparison', from: next.from, to: next.to });
  }, []);

  // The history the graph brings out, of the label, the branch beside it or the branch in the side bar the pointer rests on.
  const [traced, trace] = useTrace();
  // The merges whose commits the graph folds into one row, or all of them but some, kept for each repository.
  const [folds, setFolds] = useState<Folds>(NO_FOLDS);

  useEffect(() => {
    const stop = onMessage((message) => {
      if (message.type === 'state') {
        const next = receive(message);
        setState(next);
        setLoaded(loadedOf(message));
        const root = next?.root ?? null;
        if (root !== rootRef.current) {
          // Another repository: what was selected or being edited belongs to the previous one, which keeps it while
          // the setting says so, and the one shown gets back what it kept.
          const left = rootRef.current;
          rootRef.current = root;
          const keep = next?.keepOpen === true;
          if (!keep) keptViews.forget();
          if (keep && left) keptViews.leave(left, 'graph', shownRef.current);
          const back = keep && root ? keptViews.back<Shown>(root, 'graph') : undefined;
          if (back) restore(back);
          else {
            select(null);
            setFind(null);
          }
          setFolds(root ? recallFolds(loadUiState({ foldedMerges: null as unknown }).foldedMerges, root) : NO_FOLDS);
          setRebase(null);
        } else if (selectedRef.current === WORKTREE) {
          // The list of uncommitted files is the only detail that goes stale, when what is not committed changed.
          if (!next?.changes) select(null);
          else if (message.parts?.includes('workingTree') ?? true) post({ type: 'getDetail', hash: WORKTREE });
        } else if (selectedRef.current && (next?.notes?.tip ?? null) !== notesTipRef.current) {
          // And the note of a commit, when the reference of notes moved, as after Edit note….
          post({ type: 'getDetail', hash: selectedRef.current });
        }
        notesTipRef.current = next?.notes?.tip ?? null;
      } else if (message.type === 'detail') {
        if (message.hash === selectedRef.current) setDetail(message.detail);
      } else if (message.type === 'busy') {
        setBusy(message.title);
        setTesting(message.testing === true);
      } else if (message.type === 'loading') {
        setLoading(message.what);
      } else if (message.type === 'comparison') {
        const { from, to } = message.comparison;
        if (from === comparingRef.current?.from && to === comparingRef.current.to) setComparison(message.comparison);
      } else if (message.type === 'reveal') {
        select(message.hash);
        setReveal({ hash: message.hash });
      } else if (message.type === 'trace') {
        trace(message.hash);
      } else if (message.type === 'found') {
        const asked = findRef.current?.search;
        if (asked && sameSearch(asked, message.search)) {
          setFind({ search: asked, hashes: message.hashes, more: message.more, failed: message.failed });
        }
      }
    });
    post({ type: 'ready' });
    return stop;
  }, [select, trace, restore]);

  useEffect(() => {
    saveUiState({ refsWidth, detailWidth, graphWidth, detailHeight, refsHidden });
  }, [refsWidth, detailWidth, graphWidth, detailHeight, refsHidden]);

  // A tab of the graph keeps what it shows in the state of its page, which VS Code gives back after a reload (`repo.keep-tabs`).
  const keptRoot = state?.root;
  const keptFilter = state?.filter;
  const keptScope = state?.scope;
  useEffect(() => {
    if (!IN_TAB || !keptRoot) return;
    const tab: TabKept = { root: keptRoot, filter: withoutRenames(keptFilter ?? null), scope: keptScope ?? null, follows: FOLLOWS };
    saveUiState({ tab });
  }, [keptRoot, keptFilter, keptScope]);

  // The folds stay while the view is hidden, when it is loaded again and after VS Code restarts.
  useEffect(() => {
    const root = rootRef.current;
    if (root) saveUiState({ foldedMerges: rememberFolds(loadUiState({ foldedMerges: null as unknown }).foldedMerges, root, folds) });
  }, [folds]);

  // A merge that is no longer in the history, after a rebase or a reset, is forgotten once the whole history is loaded.
  const stateRows = state?.rows;
  const whole = !!state && !state.hasMore && !state.filter && !state.scope && !state.firstParent;
  useEffect(() => {
    if (whole && stateRows) setFolds((previous) => withoutGone(previous, stateRows));
  }, [whole, stateRows]);

  // Worked out again only when a part they are made of was sent again, not at each state.
  const labels = useMemo(() => (state ? buildLabels(state) : new Map<string, Label[]>()), labelParts(state));
  const branches = state?.branches;
  const remoteBranches = state?.remoteBranches;
  const unpushed = useMemo(() => (state ? unpushedOf(state) : new Map<string, string>()), [branches, remoteBranches, stateRows]);
  // How the checks of the commits in sight went on GitHub, asked as the list draws them (`github.check-mark`).
  const checks = useChecks(state?.root ?? null, state?.hosting?.service === 'gitHub', state?.pulls);
  const askChecks = useCallback((hashes: string[]) => checks.ask(hashes, selected, unpushed), [checks.ask, selected, unpushed]);
  // The merges folded, those loaded later too while all of them are, and whether some of them are among the commits loaded.
  const folded = useMemo(() => foldedAmong(folds, stateRows ?? []), [folds, stateRows]);
  const someFolded = useMemo(() => !!stateRows?.some((row) => folded.has(row.hash)), [folded, stateRows]);

  const highlighted = useMemo(() => {
    const needle = query.trim().toLowerCase();
    if (!state || !needle) return null;
    const found: string[] = [];
    // A hash is matched from its start, and by four characters at least: "add" and "bed" are words before they are
    // hexadecimal digits, and somewhere in forty of those they are bound to turn up.
    const hash = /^[0-9a-f]{4,}$/.test(needle);
    // The uncommitted changes are a row of the list, not a commit to find.
    for (const row of state.commits) {
      const haystack = `${row.subject}\n${row.author}`.toLowerCase();
      if (haystack.includes(needle) || (hash && row.hash.startsWith(needle))) found.push(row.hash);
    }
    return found;
  }, [state?.commits, query]);
  // What git found in the whole history, or what the loaded commits have of the text being typed.
  const matches = find ? find.hashes : highlighted;

  const jump = useCallback(
    (hash: string) => {
      select(hash);
      setReveal({ hash });
    },
    [select],
  );

  /**
   * A commit a search found, or the one of a branch, tag or worktree, can be further back than the history is loaded,
   * or left out of what the graph shows: then it is asked for.
   */
  const goTo = useCallback(
    (hash: string) => {
      if (rowsRef.current.some((row) => row.hash === hash)) jump(hash);
      else post({ type: 'goTo', revision: hash });
    },
    [jump],
  );

  const step = useCallback(
    (by: 1 | -1) => {
      if (!matches?.length) return;
      const index = selected ? matches.indexOf(selected) : -1;
      const first = by > 0 ? 0 : matches.length - 1;
      goTo(matches[index < 0 ? first : (index + by + matches.length) % matches.length]);
    },
    [matches, selected, goTo],
  );

  const search = useCallback(
    (wanted: Search | null, by: 1 | -1) => {
      const current = findRef.current;
      if (!wanted) return setFind(null);
      // Asked again, it goes on from what it found; and while git is looking there is nothing to add.
      if (current && sameSearch(current.search, wanted)) return current.hashes ? step(by) : undefined;
      jumpRef.current = true;
      setFind({ search: wanted, hashes: null, more: false });
      post({ type: 'find', search: wanted });
    },
    [step],
  );

  // The first of what a search found is shown as soon as it is known, unless the selected commit is one of them.
  const found = find?.hashes;
  useEffect(() => {
    if (!found || !jumpRef.current) return;
    jumpRef.current = false;
    if (found.length && !found.includes(selectedRef.current ?? '')) goTo(found[0]);
  }, [found, goTo]);

  // What was found is of the history as it was: when the commits change, a commit, a fetch or a filter later, it is found again.
  // Not when more of them come under the same ones, the pages of a read: git was asked of the whole history.
  const rows = state?.rows;
  const searchedRef = useRef<Row[] | undefined>(undefined);
  useEffect(() => {
    const before = searchedRef.current;
    searchedRef.current = rows;
    const current = findRef.current;
    if (!rows || (before && addedUnder(before, rows))) return;
    if (current?.hashes && !current.failed) post({ type: 'find', search: current.search });
  }, [rows]);

  if (!state) return <Placeholder loaded={loaded} />;

  const markedRows = marked.size > 1 ? state.rows.filter((row) => marked.has(row.hash)) : [];
  const at = matches && selected ? matches.indexOf(selected) : -1;
  const hasDetail = !!(selected || comparing);

  const onRowSelect = (hash: string, mode: SelectMode) => {
    // The uncommitted changes and the stashes are not commits of the history, and cannot be selected along with some.
    const apart = (one: string | null) => one === WORKTREE || state.rows.some((row) => row.hash === one && row.stash);
    const anchor = apart(selected) ? null : selected;
    if (mode === 'single' || apart(hash) || !anchor) return select(hash);
    if (mode === 'range') {
      const from = state.rows.findIndex((row) => row.hash === anchor);
      const to = state.rows.findIndex((row) => row.hash === hash);
      if (from < 0 || to < 0) return select(hash);
      const range = state.rows.slice(Math.min(from, to), Math.max(from, to) + 1).filter((row) => row.hash !== WORKTREE && !row.stash);
      setMarked(range.length > 1 ? new Set(range.map((row) => row.hash)) : NONE);
      return;
    }
    const next = new Set(marked.size ? marked : [anchor]);
    const added = !next.delete(hash);
    if (added) next.add(hash);
    if (next.size < 2) return select([...next][0] ?? null);
    setMarked(next);
    if (added || hash === selected) show(added ? hash : [...next][0]);
  };

  // Only a history with its lines has merges to fold: not what a search finds.
  const connected = !state.filter || state.filter.kind === 'path' || state.filter.kind === 'lines' || state.filter.kind === 'ref';
  const fold = (merge: string) => setFolds((previous) => foldMerge(previous, merge, true));

  const onRowMenu = (event: MouseEvent, row: Row) => {
    if (markedRows.length > 1 && marked.has(row.hash)) return openMenu(event, selectionMenu(markedRows, state, compare));
    const before = selected;
    select(row.hash);
    // A stash is applied, popped or dropped, as where it is listed; it is no commit to rebase or cherry-pick.
    const stash = row.stash !== undefined && state.stashes.find((candidate) => stashName(candidate) === row.stash);
    if (stash) return openMenu(event, stashMenu(stash));
    openMenu(
      event,
      commitMenu(row, state, {
        selected: before,
        onInteractiveRebase: setRebase,
        onCompare: compare,
        onEditMessage: () => {
          select(row.hash);
          setEditing(row.hash);
        },
        onFold: connected && mergedCommits(state.rows, row.hash).size ? () => fold(row.hash) : undefined,
      }),
    );
  };

  const dropEntries = (row: Row) => {
    const source = dragging();
    return source ? dropMenu(source, row, state) : [];
  };

  const onLabelMenu = (event: MouseEvent, label: Label, row: Row) => {
    const branch = label.kind === 'branch' && state.branches.find((candidate) => candidate.name === label.name);
    const remote = label.kind === 'remote' && state.remoteBranches.find((candidate) => candidate.name === label.name);
    const tag = label.kind === 'tag' && state.tags.find((candidate) => candidate.name === label.name);
    // A label that stands for the upstream too has what only the upstream has under the entries of the branch.
    const upstream = branch && label.remote ? branch.upstream : undefined;
    if (branch) openMenu(event, [...branchMenu(branch, state, compare), ...(upstream ? upstreamEntries(upstream, state) : [])]);
    else if (remote) openMenu(event, remoteBranchMenu(remote, state, compare));
    else if (tag) openMenu(event, tagMenu(tag, state, compare));
    else onRowMenu(event, row);
  };

  // A branch is checked out as it is where it is listed; tags and the marks of a bisect open their commit.
  const labelOpen = (label: Label) => {
    const branch = label.kind === 'branch' && state.branches.find((candidate) => candidate.name === label.name);
    const remote = label.kind === 'remote' && state.remoteBranches.find((candidate) => candidate.name === label.name);
    return branch ? openBranch(branch, state) : remote ? openRemoteBranch(remote, state) : undefined;
  };

  return (
    // The islands are the Graph view's: the graph in the side bar is too narrow for the gaps between them.
    <div className={`app${state.islands && !compact ? ' islands' : ''}`}>
      <Toolbar
        state={state}
        busy={busy}
        compact={compact}
        matches={matches && { count: matches.length, index: at < 0 ? null : at, more: !!find?.more }}
        searching={!!find && !find.hashes}
        refsHidden={refsHidden}
        onToggleRefs={() => setRefsHidden((hidden) => !hidden)}
        onFoldAll={connected ? (fold) => setFolds(fold ? ALL_FOLDED : NO_FOLDS) : undefined}
        folded={folds.all ? 'all' : someFolded ? 'some' : 'none'}
        onQuery={setQuery}
        onSearch={search}
        onStep={step}
      />
      {/* In the side bar the Changes view, right above, already says what is under way. */}
      {!compact && <WorktreeBanner state={state} busy={busy !== null} />}
      {!compact && <OperationBanner state={state} busy={busy !== null} />}
      {!compact && <BisectBanner state={state} busy={busy !== null} testing={testing} onShow={jump} />}
      <FilterBar state={state} />
      {markedRows.length > 1 && (
        <div className="filterbar" role="status">
          <Icon name="checklist" />
          <span className="grow">
            {markedRows.length} commits selected
            <span className="muted"> · Ctrl+click adds or removes one, Shift+click selects up to there</span>
          </span>
          {canSquash(markedRows, state) && (
            <button className="button" disabled={busy !== null} title="Makes them one commit, with a message you give" onClick={() => squash(markedRows)}>
              <Icon name="combine" />
              Squash into one
            </button>
          )}
          {canCherryPick(markedRows, state) && (
            <button
              className="button"
              disabled={busy !== null}
              title="Applies them oldest first, as one operation"
              onClick={() => {
                cherryPickMany(markedRows);
                setMarked(NONE);
              }}
            >
              <Icon name="git-commit" />
              Cherry-pick onto {checkedOutBranch(state) ?? 'HEAD'}
            </button>
          )}
          {canFormatPatch(markedRows) && (
            <button
              className="button"
              title="Copies them as one patch, oldest first, with their authors and messages, for git am to make them again"
              onClick={() => formatPatch(markedRows)}
            >
              <Icon name="copy" />
              Copy as patch
            </button>
          )}
          <button className="button" onClick={() => setMarked(NONE)}>
            <Icon name="close" />
            Clear selection
          </button>
        </div>
      )}
      <div
        className={`main${hasDetail ? ' has-detail' : ''}${compact ? ' compact' : ''}${refsHidden ? ' no-refs' : ''}`}
        style={
          {
            '--refs-width': `${refsWidth}px`,
            '--detail-width': `${detailWidth}px`,
            ...(detailHeight === null ? {} : { '--detail-height': `${detailHeight}px` }),
          } as CSSProperties
        }
      >
        {!compact && !refsHidden && <RefsTree state={state} selected={selected} onSelect={goTo} onCompare={compare} onReveal={goTo} onTrace={trace} />}
        {!compact && !refsHidden && (
          <Sash pane="refs" width={refsWidth} onResize={(width) => resize({ refsWidth: width })} onReset={() => resize({ refsWidth: WIDTHS.refsWidth })} />
        )}
        <CommitList
          root={state.root}
          listing={listingOf(state)}
          keepOpen={state.keepOpen}
          rows={state.rows}
          draft={state.draft}
          empty={state.filter ? 'No commits found' : state.head.commit ? 'No commits to show' : 'No commits yet'}
          hasMore={state.hasMore}
          loading={loading}
          labels={labels}
          matches={matches}
          graphWidth={graphWidth}
          onGraphWidth={(width) => resize({ graphWidth: width })}
          selected={selected}
          marked={marked}
          reveal={reveal}
          onSelect={onRowSelect}
          onOpen={(hash) => post({ type: 'openCommit', hash })}
          labelOpen={labelOpen}
          tall={compact || !state.compactRows}
          onRowMenu={onRowMenu}
          onLabelMenu={onLabelMenu}
          dragSource={(label, row) => {
            if (!label) return row.hash === WORKTREE || row.stash ? null : { kind: 'commit', hash: row.hash, isMerge: row.parents.length > 1 };
            if (label.kind !== 'branch' && label.kind !== 'remote') return null;
            return { kind: 'branch', name: label.name, hash: row.hash, local: label.kind === 'branch', current: !!label.current };
          }}
          canDrop={(row) => !row.stash && dropEntries(row).length > 0}
          onDrop={(event, row) => openMenu(event, dropEntries(row))}
          traced={traced}
          onTrace={trace}
          unpushed={unpushed}
          checks={checks.kept}
          onInSight={askChecks}
          traceSelected={state.traceSelected}
          columns={state.graphColumns}
          head={state.head.commit}
          dateSeparators={state.dateSeparators}
          oneLane={state.oneLane}
          folded={connected ? folded : NONE}
          onFold={connected ? fold : undefined}
          onUnfold={(merge) => setFolds((previous) => foldMerge(previous, merge, false))}
          shallow={state.shallow ?? NO_SHALLOW}
        />
        {hasDetail && !compact && (
          <Sash
            pane="detail"
            width={detailWidth}
            onResize={(width) => resize({ detailWidth: width })}
            onReset={() => resize({ detailWidth: WIDTHS.detailWidth })}
          />
        )}
        {/* The same pane when it is under the commits, in a narrow view and in the side bar: the style sheet shows the one that fits. */}
        {hasDetail && (
          <Sash pane="stack" width={detailHeight} onResize={(height) => resize({ detailHeight: height })} onReset={() => resize({ detailHeight: null })} />
        )}
        {comparing ? (
          <Compare
            comparing={comparing}
            comparison={comparison}
            onSwap={() => compare({ from: comparing.to, to: comparing.from, fromName: comparing.toName, toName: comparing.fromName })}
            onJump={jump}
            onClose={() => setComparing(null)}
          />
        ) : (
          selected && (
            <Detail
              hash={selected}
              detail={detail}
              changes={{ stash: state.head.commit !== null, discardAll: !state.operation, marks: workingMarks(state.workingTree) }}
              reword={canReword(selected, state)}
              editing={editing === selected}
              onEditing={(on) => setEditing(on ? selected : null)}
              onJump={jump}
              onClose={() => select(null)}
              checks={checksOf(checks.kept, selected)}
            />
          )
        )}
        {rebase && <RebaseEditor range={rebase} branch={checkedOutBranch(state)} onClose={() => setRebase(null)} />}
      </div>
    </div>
  );
}
