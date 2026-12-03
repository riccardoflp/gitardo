import {
  WORKTREE,
  type Action,
  type Branch,
  type Commit,
  type Comparing,
  type DiffSource,
  type FileChange,
  type RemoteBranch,
  type RepoState,
  type Row,
  type Stash,
  type Submodule,
  type Tag,
  type Upstream,
  type Worktree,
} from '../shared/protocol';
import { samePath } from '../shared/paths';
import type { RepositoryRow, ShownParts } from '../shared/repositories';
import { checkedOutBranch, stashName, upstreamBranch, upstreamName } from '../shared/state';
import { pullNumber, pullWords } from '../shared/hosting';
import { canFastForward, isHome, nameOnRemote, pullOf, pushedName, refArg, worktreeOf } from '../shared/refs';
import { submoduleFolder, submoduleStatus } from '../shared/submodules';

export { pullOf, pushedName };
import { scopeRefs, toggleScopeRef } from '../shared/scope';
import { notPushedCount } from '../shared/tagMarks';
import { hasDiverged, upstreamOf } from '../shared/rangeDiff';
import type { MenuEntry } from './ContextMenu';
import type { DragSource } from './drag';
import { shortHash } from './util';
import { post } from './vscode';

export const act = (action: Action) => post({ type: 'action', action });
const copy = (text: string) => post({ type: 'copy', text });

/**
 * Merges as the settings of git say, a fast-forward when one is possible, and after it asks for the other ways: always
 * a merge commit, a fast-forward only, or a squash.
 */
const mergeEntries = (label: string, ref: string): MenuEntry[] => [
  { label, feature: 'merge.into-current', run: () => act({ kind: 'merge', ref }) },
  { label: `${label}…`, hint: 'choose how', feature: 'merge.choose-way', run: () => act({ kind: 'merge', ref, mode: 'ask' }) },
];

/** Merging or rebasing only makes sense against something other than the commit already checked out. */
function integrate(ref: string, hash: string, state: RepoState): MenuEntry[] {
  if (!state.head.commit || hash === state.head.commit) return [];
  const current = checkedOutBranch(state) ?? 'HEAD';
  return [...mergeEntries(`Merge into ${current}`, ref), { label: `Rebase ${current} onto this`, feature: 'rebase.onto', run: () => act({ kind: 'rebase', onto: ref }) }];
}

/**
 * The commits from HEAD down to `hash`, newest first, if they form a single line without merges: what an interactive
 * rebase starting at `hash` would rewrite. Returns null when `hash` is not reachable that way among the loaded rows.
 */
export function rebaseRange(hash: string, state: RepoState): Row[] | null {
  const byHash = new Map(state.rows.map((row) => [row.hash, row]));
  const range: Row[] = [];
  for (let at = state.head.commit; at; ) {
    const row = byHash.get(at);
    if (!row || row.parents.length > 1) return null;
    range.push(row);
    if (at === hash) return range;
    at = row.parents[0] ?? null;
  }
  return null;
}

export type { Comparing };

function compareWithHead(name: string, hash: string, state: RepoState, onCompare: (comparing: Comparing) => void): MenuEntry {
  const head = state.head.commit;
  if (!head || hash === head) return null;
  const current = checkedOutBranch(state) ?? 'HEAD';
  return { label: `Compare with ${current}`, feature: 'compare.with-current', run: () => onCompare({ from: hash, to: head, fromName: name, toName: current }) };
}

/** Asks what to compare it with: any branch, tag or commit. */
const compareWith = (name: string, hash: string): MenuEntry => ({
  label: 'Compare with…',
  feature: 'compare.with',
  run: () => post({ type: 'compare', from: { name, hash } }),
});

/**
 * Narrows the graph to the history of a branch or tag, by its full name; or, when the graph is narrowed already, adds
 * it to the ones shown or takes it out.
 */
function scopeEntries(ref: string, state: RepoState): MenuEntry[] {
  const { scope } = state;
  const chosen = scope ? scopeRefs(scope, state) : [];
  const all = { label: 'Show all branches', icon: 'SHOW' as const, run: () => post({ type: 'setScope', scope: null }) };
  // Taking out the only one shown would leave nothing: what is left to do is to show everything.
  if (chosen.length === 1 && chosen[0] === ref) return [all];
  return [
    { label: 'Show only this history', icon: 'FILTER', run: () => post({ type: 'setScope', scope: { kind: 'refs', refs: [ref] } }) },
    scope && {
      label: chosen.includes(ref) ? 'Hide this history' : 'Show this history too',
      icon: chosen.includes(ref) ? 'HIDE' : 'SHOW',
      run: () => post({ type: 'setScope', scope: toggleScopeRef(scope, ref, state) }),
    },
    scope && all,
  ];
}

/**
 * Goes to the commit in the graph, which loads it when it is further back than the history is loaded or left out of
 * what the graph shows. Only where the reference is listed apart from its commit: on a label of the graph it is there.
 */
function revealEntry(hash: string, onReveal: ((hash: string) => void) | undefined): MenuEntry {
  return onReveal ? { label: 'Show in the graph', icon: 'TIMELINE', run: () => onReveal(hash) } : null;
}

/**
 * Marks a branch as a favorite, or no longer: the favorites are listed first among the references. Its name is said
 * where the menu is of more than one branch.
 */
function favoriteEntry(ref: string, state: RepoState, name?: string): MenuEntry {
  const favorite = state.favorites.includes(ref);
  const which = name ? ` ${name}` : '';
  return {
    label: favorite ? `Remove${which} from favorites` : `Add${which} to favorites`,
    icon: 'FAVORITE',
    run: () => post({ type: 'setFavorite', ref, favorite: !favorite }),
  };
}

interface CommitMenuTools {
  /** The commit that was selected before this one was clicked, if any. */
  selected: string | null;
  onInteractiveRebase(range: Row[]): void;
  onCompare(comparing: Comparing): void;
  /** Opens the message of the commit in the details, to change it. */
  onEditMessage(): void;
  /** For a merge whose commits can be folded into one row in the graph: folds them. */
  onFold?(): void;
}

/**
 * Whether the message of a commit can be changed: the last one by amending it, merge or not, an older one by a rebase
 * of it and the line of commits after it, which has no merge, while nothing else is going on.
 */
export function canReword(hash: string, state: RepoState): boolean {
  if (hash === WORKTREE || state.operation || state.bisect) return false;
  return hash === state.head.commit || rebaseRange(hash, state) !== null;
}

/**
 * Whether these commits can be squashed into one: they follow one another on the line before HEAD, without merges,
 * while nothing else is going on. `rows` are in the order of the graph, newest first.
 */
export function canSquash(rows: Row[], state: RepoState): boolean {
  if (rows.length < 2 || state.operation || state.bisect) return false;
  const range = rebaseRange(rows[rows.length - 1].hash, state);
  return !!range && rows.every((row, index) => range[range.length - rows.length + index].hash === row.hash);
}

export const squash = (rows: Row[]) => act({ kind: 'squash', hashes: rows.map((row) => row.hash) });

/** What can be done with the changes that are not committed, all at once. */
export function changesMenu(state: RepoState): MenuEntry[] {
  const { staged, unstaged, untracked, conflicted } = state.workingTree;
  return [
    // Git has nothing to stash onto before the first commit.
    state.head.commit !== null && { label: 'Stash changes…', feature: 'stash.push', run: () => act({ kind: 'stashPush' }) },
    state.head.commit !== null && staged.length > 0 && { label: 'Stash staged changes…', feature: 'stash.push-staged', run: () => act({ kind: 'stashPush', staged: true }) },
    'separator',
    // Staging everything would mark the conflicts resolved, markers and all.
    unstaged.length + untracked.length > 0 && !conflicted.length && { label: 'Stage all changes', feature: 'changes.stage-all', run: () => act({ kind: 'stageAll' }) },
    staged.length > 0 && { label: 'Unstage all changes', feature: 'changes.unstage-all', run: () => act({ kind: 'unstageAll' }) },
    // Each staged change goes to the commit not pushed that last changed its lines; the engine says which before it runs.
    staged.length > 0 && state.head.commit !== null && !conflicted.length && !state.operation && { label: 'Absorb staged changes…', feature: 'fixup.absorb', run: () => act({ kind: 'absorb' }) },
    'separator',
    // In the middle of a merge or a rebase, aborting it is what goes back.
    !state.operation && { label: 'Discard all changes…', danger: true, feature: 'changes.discard-all', run: () => act({ kind: 'discardChanges' }) },
  ];
}

/** A file of the **Gitardo Changes** view, as the menu of its row needs it. */
export interface ChangedFile {
  file: FileChange;
  /** How much of it is staged; null for a file only an editor has changed, which git sees nothing of. */
  staged: 'all' | 'some' | 'none' | null;
  untracked: boolean;
  /** An editor has edits of it that are not saved. */
  unsaved: boolean;
}

/** A staged rename covers two paths: unstaging only the new one would leave the deletion of the old one staged. */
export const pathsOf = (file: FileChange) => (file.originalPath ? [file.path, file.originalPath] : [file.path]);

/**
 * The menu of a changed file of the **Gitardo Changes** view (`changes.row-menu`): what its buttons do, then, under a
 * line, what has git leave it alone: **Ignore…** on a file still on disk, and on one git tracks **Stop tracking, keep on
 * disk…** and **Hide its changes from git…**. While an operation runs, what changes something cannot be chosen.
 */
export function changedFileMenu({ file, staged, untracked, unsaved }: ChangedFile, busy: boolean): MenuEntry[] {
  const change = (label: string, feature: string, action: Action): MenuEntry => ({ label, feature, disabled: busy, run: () => act(action) });
  const save = unsaved && { label: 'Save', icon: 'SAVE' as const, run: () => post({ type: 'save', paths: [file.path] }) };
  // Only its editor has changed it: there is nothing for git to stage, stash, discard or leave alone until it is saved.
  if (staged === null) return [save, { label: 'Compare with the saved file', icon: 'COMPARE', run: () => post({ type: 'compareWithSaved', path: file.path }) }];
  const onDisk = file.kind !== 'deleted';
  return [
    { label: 'Open changes', icon: 'CHANGES', run: () => post({ type: 'openDiff', source: { kind: 'change' }, file }) },
    onDisk && { label: 'Open file', icon: 'OPEN_FILE', run: () => post({ type: 'openFile', file }) },
    'separator',
    staged === 'all' ? change('Unstage', 'changes.unstage', { kind: 'unstage', paths: pathsOf(file) }) : change('Stage', 'changes.stage', { kind: 'stage', paths: [file.path] }),
    // With some of it staged, all of it goes back to HEAD.
    change('Discard changes', 'changes.discard', staged === 'none' ? { kind: 'discard', paths: [file.path] } : { kind: 'discardChanges', paths: pathsOf(file) }),
    change('Stash this file…', 'stash.push-file', { kind: 'stashPush', paths: pathsOf(file) }),
    'separator',
    onDisk && change('Ignore…', 'changes.ignore', { kind: 'ignore', path: file.path }),
    onDisk && !untracked && change('Stop tracking, keep on disk…', 'changes.stop-tracking', { kind: 'stopTracking', path: file.path }),
    onDisk && !untracked && change('Hide its changes from git…', 'changes.skip', { kind: 'hideFromGit', path: file.path }),
    'separator',
    save,
  ];
}

/**
 * The menu of a file git resolved as before (`rerere.resolved-as-before`), in place of the two sides: what git wrote,
 * marking it resolved while it is still in conflict, and forgetting the resolution.
 */
export function resolvedAsBeforeMenu(path: string, isStaged: boolean, busy: boolean): MenuEntry[] {
  const file: FileChange = { path, originalPath: null, kind: 'modified' };
  return [
    { label: 'Show what git wrote', icon: 'CHANGES', run: () => post({ type: 'openDiff', source: { kind: 'resolvedAsBefore' }, file }) },
    !isStaged && { label: 'Mark as resolved', feature: 'conflicts.mark-resolved', disabled: busy, run: () => act({ kind: 'stage', paths: [path] }) },
    { label: 'Forget this resolution…', feature: 'rerere.forget', disabled: busy, run: () => act({ kind: 'forgetResolution', path }) },
  ];
}

/** The menu of a file of **Hidden from git** (`changes.skipped-list`): its diff, the file, and showing it to git again. */
export function hiddenFileMenu(path: string, busy: boolean): MenuEntry[] {
  const file: FileChange = { path, originalPath: null, kind: 'modified' };
  return [
    { label: 'Open changes', icon: 'CHANGES', run: () => post({ type: 'openDiff', source: { kind: 'worktree' }, file }) },
    { label: 'Open file', icon: 'OPEN_FILE', run: () => post({ type: 'openFile', file }) },
    'separator',
    { label: 'Show its changes to git again', feature: 'changes.unskip', disabled: busy, run: () => act({ kind: 'showToGit', path }) },
  ];
}

/** What the **…** of the heading of **Hidden from git** offers (`changes.unskip`). */
export function hiddenGroupMenu(busy: boolean): MenuEntry[] {
  return [{ label: 'Show all to git again', feature: 'changes.unskip', disabled: busy, run: () => act({ kind: 'showToGit' }) }];
}

export function commitMenu(row: Row, state: RepoState, tools: CommitMenuTools): MenuEntry[] {
  if (row.hash === WORKTREE) return changesMenu(state);

  const { hash } = row;
  const { selected, onInteractiveRebase, onCompare, onEditMessage, onFold } = tools;
  const short = shortHash(hash);
  const isMerge = row.parents.length > 1;
  const isHead = hash === state.head.commit;
  const range = state.operation || state.bisect ? null : rebaseRange(hash, state);
  const { staged, unstaged, untracked, conflicted } = state.workingTree;
  const pending = staged.length ? 'staged' : unstaged.length + untracked.length ? 'all' : null;
  const mark = (which: 'good' | 'bad') => ({
    label: state.bisect ? `Bisect: mark as ${which}` : `Start bisect: this commit is ${which}`,
    feature: state.bisect ? 'bisect.mark' : 'bisect.start',
    run: () => act({ kind: 'bisect', mark: which, hash }),
  });
  return [
    { label: 'Open in an editor tab', icon: 'OPEN_AS_PAGE', run: () => post({ type: 'openCommit', hash }) },
    onFold && { label: 'Fold the commits it merged into one row', icon: 'FOLD', run: onFold },
    'separator',
    !isHead && { label: 'Check out commit (detached)', feature: 'branch.checkout-detached', run: () => act({ kind: 'checkout', target: 'detached', ref: hash }) },
    { label: 'Create branch here…', feature: 'branch.create', run: () => act({ kind: 'createBranch', at: hash }) },
    { label: 'Create tag here…', feature: 'tag.create', run: () => act({ kind: 'createTag', at: hash }) },
    { label: 'Create worktree here…', feature: 'worktree.create-at-commit', run: () => act({ kind: 'worktreeAdd', ref: hash, isBranch: false }) },
    'separator',
    !isHead && { label: `Cherry-pick ${short}`, feature: 'cherry-pick.commit', run: () => act({ kind: 'cherryPick', hash, isMerge }) },
    { label: `Revert ${short}`, feature: 'revert.commit', run: () => act({ kind: 'revert', hash, isMerge }) },
    'separator',
    ...integrate(hash, hash, state),
    canReword(hash, state) && { label: 'Edit message…', feature: 'message.edit', run: onEditMessage },
    ...(row.stash ? [] : noteEntries(hash, state)),
    // A merge has no one set of changes to take out, and the first commit nothing before it to go back to.
    canReword(hash, state) && row.parents.length === 1 && { label: 'Split this commit…', feature: 'split.commit', run: () => act({ kind: 'split', hash }) },
    range && {
      label: range.length === 1 ? 'Edit this commit (interactive rebase)…' : `Interactive rebase of ${range.length} commits…`,
      feature: 'rebase.interactive',
      run: () => onInteractiveRebase(range),
    },
    // Folding changes into HEAD is what amending does, so that is not offered here.
    range && !isHead && pending && !conflicted.length && {
      label: `Add ${pending} changes to this commit (fixup)`,
      feature: 'fixup.commit',
      run: () => act({ kind: 'fixup', hash, isRoot: row.parents.length === 0 }),
    },
    // Every fixup commit not pushed is folded into the commit it is for, whichever of them the menu is of.
    range && row.subject.startsWith('fixup! ') && { label: 'Squash the fixups into their commits…', feature: 'fixup.autosquash', run: () => act({ kind: 'squashFixups' }) },
    // The commit before it is made again too, so it must be on the same line.
    range && row.parents.length === 1 && rebaseRange(row.parents[0], state) && {
      label: 'Squash into the commit before it…',
      feature: 'squash.into-previous',
      run: () => act({ kind: 'squash', hashes: [row.parents[0], hash] }),
    },
    { label: `Reset ${checkedOutBranch(state) ?? 'HEAD'} to here…`, feature: 'reset.to-commit', run: () => act({ kind: 'reset', hash }) },
    'separator',
    compareWithHead(short, hash, state, onCompare),
    selected !== null && selected !== hash && selected !== WORKTREE && {
      label: `Compare with ${shortHash(selected)}, selected before`,
      feature: 'compare.selected-before',
      run: () => onCompare({ from: selected, to: hash, fromName: shortHash(selected), toName: short }),
    },
    compareWith(short, hash),
    'separator',
    !state.operation && mark('good'),
    !state.operation && mark('bad'),
    !state.operation && !state.bisect && { label: 'Bisect with a test…', feature: 'bisect.run', run: () => act({ kind: 'bisectRun', hash }) },
    'separator',
    { label: 'Copy hash', feature: 'commits.copy-hash', run: () => copy(hash) },
    { label: 'Copy message', feature: 'commits.copy-message', run: () => act({ kind: 'copyMessage', hash }) },
    canFormatPatch([row]) && { label: 'Copy as patch', feature: 'patch.copy', run: () => formatPatch([row]) },
    canFormatPatch([row]) && { label: 'Save as patch…', feature: 'patch.save', run: () => formatPatch([row], true) },
    ...(row.stash ? [] : explainEntries({ commits: [hash] })),
    !row.stash && { label: 'Save as archive…', feature: 'archive.save', run: () => act({ kind: 'saveArchive', at: hash }) },
  ];
}

/** Whether a commit has a note, in the reference of notes git uses (protocol 1.11, `note.read`). */
export const hasNote = (hash: string, state: Pick<RepoState, 'notes'>) => state.notes?.commits.includes(hash) ?? false;

/** **Add note…**, or **Edit note…** and **Remove note** for a commit with a note (`note.edit`, `note.remove`). */
function noteEntries(hash: string, state: RepoState): MenuEntry[] {
  const noted = hasNote(hash, state);
  return [
    { label: noted ? 'Edit note…' : 'Add note…', feature: 'note.edit', run: () => act({ kind: 'editNote', hash }) },
    noted && { label: 'Remove note', feature: 'note.remove', run: () => act({ kind: 'removeNote', hash }) },
  ];
}

/**
 * **Fetch notes from `<remote>`** for each remote, and **Push notes to `<remote>`** while the repository has notes
 * (`note.fetch`, `note.push`): the references list the remote branches under one title, without a row for each remote.
 */
export function remoteNotesEntries(state: Pick<RepoState, 'remotes' | 'notes'>): MenuEntry[] {
  const pushes = !!state.notes?.tip;
  return state.remotes.flatMap((remote): MenuEntry[] => [
    { label: `Fetch notes from ${remote}`, feature: 'note.fetch', run: () => act({ kind: 'fetchNotes', remote }) },
    pushes && { label: `Push notes to ${remote}`, feature: 'note.push', run: () => act({ kind: 'pushNotes', remote }) },
  ]);
}

/** Whether these commits can be made into a patch: git makes none of a merge commit. */
export const canFormatPatch = (rows: Row[]) => rows.length > 0 && rows.every((row) => row.hash !== WORKTREE && !row.stash && row.parents.length < 2);

/**
 * Copies these commits as one patch, oldest first, as `git format-patch` makes it, or with `save` saves it to a file.
 * `rows` are in the order of the graph, newest first.
 */
export const formatPatch = (rows: Row[], save = false) => post({ type: 'formatPatch', hashes: rows.map((row) => row.hash).reverse(), save });

/** What can be done with a commit of what is checked out, where they are listed apart from the graph. */
export function logMenu(commit: Commit, state: RepoState): MenuEntry[] {
  const { hash } = commit;
  const isHead = hash === state.head.commit;
  return [
    { label: 'Open in an editor tab', icon: 'OPEN_AS_PAGE', run: () => post({ type: 'openCommit', hash }) },
    { label: 'Show in the graph', icon: 'TIMELINE', run: () => post({ type: 'reveal', hash }) },
    'separator',
    !isHead && { label: 'Check out commit (detached)', feature: 'branch.checkout-detached', run: () => act({ kind: 'checkout', target: 'detached', ref: hash }) },
    { label: 'Create branch here…', feature: 'branch.create', run: () => act({ kind: 'createBranch', at: hash }) },
    { label: 'Create tag here…', feature: 'tag.create', run: () => act({ kind: 'createTag', at: hash }) },
    'separator',
    { label: `Revert ${shortHash(hash)}`, feature: 'revert.commit', run: () => act({ kind: 'revert', hash, isMerge: commit.parents.length > 1 }) },
    !isHead && { label: `Reset ${checkedOutBranch(state) ?? 'HEAD'} to here…`, feature: 'reset.to-commit', run: () => act({ kind: 'reset', hash }) },
    'separator',
    { label: 'Copy hash', feature: 'commits.copy-hash', run: () => copy(hash) },
    { label: 'Copy message', feature: 'commits.copy-message', run: () => act({ kind: 'copyMessage', hash }) },
  ];
}

/** Whether these commits can be cherry-picked in one go: git picks a merge only when told which parent to follow. */
export const canCherryPick = (rows: Row[], state: RepoState) =>
  rows.length > 1 && !state.operation && !state.bisect && rows.every((row) => row.parents.length < 2);

export const cherryPickMany = (rows: Row[]) => act({ kind: 'cherryPickMany', hashes: rows.map((row) => row.hash) });

/** What can be done with several selected commits. `rows` are in the order of the graph, newest first. */
export function selectionMenu(rows: Row[], state: RepoState, onCompare: (comparing: Comparing) => void): MenuEntry[] {
  const newest = rows[0];
  const oldest = rows[rows.length - 1];
  return [
    canSquash(rows, state) && { label: `Squash ${rows.length} commits into one…`, feature: 'squash.commits', run: () => squash(rows) },
    canCherryPick(rows, state) && {
      label: `Cherry-pick ${rows.length} commits onto ${checkedOutBranch(state) ?? 'HEAD'}`,
      feature: 'selection.cherry-pick',
      run: () => cherryPickMany(rows),
    },
    rows.length === 2 && {
      label: 'Compare these two commits',
      feature: 'compare.selected-before',
      run: () => onCompare({ from: oldest.hash, to: newest.hash, fromName: shortHash(oldest.hash), toName: shortHash(newest.hash) }),
    },
    'separator',
    { label: 'Copy hashes', feature: 'commits.copy-hash', run: () => copy(rows.map((row) => row.hash).join('\n')) },
    canFormatPatch(rows) && { label: 'Copy as patch', feature: 'patch.copy', run: () => formatPatch(rows) },
    canFormatPatch(rows) && { label: 'Save as patch…', feature: 'patch.save', run: () => formatPatch(rows, true) },
    ...explainEntries({ commits: rows.map((row) => row.hash) }),
  ];
}

/**
 * **Explain with AI** (`explain.changes`) on a commit; with **Draft release notes with AI** (`explain.release-notes`)
 * on several commits, and on a branch or a remote branch, whose entries end with `…` since they ask where it started.
 */
export function explainEntries(on: { commits: string[] } | { branch: string } | { remoteBranch: string }): MenuEntry[] {
  const asks = 'commits' in on ? '' : '…';
  const one = 'commits' in on && on.commits.length === 1;
  return [
    { label: `Explain with AI${asks}`, feature: 'explain.changes', run: () => act({ kind: 'explain', on }) },
    !one && { label: `Draft release notes with AI${asks}`, feature: 'explain.release-notes', run: () => act({ kind: 'explain', on, notes: true }) },
  ];
}

/**
 * What a rewrite of a branch changed, commit by commit (`range-diff.compare`): its last rewrite, and the branch against
 * its upstream when each has commits the other has not.
 */
export function rewriteEntries(branch: Branch): MenuEntry[] {
  const { name } = branch;
  const upstream = upstreamOf(branch);
  return [
    { label: 'What its last rewrite changed', feature: 'range-diff.compare', run: () => act({ kind: 'rangeDiff', target: 'branch', name }) },
    hasDiverged(branch) && {
      label: `Compare with ${upstream} commit by commit`,
      feature: 'range-diff.compare',
      run: () => act({ kind: 'rangeDiff', target: 'branch', name, withUpstream: true }),
    },
  ];
}

/**
 * **Open pull request #12**, **Open merge request !12** on GitLab, or **Create pull request…** for a branch with none
 * known (`github.open-pull-request`, `hosting.open-pull-request`).
 */
function pullEntry(name: string | null, state: RepoState, offerNew: boolean): MenuEntry {
  const pull = pullOf(name, state);
  if (name === null || !state.hosting || (!pull && !offerNew)) return null;
  const service = state.hosting.service;
  return {
    label: pull ? `Open ${pullWords(service)} ${pullNumber(pull.number, service)}` : `Create ${pullWords(service)}…`,
    feature: 'github.open-pull-request',
    run: () => post({ type: 'pullRequest', branch: name }),
  };
}

/** **Check out pull request #12** on a remote branch whose label shows one (`hosting.checkout-pull-request`). */
function checkOutPullEntry(remoteBranch: string, state: RepoState): MenuEntry {
  const service = state.hosting?.service;
  const pull = state.hosting?.canCheckOut ? pullOf(nameOnRemote(remoteBranch, state), state) : undefined;
  if (!pull) return null;
  return {
    label: `Check out ${pullWords(service)} ${pullNumber(pull.number, service)}`,
    feature: 'hosting.checkout-pull-request',
    run: () => post({ type: 'checkOutPullRequest', number: pull.number, remoteBranch }),
  };
}

/**
 * A branch that another worktree has checked out is worked on there: its menu opens that worktree first, and git
 * neither checks it out here nor deletes it while the worktree has it.
 */
export function branchMenu(branch: Branch, state: RepoState, onCompare: (comparing: Comparing) => void, onReveal?: (hash: string) => void): MenuEntry[] {
  const { name } = branch;
  const checkedOut = state.worktrees.some((worktree) => worktree.branch === `refs/heads/${name}`);
  const worktree = worktreeOf(name, state);
  const removable = worktree && !worktree.isMain && !isHome(worktree.folder, state);
  // What a double click does comes first.
  const here: MenuEntry[] =
    branch.isCheckedOut || worktree
      ? []
      : [
          { label: `Check out ${name}`, feature: 'branch.checkout', run: () => act({ kind: 'checkout', target: 'branch', ref: name }) },
          { label: 'Open in worktree', feature: 'worktree.open-in-worktree', run: () => act({ kind: 'openInWorktree', name }) },
        ];
  if (state.openBranches === 'worktree') here.reverse();
  return [
    ...(worktree ? worktreeOpenEntries(worktree, state, true) : []),
    'separator',
    ...here,
    canFastForward(branch, state) && {
      label: `Fast-forward to ${branch.upstream && upstreamName(branch.upstream)}`,
      feature: 'branch.fast-forward',
      run: () => act({ kind: 'fastForward', name }),
    },
    ...(branch.isCheckedOut ? [] : integrate(refArg('branch', name, state), branch.commit, state)),
    'separator',
    compareWithHead(name, branch.commit, state, onCompare),
    compareWith(name, branch.commit),
    ...rewriteEntries(branch),
    ...explainEntries({ branch: branch.name }),
    revealEntry(branch.commit, onReveal),
    ...scopeEntries(`refs/heads/${name}`, state),
    pullEntry(pushedName(branch, state), state, true),
    favoriteEntry(`refs/heads/${name}`, state),
    'separator',
    ...trackingEntries(branch, state),
    'separator',
    { label: 'Create branch here…', feature: 'branch.create', run: () => act({ kind: 'createBranch', at: refArg('branch', name, state) }) },
    !checkedOut && { label: 'Create worktree…', feature: 'worktree.create-from-branch', run: () => act({ kind: 'worktreeAdd', ref: name, isBranch: true }) },
    { label: worktree ? 'Rename branch…' : 'Rename…', feature: 'branch.rename', run: () => act({ kind: 'renameBranch', name }) },
    removable && !worktree.isMissing && { label: 'Rename worktree…', feature: 'worktree.rename', run: () => act({ kind: 'worktreeRename', path: worktree.folder }) },
    !branch.isCheckedOut && !worktree && { label: 'Delete', danger: true, feature: 'branch.delete', run: () => act({ kind: 'deleteBranch', name }) },
    removable && { label: 'Remove worktree…', danger: true, feature: 'worktree.remove', run: () => act({ kind: 'worktreeRemove', path: worktree.folder, deleteBranch: false }) },
    removable && {
      label: 'Remove worktree and delete branch…',
      danger: true,
      feature: 'worktree.remove',
      run: () => act({ kind: 'worktreeRemove', path: worktree.folder, deleteBranch: true }),
    },
    { label: 'Save as archive…', feature: 'archive.save', run: () => act({ kind: 'saveArchive', at: `refs/heads/${name}` }) },
    'separator',
    { label: 'Copy name', icon: 'COPY', run: () => copy(name) },
  ];
}

/**
 * What only the upstream of a branch has in its menu, under the menu of the branch, where one label of the graph stands
 * for both: the rest would do what the entries of the branch do, at the same commit.
 */
export function upstreamEntries(upstream: Upstream, state: RepoState): MenuEntry[] {
  const name = upstreamName(upstream);
  return [
    'separator',
    favoriteEntry(`refs/remotes/${name}`, state, name),
    { label: `Copy ${name}`, icon: 'COPY', run: () => copy(name) },
    { label: `Delete ${upstreamBranch(upstream)} from ${upstream.remote}`, danger: true, feature: 'remote.delete-branch', run: () => act({ kind: 'deleteRemoteBranch', name }) },
  ];
}

/**
 * What a double click on a branch does, where it is listed and where it labels its commit. Git checks it out nowhere
 * but in its worktree, which opens instead; working only in worktrees, one is made for it. Undefined when it is
 * checked out here already.
 */
export function openBranch(branch: Branch, state: RepoState): (() => void) | undefined {
  if (branch.isCheckedOut) return undefined;
  const worktree = worktreeOf(branch.name, state);
  if (worktree) return worktree.isMissing ? undefined : () => act({ kind: 'worktreeOpen', path: worktree.folder });
  if (state.openBranches === 'worktree') return () => act({ kind: 'openInWorktree', name: branch.name });
  return () => act({ kind: 'checkout', target: 'branch', ref: branch.name });
}

/**
 * What a double click on a remote branch does: it is checked out, or opened in a worktree, in the local branch of its
 * name. When another worktree has that branch, it is worked on there, and that worktree opens, as a double click on
 * the branch itself does.
 */
export function openRemoteBranch(ref: RemoteBranch, state: RepoState): (() => void) | undefined {
  const worktree = worktreeOf(nameOnRemote(ref.name, state) ?? ref.name, state);
  if (worktree) return worktree.isMissing ? undefined : () => act({ kind: 'worktreeOpen', path: worktree.folder });
  if (state.openBranches === 'worktree') return () => act({ kind: 'openInWorktree', name: ref.name, remote: true });
  return () => act({ kind: 'checkout', target: 'remote', ref: refArg('remote', ref.name, state) });
}

export function remoteBranchMenu(ref: RemoteBranch, state: RepoState, onCompare: (comparing: Comparing) => void, onReveal?: (hash: string) => void): MenuEntry[] {
  const { name } = ref;
  const remoteRef = refArg('remote', name, state);
  // The local branch of its name, which a check out goes to when there is one.
  const ownName = nameOnRemote(name, state) ?? name;
  const local = state.branches.find((branch) => branch.name === ownName);
  const upstream = local?.upstream;
  // How far it is from this one is only known when it follows it.
  const diverged = !!upstream && upstreamName(upstream) === name && !upstream.isGone && upstream.ahead > 0 && upstream.behind > 0;
  // Another worktree has the local branch: that worktree opens, to work on it there, where it would be checked out.
  const worktree = worktreeOf(ownName, state);
  // What a double click does comes first.
  const here: MenuEntry[] = worktree
    ? worktreeOpenEntries(worktree, state, true)
    : [
        { label: local ? `Check out ${ownName}` : 'Check out as local branch', feature: 'branch.checkout-remote', run: () => act({ kind: 'checkout', target: 'remote', ref: remoteRef }) },
        { label: 'Open in worktree', feature: 'worktree.open-in-worktree', run: () => act({ kind: 'openInWorktree', name, remote: true }) },
      ];
  if (!worktree && state.openBranches === 'worktree') here.reverse();
  return [
    ...here,
    worktree && 'separator',
    // Checked out already, it is rebased by the entry that rebases what is checked out.
    diverged && !local.isCheckedOut && !worktree && {
      label: `Check out ${ownName} and rebase it onto this`,
      feature: 'branch.checkout-remote-and-rebase',
      run: () => act({ kind: 'checkout', target: 'remote', ref: remoteRef, rebase: true }),
    },
    ...integrate(remoteRef, ref.commit, state),
    'separator',
    compareWithHead(name, ref.commit, state, onCompare),
    compareWith(name, ref.commit),
    { label: 'What the force push changed', feature: 'range-diff.compare', run: () => act({ kind: 'rangeDiff', target: 'remote', name }) },
    ...explainEntries({ remoteBranch: name }),
    revealEntry(ref.commit, onReveal),
    ...scopeEntries(`refs/remotes/${name}`, state),
    pullEntry(nameOnRemote(name, state), state, false),
    checkOutPullEntry(name, state),
    favoriteEntry(`refs/remotes/${name}`, state),
    'separator',
    { label: 'Save as archive…', feature: 'archive.save', run: () => act({ kind: 'saveArchive', at: `refs/remotes/${name}` }) },
    { label: 'Delete from remote', danger: true, feature: 'remote.delete-branch', run: () => act({ kind: 'deleteRemoteBranch', name }) },
    'separator',
    { label: 'Copy name', icon: 'COPY', run: () => copy(name) },
  ];
}

export function tagMenu(tag: Tag, state: RepoState, onCompare: (comparing: Comparing) => void, onReveal?: (hash: string) => void): MenuEntry[] {
  const { name } = tag;
  return [
    tag.commit !== state.head.commit && {
      label: 'Check out tag (detached)',
      feature: 'tag.checkout',
      run: () => act({ kind: 'checkout', target: 'detached', ref: refArg('tag', name, state) }),
    },
    { label: 'Create branch here…', feature: 'branch.create', run: () => act({ kind: 'createBranch', at: refArg('tag', name, state) }) },
    'separator',
    compareWithHead(name, tag.commit, state, onCompare),
    compareWith(name, tag.commit),
    revealEntry(tag.commit, onReveal),
    ...scopeEntries(`refs/tags/${name}`, state),
    'separator',
    state.remotes.length > 0 && { label: 'Push tag', feature: 'tag.push', run: () => act({ kind: 'pushTag', name }) },
    { label: 'Save as archive…', feature: 'archive.save', run: () => act({ kind: 'saveArchive', at: `refs/tags/${name}` }) },
    { label: 'Delete', danger: true, feature: 'tag.delete', run: () => act({ kind: 'deleteTag', name }) },
    ...deleteOnRemoteEntries(name, state),
    'separator',
    { label: 'Copy name', icon: 'COPY', run: () => copy(name) },
  ];
}

/**
 * **Check tags on `<remote>`**, for the remote of `remote.default`, and **Push tags…**, before any check or while the
 * remote checked lacks a tag, in the **…** of the Tags list; none without a remote (`tag.remote-marks`, `tag.push-all`).
 */
export function remoteTagsEntries(state: Pick<RepoState, 'remotes' | 'tags' | 'tagMarks'>): MenuEntry[] {
  const remote = state.remotes.includes('origin') ? 'origin' : state.remotes[0];
  if (!remote) return [];
  const lacksOne = !state.tagMarks || notPushedCount(state.tagMarks, state.tags) > 0;
  return [
    'separator',
    { label: `Check tags on ${remote}`, feature: 'tag.remote-marks', icon: 'READ_AGAIN', run: () => act({ kind: 'checkTags' }) },
    state.tags.length > 0 && lacksOne && { label: 'Push tags…', feature: 'tag.push-all', run: () => act({ kind: 'pushTags' }) },
  ];
}

/**
 * **Delete from origin** and **Delete here and from origin** with one remote, or **Delete from a remote…** and **Delete
 * here and from a remote…** with several, which the engine asks which; none without a remote (`tag.delete-remote`).
 */
export function deleteOnRemoteEntries(name: string, state: Pick<RepoState, 'remotes'>): MenuEntry[] {
  if (state.remotes.length === 0) return [];
  const remote = state.remotes.length === 1 ? state.remotes[0] : null;
  return [
    { label: remote ? `Delete from ${remote}` : 'Delete from a remote…', danger: true, feature: 'tag.delete-remote', run: () => act({ kind: 'deleteTagOnRemote', name, here: false }) },
    {
      label: remote ? `Delete here and from ${remote}` : 'Delete here and from a remote…',
      danger: true,
      feature: 'tag.delete-remote',
      run: () => act({ kind: 'deleteTagOnRemote', name, here: true }),
    },
  ];
}

/**
 * **Set upstream…** on a local branch that follows nothing, or **Change upstream…** and **Stop tracking `<upstream>`**
 * on one that follows a remote branch, gone or not, when the repository has a remote (`branch.set-upstream`,
 * `branch.unset-upstream`).
 */
export function trackingEntries(branch: Branch, state: Pick<RepoState, 'remotes'>): MenuEntry[] {
  const { name, upstream } = branch;
  if (!upstream) return state.remotes.length > 0 ? [{ label: 'Set upstream…', feature: 'branch.set-upstream', run: () => act({ kind: 'setUpstream', name }) }] : [];
  return [
    { label: 'Change upstream…', feature: 'branch.set-upstream', run: () => act({ kind: 'setUpstream', name }) },
    { label: `Stop tracking ${upstreamName(upstream)}`, feature: 'branch.unset-upstream', run: () => act({ kind: 'unsetUpstream', name }) },
  ];
}

export function stashMenu(stash: Stash): MenuEntry[] {
  const ref = stashName(stash);
  return [
    { label: 'Apply', feature: 'stash.apply', run: () => act({ kind: 'stashApply', ref }) },
    { label: 'Pop', feature: 'stash.pop', run: () => act({ kind: 'stashPop', ref }) },
    { label: 'Create branch from stash…', feature: 'stash.branch', run: () => act({ kind: 'stashBranch', ref }) },
    'separator',
    { label: 'Drop', danger: true, feature: 'stash.drop', run: () => act({ kind: 'stashDrop', ref }) },
  ];
}

/**
 * What can be done with a file listed in a commit, in a comparison or in the changes not committed, besides the buttons
 * of its row. `names` are what the two commits of the source are called, when not by their short hashes.
 */
export function fileMenu(file: FileChange, source: DiffSource, names?: { hash?: string; parent?: string }): MenuEntry[] {
  return [{ label: 'Compare with…', feature: 'details.compare-file-with', run: () => post({ type: 'compareFile', source, file, names }) }];
}

/** What VS Code calls showing a file in the file manager of the system. */
const REVEAL = /Windows/.test(navigator.userAgent)
  ? 'Reveal in File Explorer'
  : /Mac/.test(navigator.userAgent)
    ? 'Reveal in Finder'
    : 'Open containing folder';

/** What opens a worktree. In the menu of its branch they say that they are about the worktree. */
function worktreeOpenEntries(worktree: Worktree, state: Pick<RepoState, 'agentsWindow'>, ofBranch = false): MenuEntry[] {
  const { folder: path } = worktree;
  if (worktree.isMissing) return [];
  const it = ofBranch ? ' worktree' : '';
  return [
    state.agentsWindow && { label: `Open${it} in Agents Window`, icon: 'NEW_WINDOW', run: () => act({ kind: 'worktreeOpen', path, where: 'agents' }) },
    !worktree.isCurrent && { label: `Open${it} in new window`, feature: 'worktree.open-in-new-window', run: () => act({ kind: 'worktreeOpen', path, where: 'window' }) },
    { label: ofBranch ? 'Open terminal in worktree' : 'Open in terminal', feature: 'worktree.open-in-terminal', run: () => act({ kind: 'worktreeTerminal', path }) },
    {
      label: !ofBranch ? REVEAL : REVEAL.startsWith('Reveal') ? REVEAL.replace('Reveal', 'Reveal worktree') : 'Open folder of worktree',
      feature: 'worktree.reveal',
      run: () => act({ kind: 'worktreeReveal', path }),
    },
    // The views of this window go to it, for its changes, commits and branches.
    !worktree.isCurrent && { label: ofBranch ? 'Show worktree in Gitardo' : 'Show in Gitardo', feature: 'worktree.show-in-gitardo', run: () => post({ type: 'selectRepo', root: path }) },
  ];
}

export function worktreeMenu(worktree: Worktree, state: Pick<RepoState, 'agentsWindow' | 'home' | 'worktrees'>, onReveal?: (hash: string) => void): MenuEntry[] {
  const { folder: path } = worktree;
  // The folder of this window, while the views show another worktree.
  const home = isHome(path, state);
  return [
    ...worktreeOpenEntries(worktree, state),
    // What it has checked out. A missing worktree may have had a commit that is no longer there.
    !worktree.isMissing && worktree.commit !== null && revealEntry(worktree.commit, onReveal),
    'separator',
    !worktree.isMissing && !worktree.isMain && !worktree.isCurrent && !home && { label: 'Rename…', feature: 'worktree.rename', run: () => act({ kind: 'worktreeRename', path }) },
    { label: 'Copy path', feature: 'worktree.copy-path', run: () => copy(path) },
    // Git keeps a locked worktree whatever happens to its folder; the main worktree cannot be locked.
    isLocked(worktree) && { label: 'Unlock', feature: 'worktree.unlock', run: () => act({ kind: 'worktreeUnlock', path }) },
    !isLocked(worktree) && !worktree.isMain && { label: 'Lock…', feature: 'worktree.lock', run: () => act({ kind: 'worktreeLock', path }) },
    // From the checkout of the views, into another: what new worktrees get of what git ignores, as they are now.
    !worktree.isMissing && !worktree.isCurrent && !home && { label: 'Bring ignored files…', feature: 'worktree-setup.bring-into-worktree', icon: 'WORKTREE', run: () => act({ kind: 'worktreeSetUp', path }) },
    'separator',
    !worktree.isCurrent && !worktree.isMain && !home && { label: 'Remove…', danger: true, feature: 'worktree.remove', run: () => act({ kind: 'worktreeRemove', path }) },
    hasPrunable(state.worktrees) && {
      label: 'Prune missing worktrees',
      feature: 'worktree.prune',
      run: () => act({ kind: 'worktreePrune' }),
    },
  ];
}

/** Whether a worktree is locked, with a reason or none (protocol 1.11). */
export function isLocked(worktree: Worktree): boolean {
  return worktree.locked !== undefined && worktree.locked !== null;
}

/** Whether **Prune missing worktrees** has something to forget: git never prunes a locked worktree. */
function hasPrunable(worktrees: readonly Worktree[]): boolean {
  return worktrees.some((candidate) => candidate.isMissing && !isLocked(candidate));
}

/** What the row of a worktree says of its lock: **Locked: `<reason>`**, or **Locked**; undefined when it is not locked. */
export function lockTitle(worktree: Worktree): string | undefined {
  if (!isLocked(worktree)) return undefined;
  const reason = (worktree.locked ?? '').trim();
  return reason ? `Locked: ${reason}` : 'Locked';
}

/** What the "…" beside the title of the Worktrees section offers, and a right click on that title. */
export function worktreesMenu(state: RepoState): MenuEntry[] {
  return [
    { label: 'Create worktree…', feature: 'worktree.create', run: () => act({ kind: 'worktreeAdd' }) },
    { label: 'Switch worktree…', feature: 'worktree.switch', run: () => post({ type: 'command', command: 'switchWorktree' }) },
    'separator',
    { label: 'Choose what new worktrees get…', feature: 'worktree-setup.page', run: () => post({ type: 'command', command: 'worktreeSetup' }) },
    state.worktrees.some((worktree) => !worktree.isMissing && !worktree.isCurrent) && {
      label: 'Bring ignored files into the other worktrees…',
      feature: 'worktree-setup.bring-into-other-worktrees',
      icon: 'WORKTREE',
      run: () => act({ kind: 'worktreeSetUp' }),
    },
    'separator',
    hasPrunable(state.worktrees) && { label: 'Prune missing worktrees', feature: 'worktree.prune', run: () => act({ kind: 'worktreePrune' }) },
  ];
}

/**
 * What can be done with a submodule. One that is not initialized can only be cloned; the others open like a worktree,
 * and the commit they have checked out can be recorded when it is not the one recorded.
 */
export function submoduleMenu(submodule: Submodule, state: Pick<RepoState, 'root'>): MenuEntry[] {
  const { folder: path, recorded } = submodule;
  const head = submodule.checkout?.commit ?? null;
  const folder = submoduleFolder(submodule, state);
  const initialized = head !== null;
  const status = submoduleStatus(submodule);
  const moved = status === 'ahead' || status === 'behind' || status === 'diverged' || status === 'unknown';
  return [
    initialized && { label: 'Open in new window', feature: 'submodule.open-in-new-window', run: () => act({ kind: 'submoduleOpen', path }) },
    initialized && { label: 'Open in terminal', feature: 'submodule.open-in-terminal', run: () => act({ kind: 'worktreeTerminal', path: folder }) },
    initialized && { label: REVEAL, feature: 'submodule.reveal', run: () => act({ kind: 'worktreeReveal', path: folder }) },
    initialized && { label: 'Show in Gitardo', feature: 'submodule.show-in-gitardo', run: () => post({ type: 'selectRepo', root: folder }) },
    'separator',
    !initialized && { label: 'Initialize', feature: 'submodule.initialize', run: () => act({ kind: 'submoduleUpdate', path }) },
    moved && recorded !== null && {
      label: `Update to the recorded commit ${shortHash(recorded)}`,
      feature: 'submodule.update-to-recorded',
      run: () => act({ kind: 'submoduleUpdate', path }),
    },
    moved && head !== null && {
      label: `Stage ${shortHash(head)} as the recorded commit`,
      feature: 'submodule.stage-recorded',
      run: () => act({ kind: 'submoduleRecord', path }),
    },
    initialized && {
      label: submodule.branch ? `Update to the latest of ${submodule.branch}` : 'Update to the latest of its remote',
      feature: 'submodule.update-to-latest',
      run: () => act({ kind: 'submoduleUpdate', path, remote: true }),
    },
    { label: 'Synchronize URLs from .gitmodules', feature: 'submodule.sync-urls', run: () => act({ kind: 'submoduleSync' }) },
    'separator',
    { label: 'Copy path', feature: 'submodule.copy-path', run: () => copy(path) },
    !!submodule.url && { label: 'Copy URL', feature: 'submodule.copy-url', run: () => copy(submodule.url ?? '') },
    'separator',
    initialized && { label: 'Deinitialize…', danger: true, feature: 'submodule.deinitialize', run: () => act({ kind: 'submoduleDeinit', path }) },
    { label: 'Remove…', danger: true, feature: 'submodule.remove', run: () => act({ kind: 'submoduleRemove', path }) },
  ];
}

/**
 * What can be done with a row of the Repositories view (`repo.tabs`). A worktree and a submodule of the repository
 * Gitardo shows have what their menus have in the Branches view, which is made of its state; the other rows have what
 * asks only for their folder.
 */
export function repositoryRowMenu(row: Pick<RepositoryRow, 'folder' | 'isShown' | 'kind'>, shown: ShownParts | null | undefined): MenuEntry[] {
  // The upkeep runs on the repository Gitardo shows, and so is offered on its row alone (`upkeep.clean-up`).
  const upkeep: MenuEntry[] =
    shown && row.isShown && row.kind === 'repository'
      ? [
          'separator',
          { label: 'Clean up…', feature: 'upkeep.clean-up', run: () => act({ kind: 'cleanUp' }) },
          // While git keeps no commit-graph file of it and would read one (`upkeep.write-commit-graph`).
          !!shown.commitGraph && !shown.commitGraph.hasFile && !shown.commitGraph.isIgnored && {
            label: 'Speed up reading the history',
            feature: 'upkeep.write-commit-graph',
            run: () => act({ kind: 'writeCommitGraph' }),
          },
          {
            label: 'Look after it in the background…',
            checked: !!shown.isLookedAfter,
            run: () => act({ kind: 'lookAfter', start: !shown.isLookedAfter }),
          },
          // Ticked while git remembers how conflicts are resolved; unticked it asks how (`rerere.turn-on`, `rerere.turn-off`).
          {
            label: shown.rerere?.isOn ? 'Remember how conflicts are resolved' : 'Remember how conflicts are resolved…',
            checked: !!shown.rerere?.isOn,
            run: () => act({ kind: 'rememberResolutions', start: !shown.rerere?.isOn }),
          },
        ]
      : [];
  // Any row, in a tab of the graph of its own that keeps it whatever the other views show (`repo.tab-repository`).
  const tab: MenuEntry[] = [{ label: 'Open in a new tab', icon: 'ADD', run: () => post({ type: 'openInTab', root: row.folder }) }, 'separator'];
  // What a repository stores with Git LFS, in a tab of its own, the row shown first (`lfs.page`).
  const largeFiles: MenuEntry[] =
    row.kind === 'repository'
      ? [
          'separator',
          { label: 'Large files…', feature: 'lfs.page', run: () => post({ type: 'openLargeFiles', root: row.folder }) },
          // The numbers of its history, in a tab of its own (`insights.page`).
          { label: 'Insights…', feature: 'insights.page', run: () => post({ type: 'openInsights', root: row.folder }) },
        ]
      : [];
  return [...tab, ...rowEntries(row, shown), ...largeFiles, ...upkeep];
}

/** What a row has before the upkeep: the menu of a worktree or a submodule of the repository shown, or what asks for a folder. */
function rowEntries(row: Pick<RepositoryRow, 'folder' | 'isShown'>, shown: ShownParts | null | undefined): MenuEntry[] {
  const { folder: path } = row;
  const worktree = shown?.worktrees.find((each) => samePath(each.folder, path));
  if (shown && worktree) return worktreeMenu(worktree, shown);
  const submodule = shown?.submodules.find((each) => samePath(submoduleFolder(each, shown), path));
  if (shown && submodule) return submoduleMenu(submodule, shown);
  return [
    { label: 'Open in terminal', feature: 'worktree.open-in-terminal', run: () => act({ kind: 'worktreeTerminal', path }) },
    { label: REVEAL, feature: 'worktree.reveal', run: () => act({ kind: 'worktreeReveal', path }) },
    !row.isShown && { label: 'Show in Gitardo', feature: 'worktree.show-in-gitardo', run: () => post({ type: 'selectRepo', root: path }) },
    'separator',
    { label: 'Copy path', feature: 'worktree.copy-path', run: () => copy(path) },
  ];
}

/** What dropping `source` on the row `target` offers. An empty menu means the row is not a drop target. */
export function dropMenu(source: DragSource, target: Row, state: RepoState): MenuEntry[] {
  const head = state.head.commit;
  if (!head || state.operation) return [];
  const current = checkedOutBranch(state) ?? 'HEAD';
  const onHead = target.hash === head || target.hash === WORKTREE;

  if (source.kind === 'commit') {
    // A cherry-pick always lands on what is checked out, so that is the only place a commit can be dropped.
    if (!onHead || source.hash === head) return [];
    const { hash, isMerge } = source;
    return [{ label: `Cherry-pick ${shortHash(hash)} onto ${current}`, feature: 'cherry-pick.commit', run: () => act({ kind: 'cherryPick', hash, isMerge }) }];
  }

  const { name } = source;
  if (onHead) {
    if (source.current || source.hash === head) return [];
    const ref = refArg(source.local ? 'branch' : 'remote', name, state);
    return [...mergeEntries(`Merge ${name} into ${current}`, ref), { label: `Rebase ${current} onto ${name}`, feature: 'rebase.onto', run: () => act({ kind: 'rebase', onto: ref }) }];
  }

  // A branch another worktree has checked out is rebased there, not from here.
  if (!source.local || source.hash === target.hash || (!source.current && worktreeOf(name, state))) return [];
  const onto = target.hash;
  const short = shortHash(onto);
  if (!source.current) return [{ label: `Rebase ${name} onto ${short}`, feature: 'rebase.branch-onto', run: () => act({ kind: 'rebase', onto, branch: name }) }];
  return [
    { label: `Rebase ${name} onto ${short}`, feature: 'rebase.onto', run: () => act({ kind: 'rebase', onto }) },
    { label: `Reset ${name} to ${short}…`, feature: 'reset.to-commit', run: () => act({ kind: 'reset', hash: onto }) },
  ];
}
