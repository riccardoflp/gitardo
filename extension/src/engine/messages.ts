/**
 * The messages of the protocol with `gitardo-engine` that stages 1 to 5 and 7 built, as the crate `protocol` writes them
 * (`rust/crates/protocol/src/messages.rs`, `state.rs`, `feature/`, `journal.rs` and `reads/`,
 * `docs/transition/02-protocol.md`). The state of a repository and the details of a commit are in `src/shared/state.ts`,
 * which the views take as they are (stage 6).
 */

import type { HostingService } from '../shared/hosting';
import type { ExplainTarget } from '../shared/explain';
import type { RangeDiffTarget } from '../shared/rangeDiff';
import type { LfsLock } from '../shared/lfs';
import type { FolderSummary } from '../shared/summaries';
import type { ChangeKind, FileChange, Operation, RepositoryState } from '../shared/state';

import type { ChecksOfCommit } from '../shared/checks';
import type { ReviewComments } from '../shared/reviewComments';
export type { CommitDetail, Signature, Submodule } from '../shared/state';

/**
 * The version of the protocol the extension speaks: 1.8 has the pages of the commits sent as they are read, `refresh` in
 * `read/repo.read-state` and `read/repo.watch-changes` (milestone M15); 1.9 has `read/file-view.mermaid`, a diagram of
 * Mermaid as an SVG for VS Code's preview of Markdown (milestone M17); 1.10 has `read/repo.worktree-summary`, what the
 * folders of the rows of the Repositories view are on, with `repository/summaries` and `repository/folderChanged`
 * (milestone M22); 1.11 has `read/help.ask`, a question of VS Code's Chat to Ask Gitardo, and `features` in
 * `host/languageModel`, the titles of the features its answer may name (milestone M31), the question of a folder, the
 * validations of a clone and where a shallow clone ends (milestone M32), how git signs commits in the state,
 * `read/details.read-signature` and `read/commit.read-authors` (milestone M34), `read/tag.read-remote-tags` with the
 * follow-up `tagsOnRemote` (milestone M35), `read/range-diff.read-pairs`, the follow-up `openRangeDiff` that opens the
 * tab of what a rewrite changed, and `offerBeforeRun`, an operation offered in the warning of a plan in its place
 * (milestone M36), the validation of the number of a pull request and the host question of the token of a GitLab
 * (milestone M37), the files hidden from git and the locks of worktrees (milestone M38), whether git's maintenance
 * looks after the repository and the notes of commits (milestone M40); 1.12 has `commitGraph` in the state, whether
 * git keeps its commit-graph file of the repository (milestone M44); 1.13 has `rerere` and `resolvedAsBefore` in the
 * state, whether git remembers how conflicts are resolved and the files it resolved as before, and the version `marked`
 * of a side of `read/diff.read-sides`, a file in conflict as git marked it (milestone M46), and `lfs` in the state, the
 * reads of Git LFS (`read/lfs.read-status`, `read/lfs.read-files`, `read/lfs.read-locks`, `read/lfs.read-content`),
 * the targets `lfsFiles` and `lfsLock` and the answer `names` (milestone M47), and `target` in the follow-up
 * `writeSetting`, the target `setupSettings` and `setup` in `feature/run`, for the settings of new worktrees saved by
 * the engine's plans, and the kinds `input` and `output` of a line of the log, what a step was given on its standard
 * input and what git printed under a step that succeeded (milestone M48); 1.14 has the state of a repository in two
 * steps: `first` in `repository/open`, `read/repo.read-first`, and the reason `rest` of `repository/state`, the whole
 * state read behind the first step answered (milestone M50); 1.15 has `repository/gitFolderChanged`, what the engine
 * itself sees change in the git folder of a repository opened, and `repository/shown`, the repositories a view shows,
 * which it looks at again every two seconds (milestone M52); 1.16 has the read `read/review.line-blame`, the lines of
 * one version of a conflict with who last changed each (milestone M53); 1.17 has the read `read/merge-view.line-blame`,
 * the lines of a version of a file in conflict around a line with who last changed each (milestone M54); 1.21 has
 * `read/github.read-commit-checks`, how the checks of some commits went on GitHub, and
 * `read/github.read-review-comments`, the review comments of a pull request (milestone M58); 1.23 has the feature
 * `bisect.run`, the lines of whose step come in `log/line` as they are written and whose step `$/cancel` ends
 * (milestone M60); 1.24 has `read/insights.read-numbers`, the numbers of a history over a span, and
 * `read/insights.numbers`, those so far while git prints (milestone M61, `insights.ts`).
 */
export const PROTOCOL = '1.24';

/** The names of the methods. */
export const Method = {
  initialize: 'initialize',
  shutdown: 'shutdown',
  exit: 'exit',
  open: 'repository/open',
  close: 'repository/close',
  changed: 'repository/changed',
  state: 'repository/state',
  readState: 'read/repo.read-state',
  logLine: 'log/line',
  activity: 'activity/changed',
  featureRun: 'feature/run',
  featureAsk: 'feature/ask',
  featureConfirm: 'feature/confirm',
  followUps: 'feature/followUps',
  validate: 'question/validate',
  settingsChanged: 'settings/changed',
  journalLast: 'journal/last',
  discover: 'repository/discover',
} as const;

/** What the extension says of itself in `initialize`. */
export interface InitializeParams {
  protocol: string;
  client: { name: string; version: string };
  settings: Settings;
  /** The host questions the extension answers; in stage 1 it answers none. */
  host: Partial<Record<'clipboard' | 'githubToken' | 'languageModel' | 'dialogs' | 'secrets' | 'terminal', boolean>>;
  logLevel: 'info' | 'debug';
}

/** What the engine answers to `initialize`, and the data of the error of a major version that differs. */
export interface InitializeResult {
  protocol: string;
  engine: { version: string; git: string | null };
}

/** The settings, by the desktop's names: the extension's without `gitardo.`. */
export type Settings = Record<string, unknown>;

/**
 * The notification of a state read again after files changed, or after a plan ran; with the reason `rest` (1.14), of the
 * whole state read behind a first step answered (`repo.read-first`).
 */
export interface StateParams {
  repository: string;
  state: RepositoryState;
  reason: StateReason;
}

/** Why the engine sends a state. */
export type StateReason = 'changed' | 'ran' | 'opened' | 'rest';

/** The parameters of `repository/open`; with `first` (1.14) the answer is the first step of the state, and the rest follows. */
export interface OpenParams {
  repository: string;
  first?: boolean;
}

/** The answer of `repository/open`; `first` says the state is its first step only (1.14), and is left out of a whole one. */
export interface OpenResult {
  state: RepositoryState;
  first?: true;
}

/** The parameters of `read/repo.read-first` (1.14); `refresh` counts every other worktree again in the rest. */
export interface ReadFirstParams {
  repository: string;
  refresh?: boolean;
}

/** A line of the engine's log. */
export interface LogLineParams {
  repository: string | null;
  entry: {
    time: number;
    kind: 'step' | 'failure' | 'warning' | 'input' | 'output' | { kind: 'read'; milliseconds: number };
    line: string;
  };
}

/** What a feature is run on (`Target` of `model`): the kinds stage 2 built. */
export type Target =
  | { kind: 'head' }
  | { kind: 'commit'; commit: string }
  | { kind: 'branch'; name: string }
  | { kind: 'remoteBranch'; name: string }
  | { kind: 'tag'; name: string }
  | { kind: 'stash'; index: number }
  | { kind: 'remote'; name: string }
  | { kind: 'files'; paths: string[] }
  | { kind: 'file'; path: string }
  | { kind: 'changes' }
  | { kind: 'commits'; commits: string[] }
  | { kind: 'submodule'; path: string }
  | { kind: 'worktree'; folder: string }
  | { kind: 'path'; path: string }
  // The targets of the conflicts, from 1.3.
  | { kind: 'resolutions'; files: FileResolutions[] }
  | { kind: 'mergeResult'; path: string; unsaved: string | null; marked: number }
  // Area 6 of stage 4, from 1.6: a comparison page as a whole, or one of its files from 1.7.
  | ComparisonTarget
  // From 1.7: a change of a diff, which the Flow Diff stages or unstages.
  | DiffChangeTarget
  // From 1.13: files stored with Git LFS to download, of the commit checked out (null) or of another, and a lock of one.
  | { kind: 'lfsFiles'; paths: { path: string; isFolder: boolean }[]; commit: string | null }
  | ({ kind: 'lfsLock' } & LfsLock)
  // From 1.13: what the tab of what new worktrees get saves, and where (`worktree-setup.save`, `worktree-setup.remove-from`).
  | SetupSettingsTarget;

/** What the tab of what new worktrees get saves: the repository's place, its workspace folder, or the user's (1.13). */
export interface SetupSettingsTarget {
  kind: 'setupSettings';
  place: 'repository' | 'user';
  link: string[];
  copy: string[];
  commands: string[];
  alsoVsCode: boolean;
}

/** Where a list of what new worktrees get is set in VS Code (1.13). */
export type SetupFrom = 'workspace' | 'user' | 'vscode' | 'none';

/**
 * What new worktrees get in the folder of a repository, as VS Code resolves its settings there, given to the features
 * that save it (`setup` of `feature/run`, 1.13).
 */
export interface SetupGiven {
  linkFolders: { values: string[]; from: SetupFrom };
  copyFiles: { values: string[]; from: SetupFrom };
  setupCommands: { values: string[]; from: SetupFrom };
  /** Whether the repository is in a folder of the workspace; else what is set nowhere goes in the user's settings. */
  inWorkspaceFolder: boolean;
}

/** The resolutions accepted in a file of the review, and the text they were made from (`FileResolutions` of `model`). */
export interface FileResolutions {
  path: string;
  text: string;
  conflicts: number;
  accepted: AcceptedProposal[];
}

/** A proposal accepted: the lines `from` to `to` of the file, from 0 and `to` left out, with `text` in their place. */
export interface AcceptedProposal {
  source:
    | { kind: 'rules'; case: 'spacesOrLineEndings' | 'sameChange' | 'oneSide' | 'nextToEachOther' }
    | { kind: 'ai'; model: string; reason: string; confidence: 'high' | 'medium' | 'low' }
    | { kind: 'choice'; choice: 'currentOnly' | 'incomingOnly' | 'bothCurrentFirst' | 'bothIncomingFirst' | 'written' };
  from: number;
  to: number;
  text: string;
  newLines: number;
}

/** What a person answers to a question. */
export type Answer =
  | { kind: 'text'; text: string }
  | { kind: 'choice'; identifier: string }
  | { kind: 'choices'; identifiers: string[] }
  | { kind: 'confirmed' }
  | { kind: 'path'; path: string }
  /** Only in the answers of an operation offered (`offerRun`), sent back as they came. */
  | { kind: 'flag'; value: boolean }
  /** Names read before an operation was offered (1.13): the files **Store them with Git LFS in the next commit** stores. */
  | { kind: 'names'; names: string[] };

/** What typed text must be; sent back as it came in `question/validate`. */
export type Validation = { kind: string } & Record<string, unknown>;

/** One choice of a pick. */
export interface Choice {
  identifier: string;
  label: string;
  description: string | null;
}

/** A file or folder to choose. */
export interface FileQuestion {
  folder: string | null;
  fileName: string | null;
  filters: Array<{ name: string; extensions: string[] }>;
}

/** How a question is answered. */
export type QuestionKind =
  | { kind: 'text'; placeholder: string | null; validation: Validation }
  | { kind: 'secret' }
  | { kind: 'pick'; choices: Choice[] }
  | { kind: 'search'; choices: Choice[] }
  | { kind: 'pickMany'; choices: Choice[] }
  | { kind: 'confirm'; accept: string }
  | ({ kind: 'openFile' } & FileQuestion)
  | ({ kind: 'saveFile' } & FileQuestion);

/** A question of a feature. */
export interface Question {
  key: string;
  kind: QuestionKind;
  title: string;
  detail: string | null;
  default: Answer | null;
}

/** One thing a plan does; the extension shows its `line`. */
export type Step = { kind: string; line: string } & Record<string, unknown>;

/** What a feature is about to do. */
export interface Plan {
  title: string;
  steps: Step[];
  danger: { kind: 'none' } | { kind: 'confirm'; reason: string } | { kind: 'destructive'; reason: string };
  undo: { kind: string } & Record<string, unknown>;
  after: FollowUp[];
}

/** What the host does once a plan ran. */
export type FollowUp =
  | { kind: 'say'; text: string }
  | { kind: 'selectHead' }
  | { kind: 'selectCommit'; commit: string }
  | { kind: 'selectBeforeHead'; count: number }
  | { kind: 'rememberInputs'; values: Record<string, string> }
  /** An operation offered with a button, run on its own target with the answers given (1.3). */
  | { kind: 'offerRun'; label: string; feature: string; target: Target; answers: Record<string, Answer> }
  /** The tab of what a rewrite changed opens (1.11, `range-diff.page`). */
  | ({ kind: 'openRangeDiff' } & RangeDiffTarget)
  /** The tab of an explanation opens on these commits, and asks `read/explain.ask` (1.20, `explain.page`). */
  | { kind: 'explain'; target: ExplainTarget }
  /** An operation offered in the warning of the plan, in its place: **Compare First** before a force push (1.11). */
  | { kind: 'offerBeforeRun'; label: string; feature: string; target: Target; answers: Record<string, Answer> }
  | ({ kind: string } & Record<string, unknown>);

/** An operation a plan offers with a button. */
export type OfferedRun = Extract<FollowUp, { kind: 'offerRun' }>;

/** An operation the warning of a plan offers in its place (1.11). */
export type OfferedBeforeRun = Extract<FollowUp, { kind: 'offerBeforeRun' }>;

/** How a feature ended: the answer of `feature/run`. */
export type Finished =
  | { kind: 'ran'; plan: Plan; steps: string[]; wentOnAfter: Array<{ failed: string; said: string }>; waiting: Step[] }
  | { kind: 'refused'; message: string; offer: { feature: string; label: string } | null }
  | { kind: 'backedOut' }
  | { kind: 'notConfirmed'; plan: Plan };

/** The request to run a feature. */
export interface FeatureRunParams {
  repository: string;
  feature: string;
  target: Target;
  answers: Record<string, Answer>;
  journal: boolean;
  inputs: Record<string, string>;
  /** What new worktrees get in the repository's folder, for the features that save it (1.13). */
  setup?: SetupGiven;
}

/** The engine's question of a run. */
export interface AskParams {
  run: number;
  question: Question;
}

/** The engine's plan of a run to confirm. */
export interface ConfirmParams {
  run: number;
  plan: Plan;
}

/** The follow-ups of a run that ran, sent right before its answer. */
export interface FollowUpsParams {
  run: number;
  followUps: FollowUp[];
}

// The reads of version 1.4, from stage 5 (`rust/crates/protocol/src/reads/`): every read but the graph's.

/** The names of the reads of version 1.4, each `read/<card>`. */
export const ReadMethod = {
  searchRevision: 'read/search.read-revision',
  details: 'read/details.read-commit',
  commitPatch: 'read/commit-page.read-patch',
  workingTree: 'read/changes.read-working-tree',
  ignored: 'read/changes.read-ignored',
  diffSides: 'read/diff.read-sides',
  fileRevision: 'read/file-view.read-revision',
  mergeSides: 'read/merge-view.read-sides',
  conflictFiles: 'read/conflicts.read-files',
  sideNames: 'read/conflicts.side-names',
  conflictRules: 'read/conflicts.resolve-by-rules',
  compareSides: 'read/compare.read-sides',
  compareFiles: 'read/compare.read-files',
  comparePatch: 'read/compare.read-patch',
  compareRevision: 'read/compare.resolve-revision',
  blameLine: 'read/blame.read-line',
  blameFile: 'read/blame.read-file',
  reviewLineBlame: 'read/review.line-blame',
  mergeLineBlame: 'read/merge-view.line-blame',
  fileNames: 'read/file-history.read-names',
  committedLines: 'read/file-history.read-committed-lines',
  reflog: 'read/reflog.read',
  remotes: 'read/remote.read-remotes',
  identity: 'read/identity.read',
  submodules: 'read/submodule.read-list',
  folderLinks: 'read/worktree.read-folder-links',
  setupIgnored: 'read/worktree-setup.read-ignored',
  setupTakes: 'read/worktree-setup.read-what-patterns-take',
  setupCommands: 'read/worktree-setup.propose-commands',
  pathStatuses: 'read/worktree-setup.explain-change',
  pullRequests: 'read/github.read-pull-requests',
  hosting: 'read/hosting.detect-remote',
  webLink: 'read/hosting.web-link',
  branchLog: 'read/branch.read-log',
  commonFolder: 'read/repo.common-folder',
  preparedMessage: 'read/commit.prepared-message',
  graphCommits: 'read/graph.read-commits',
  graphPosition: 'read/graph.read-position',
  searchMatches: 'read/search.read-matches',
  // Version 1.8, milestone M15.
  watchChanges: 'read/repo.watch-changes',
  // Version 1.11, milestone M34.
  signature: 'read/details.read-signature',
  authors: 'read/commit.read-authors',
  remoteTags: 'read/tag.read-remote-tags',
  // Version 1.13, milestone M47.
  lfsStatus: 'read/lfs.read-status',
  lfsFiles: 'read/lfs.read-files',
  lfsLocks: 'read/lfs.read-locks',
  lfsContent: 'read/lfs.read-content',
  // Version 1.14, milestone M50.
  readFirst: 'read/repo.read-first',
  // Version 1.21, milestone M58.
  commitChecks: 'read/github.read-commit-checks',
  reviewComments: 'read/github.read-review-comments',
} as const;

/**
 * A file of a commit or of the index as `read/lfs.read-content` gives it (1.13): the content in place of its pointer
 * when the store of the repository has it, the pointer otherwise, with its size and its id.
 */
export interface LfsContent {
  /** The bytes; null when the commit or the index has no such file. */
  bytes: Bytes | null;
  /** The commit the revision named, by its full id; null for the index. */
  commit: string | null;
  /** The pointer the file is, at a path the repository stores with Git LFS; null for any other file. */
  stored: StoredPointer | null;
}

/** A version of a file that is a pointer of Git LFS. */
export interface StoredPointer {
  /** The size of its content, in bytes. */
  size: number;
  /** The id of its content, 64 hexadecimal digits. */
  oid: string;
  /** Whether its content is in the store of the repository. */
  isDownloaded: boolean;
}

/** The notification of a page of `read/graph.read-commits` asked with `stream`, as it is read (1.8). */
export const GRAPH_ROWS = 'read/graph.rows';

/** A page of a read of the commits sent as it is read: the id of the request, and its rows after those before. */
export interface GraphRowsParams {
  read: number;
  rows: EngineRow[];
}

/** The host question that `read/github.read-pull-requests` asks. */
export const HostMethod = { githubToken: 'host/githubToken' } as const;

/** Bytes, as they travel: base64, padded with `=`. */
export interface Bytes {
  base64: string;
}

/** Which commit `read/details.read-commit` is asked for: one by its full id, a stash by its place, or the changes. */
export type CommitAsked = { commit: string } | { stash: number } | { uncommitted: true };

/** A line of a hunk, numbered on each side it is on. */
export interface DiffLine {
  kind: 'context' | 'added' | 'removed' | 'noNewline';
  text: string;
  before: number | null;
  after: number | null;
}

/** The lines a file changed. */
export interface FilePatch {
  path: string;
  originalPath: string | null;
  kind: ChangeKind;
  hunks: Array<{ header: string; lines: DiffLine[] }>;
  added: number;
  removed: number;
  isBinary: boolean;
  isPastLimit: boolean;
}

/** The lines that changed, as lines of each file, as text, or not matched to the files asked. */
export type Patch = { kind: 'files'; files: FilePatch[] } | { kind: 'unmatched' } | { kind: 'text'; text: Bytes };

/** A side of a comparison. */
export type ComparisonSide = { kind: 'commit'; commit: string } | { kind: 'workingTree' };

/** What `read/compare.read-sides` and `read/compare.read-patch` compare. */
export interface CompareRequest {
  first: ComparisonSide;
  second: ComparisonSide;
  mode: 'sinceDiverged' | 'everything';
  path: string | null;
}

/** A commit of one side of a comparison. */
export interface ComparedCommit {
  side: 'first' | 'second';
  id: string;
  authorName: string;
  authorDate: number;
  subject: string;
  isAlsoInOtherSide: boolean;
}

/** What two sides of a comparison have that the other has not (`CompareView`). */
export interface CompareView {
  mergeBase: string | null;
  onlyInFirst: number;
  onlyInSecond: number;
  files: FileChange[];
  commits: ComparedCommit[];
  merge: { kind: 'notAsked' } | { kind: 'clean' } | { kind: 'conflicts'; files: string[] } | { kind: 'unknown' };
}

/** A version of a file, for a side of a Diff page; `marked`, a file in conflict as git marked it (1.13, `rerere.read-marked`). */
export interface Version {
  version:
    | { kind: 'absent' }
    | { kind: 'index' }
    | { kind: 'commit'; commit: string }
    | { kind: 'base' }
    | { kind: 'workingTree'; unsaved: Bytes | null }
    | { kind: 'marked' };
  path: string;
}

/** Who last changed a line; `notCommitted` for a line not committed yet. */
export type BlameLine =
  | { kind: 'notCommitted' }
  | { kind: 'committed'; commit: string; author: string; authorTime: number; summary: string; previous: { commit: string; path: string } | null };

/**
 * The lines of a conflict in one version of its file, each with the commit that last changed it, null when the version
 * is in no commit or the commit has the line otherwise; `above` is how many of them are before the first line between
 * the markers (`read/review.line-blame`, 1.16).
 */
export interface ReviewLineBlame {
  above: number;
  lines: { text: string; blame: { commit: string; author: string; authorTime: number; summary: string } | null }[];
}

/**
 * The lines of the run of 200 a line of a version of a file in conflict is in, from line `first`, each with the commit
 * that last changed it, null when the version is in no commit or the commit has the line with another text
 * (`read/merge-view.line-blame`, 1.17).
 */
export interface MergeLineBlame {
  first: number;
  lines: ReviewLineBlame['lines'];
}

/** Lines of a file, from 1, the end in. */
export interface LineRange {
  start: number;
  end: number;
}

/** Where some lines of a file are in the commit checked out. */
export type CommittedLines = { kind: 'inNoCommit' } | { kind: 'committed'; commit: string; path: string; lines: LineRange | null };

/** The versions of a file in conflict, each empty when its stage has none, and the file as it is now. */
export interface MergeSides {
  base: Bytes;
  current: Bytes;
  incoming: Bytes;
  result: Bytes;
  operation: Operation | null;
  hasBothSides: boolean;
}

/** A version the index keeps of a file in conflict. */
export interface StageEntry {
  mode: string;
  object: string;
}

/** A file in conflict, with the stages the index has of it. */
export interface ConflictFile {
  path: string;
  base: StageEntry | null;
  current: StageEntry | null;
  incoming: StageEntry | null;
}

/** What a side of a conflict is. */
export interface Side {
  role:
    | 'branchCheckedOut'
    | 'branchBeingMerged'
    | 'rebasedOnto'
    | 'commitBeingReplayed'
    | 'commitBeingPicked'
    | 'stateBeforeReverted'
    | 'patchBeingApplied'
    | 'yourFiles'
    | 'changesBeingApplied';
  name: string | null;
  subject: string | null;
}

/** Lines of a file, from 0, the end left out. */
export interface Span {
  start: number;
  end: number;
}

/** What a rule proposes for a conflict: lines in place of some lines of the file. */
export interface Proposal {
  case: 'spacesOrLineEndings' | 'sameChange' | 'oneSide' | 'nextToEachOther';
  replaced: Span;
  lines: Array<{ text: string; ending: string }>;
}

/** What the rules make of the conflicts of one file. */
export interface ConflictProposals {
  path: string;
  leftAlone: 'tooLarge' | 'noMarkers' | 'binary' | 'notUtf8' | 'tooManyLines' | 'markersDoNotPair' | 'tooComplex' | null;
  conflicts: Array<{ line: number; span: Span; proposal: Proposal | null }>;
}

/** A place a reference was at. */
export interface ReflogPosition {
  commit: string;
  subject: string;
  selector: string;
  time: number;
}

/** Something git ignores in a checkout, with its size on disk. */
export interface IgnoredEntry {
  path: string;
  kind: { kind: 'file'; bytes: number } | { kind: 'folder'; files: number; bytes: number; hasMore: boolean } | { kind: 'link' };
}

/** What link and copy patterns are asked of a checkout. */
export interface TakeRequest {
  folder: string;
  link: string[];
  copy: string[];
  commit: string | null;
}

/** How many paths a pattern takes, with the first of them. */
export interface PatternTake {
  pattern: string;
  count: number;
  paths: string[];
}

/** What the link and copy patterns take from a checkout. */
export interface SetupPreview {
  linked: string[];
  copied: string[];
  linkPatterns: PatternTake[];
  copyPatterns: PatternTake[];
  already: string[];
}

/** What a path is for git, and whether it is a folder on disk. */
export interface PathStatus {
  isFolder: boolean;
  tracked: 'nothing' | 'it' | 'filesIn';
  ignored: 'whole' | 'part' | 'nothing';
}

/** An open pull request. */
export interface PullRequest {
  number: number;
  title: string;
  url: string;
  isDraft: boolean;
  branch: string;
  checks: 'passed' | 'failed' | 'running' | null;
}

/** The hosting service and the project of the main remote (`read/hosting.detect-remote`, 1.11). */
export type HostingFound =
  | { kind: 'none' }
  | {
      kind: 'found';
      service: HostingService;
      web: string;
      host: string;
      path: string;
      remote: string;
      defaultBranch: string | null;
      canCheckOut: boolean;
      comparesSinceDiverged: boolean;
    };

/** A page of the project of the main remote whose address `read/hosting.web-link` gives (1.11). */
export type HostingPage = { kind: 'create'; branch: string } | { kind: 'pullRequest'; number: number };

/** The open pull requests by the name of their branch, or why they were not read. */
export type PullRequests =
  | { kind: 'read'; byBranch: Record<string, PullRequest> }
  | { kind: 'notOnGitHub' }
  | { kind: 'noToken' }
  | { kind: 'failed'; message: string; isUnauthorized: boolean };

/** Why GitHub was not read: the main remote is elsewhere, VS Code has no session, or the request failed. */
type NotRead = { kind: 'notOnGitHub' } | { kind: 'noToken' } | { kind: 'failed'; message: string; isUnauthorized: boolean };

/** How the checks of some commits went on GitHub, by the full id of each, or why they were not read (1.21). */
export type CommitChecks = { kind: 'read'; byCommit: Record<string, ChecksOfCommit> } | NotRead;

/** The review comments of a pull request, in threads, with its commits, or why they were not read (1.21). */
export type ReviewCommentsRead = ({ kind: 'read' } & ReviewComments) | NotRead;

/** A commit as the log of what is checked out lists it. */
export interface EngineCommit {
  id: string;
  parents: string[];
  authorName: string;
  authorEmail: string;
  authorDate: number;
  subject: string;
}

/** The commits of what is checked out, whether there are more, and which are not pushed against which upstream. */
export interface BranchLog {
  commits: EngineCommit[];
  hasMore: boolean;
  unpushed: string[] | null;
  upstream: string | null;
}

// The reads of the graph, from stage 7 (version 1.5): `read/graph.read-commits`, `read/graph.read-position` and
// `read/search.read-matches`, each asked with the timeline the graph shows.

/** The branches the graph shows; null in a timeline is every branch. */
export type BranchesShown =
  | { kind: 'current' }
  | { kind: 'upstream' }
  | { kind: 'kinds'; local: boolean; remote: boolean; tags: boolean }
  | { kind: 'references'; names: string[] };

/** How a search of the whole history looks at the commits. */
export type SearchMode = 'message' | 'author' | 'changes' | 'changesPattern';

/** What narrows the history the graph lists: the history of a file, of some lines or of a folder, or a search shown as the list. */
export type Narrowing =
  | { kind: 'file'; path: string; earlier: string[] }
  | { kind: 'lines'; path: string; lines: LineRange; commit: string; inEditor: LineRange | null }
  | { kind: 'folder'; path: string }
  | { kind: 'search'; mode: SearchMode; text: string };

/** The timeline a read of the graph is about, and how much of it: `pages` of `pageSize` commits, after the `skip` the client has. */
export interface Timeline {
  shown: BranchesShown | null;
  parents: 'all' | 'first';
  alone: string | null;
  narrowing: Narrowing | null;
  pageSize: number;
  pages: number;
  skip: number;
  stashes: boolean;
}

/** A row of the graph as the engine reads it; it never lists the uncommitted changes itself. */
export type EngineRow =
  | { kind: 'commit'; commit: EngineCommit }
  | { kind: 'stash'; commit: EngineCommit; index: number }
  | { kind: 'uncommitted'; parent: string | null; files: number };

/** The rows of the pages asked, after those the client has, and whether the history has more. */
export interface CommitPage {
  rows: EngineRow[];
  hasMore: boolean;
}

/** The commits a search found, newest first, at most 5,000, and whether it found more. */
export interface Matches {
  commits: string[];
  hasMore: boolean;
}

// Area 6 of stage 4, AI and GitHub, from 1.6 (`rust/crates/protocol/src/ai.rs`): the questions to VS Code's language
// models, the two reads that ask them, the setting a feature leaves for the extension to write, and the comparison a
// feature is run on.

/** The names of the methods of area 6. */
export const AiMethod = {
  languageModel: 'host/languageModel',
  languageModels: 'host/languageModels',
  draftMessage: 'read/commit.draft-message',
  askConflict: 'read/ai.ask-conflict',
} as const;

/** A question of the engine to a language model of VS Code (`host/languageModel`). */
export interface LanguageModelRequest {
  /** What it is for, which says the justification VS Code shows. */
  purpose: 'commitMessage' | 'conflict' | 'help' | 'explain';
  /** The id of the model; null for the first VS Code has. */
  model: string | null;
  /** How much the model thinks, as `ai.effort` names it; null for as the model is set up. */
  effort: string | null;
  messages: Array<{ role: 'user' | 'assistant'; text: string }>;
  /** The id of the extension's read it is asked for, where the answer is shown as it comes; null when a feature asks. */
  read: number | string | null;
  /**
   * The features the answer may name as `[[` their identifier `]]`, with their titles, written in their place as it
   * comes; left out but for the answer of a `help` question (1.11).
   */
  features?: FeatureTitle[];
}

/** A feature an answer of Ask Gitardo may name, by the identifier of its card, with its title. */
export interface FeatureTitle {
  id: string;
  title: string;
}

/** The answer of `host/languageModel`: the whole text and the name of the model, or why it could not be asked. */
export type LanguageModelResult = { text: string; model: string } | { refused: string };

/** A language model of VS Code, as `host/languageModels` lists it. */
export interface LanguageModelInfo {
  id: string;
  name: string;
}

/** The answer of `read/commit.draft-message`. */
export type DraftResult = { kind: 'drafted'; message: string } | { kind: 'failed'; message: string };

/** A conflict of the review, as `read/ai.ask-conflict` takes it: its lines in the file from 0, `end` left out, and its sides. */
export interface AskedConflict {
  start: number;
  end: number;
  current: string[];
  incoming: string[];
  base: string[] | null;
}

/** The answer of `read/ai.ask-conflict`: the resolution read and trimmed, or why there is none. */
export type ConflictAnswerResult =
  | { kind: 'answered'; model: string; lines: string[]; reason: string; confidence: 'high' | 'medium' | 'low' }
  | { kind: 'failed'; message: string; stopsTheRest: boolean };

/** A side of a comparison page, as a target names it. */
export interface CompareSideTarget {
  name: string;
  side: { kind: 'commit'; commit: string } | { kind: 'workingTree' };
  isFollowed: boolean;
  isGone: boolean;
}

/** A comparison page as a whole (`compare.open-on-github`). */
export interface ComparisonTarget {
  kind: 'comparison';
  first: CompareSideTarget;
  second: CompareSideTarget;
  mode: 'sinceDiverged' | 'everything';
  path: string | null;
  mergeBase: string | null;
  /** The file of the comparison it was invoked on, from 1.7 (`compare.take-file`); the whole comparison without it. */
  file?: FileChange;
}

/** A side of a diff, as a change of it names it. */
export type DiffSideTarget = { kind: 'head' } | { kind: 'index' } | { kind: 'workingTree' } | { kind: 'commit'; commit: string } | { kind: 'empty' };

/** A change of a diff: the lines it replaces on the left, from 0 with the end out, and those it puts there from the right. */
export interface DiffChangeTarget {
  kind: 'diffChange';
  path: string;
  left: DiffSideTarget;
  right: DiffSideTarget;
  leftLines: { start: number; end: number };
  rightLines: { start: number; end: number };
  leftText: string[];
  rightText: string[];
}

/** A repository found in the folders of a workspace (`repository/discover`, from 1.7). */
export interface DiscoveredRepository {
  folder: string;
  /** The repository it is a submodule of, when it is one. */
  superproject: string | null;
  /** The git folder its worktrees share, where the references are; null when git could not say. */
  commonFolder: string | null;
}

/** Where VS Code writes a setting a feature leaves (1.13); the user's settings when an older engine says nothing. */
export type SettingTarget = 'workspaceFolder' | 'workspace' | 'user';

/**
 * A setting a feature leaves for the extension to write, by the desktop's name, VS Code's own with their `git.` prefix;
 * null removes it from that place.
 */
export interface WriteSettingFollowUp {
  kind: 'writeSetting';
  key: string;
  value: unknown;
  target?: SettingTarget;
}

// Milestone M17, from 1.9 (`rust/crates/protocol/src/mermaid.rs`): a diagram of Mermaid as an SVG, with no repository.

/** The name of the read of the diagrams of Mermaid. */
export const MermaidMethod = {
  draw: 'read/file-view.mermaid',
} as const;

// Milestone M22, from 1.10 (`rust/crates/protocol/src/summaries.rs`): what the folders of the rows of the Repositories
// view are on (`repo.worktree-summary`). The read is of many folders, so it names no repository and opens none.

/** The names of the messages of the summaries. */
export const SummariesMethod = {
  /** The folders to follow, in place of those before, answered with what each is on once each was read. */
  follow: 'read/repo.worktree-summary',
  /** The engine's notification: what some of the folders followed are on, read again. */
  summaries: 'repository/summaries',
  /** The extension's notification: its watchers saw files change in a folder followed. */
  folderChanged: 'repository/folderChanged',
} as const;

/** The answer of `read/repo.worktree-summary`, and the parameters of `repository/summaries`. */
export interface SummariesResult {
  summaries: FolderSummary[];
}

// Milestone M52, from 1.15 (`rust/crates/protocol/src/git_folders.rs`): the git folders the engine watches itself
// (`repo.watch-git`, D93).

/** The names of the messages of the git folders watched. */
export const GitFoldersMethod = {
  /** The engine's notification: something other than a plan of its own changed the git folder of a repository opened. */
  changed: 'repository/gitFolderChanged',
  /** The extension's request: the repositories a view shows now, which the engine looks at again every two seconds. */
  shown: 'repository/shown',
} as const;

/** The parameters of `repository/gitFolderChanged`. */
export interface GitFolderChangedParams {
  /** The repository, as `repository/open` named it. */
  repository: string;
  /** What changed, from the common git folder with `.git/` before it; `.git` alone when the files cannot be named. */
  paths: string[];
  /** Whether the engine found the change by looking again, its watcher having said nothing. */
  found: boolean;
}

/** The answer of `repository/shown`: the repositories newly shown whose git folder changed with nothing said of it. */
export interface ShownResult {
  changed: string[];
}

// Milestone M31, from 1.11 (`rust/crates/protocol/src/help.rs`): a question of VS Code's Chat to Ask Gitardo, answered
// with the guide of the extension. Nothing of a repository is read or sent, so it names none and opens none.

/** The name of the read of Ask Gitardo. */
export const HelpMethod = {
  ask: 'read/help.ask',
} as const;

/** A question asked earlier in the Chat, with its answer as the Chat wrote it. */
export interface HelpExchange {
  question: string;
  answer: string;
}

/** The parameters of `read/help.ask`: the question, the earlier ones of the Chat, oldest first, and the id of the model chosen in the Chat. */
export interface HelpAskParams {
  question: string;
  earlier: HelpExchange[];
  model: string | null;
}

/** The answer of `read/help.ask`: its Markdown, each feature named in bold by its title, and the features named; or why there is none. */
export type HelpAnswerResult = { kind: 'answered'; markdown: string; named: string[]; model: string } | { kind: 'failed'; message: string };

// Milestone M57, from 1.20 (`rust/crates/protocol/src/explain.rs`): what some commits do, asked of a language model.
export const ExplainMethod = {
  ask: 'read/explain.ask',
} as const;

// Milestone M36, from 1.11 (`rust/crates/protocol/src/range_diff.rs`): what a rewrite changed, commit by commit.
export const RangeDiffMethod = {
  pairs: 'read/range-diff.read-pairs',
} as const;
