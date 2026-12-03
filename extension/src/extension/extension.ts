import * as vscode from 'vscode';
import { FlowDiff } from '../flow/flowDiff';
import { reads } from '../engine/reads';
import { WindowEngine } from '../engine/vscode';
import { HeadsSeen } from '../shared/blameCache';
import { REVIEW_KEYS } from '../shared/reviewKeys';
import type { RepoState, SyncAction, ViewKind } from '../shared/protocol';
import { checkedOutBranch } from '../shared/state';
import { answerLanguageModel, languageModels } from './ai';
import { SHOW_ACTIVITY } from './activity';
import { BlameAnnotator, BlameSource } from './blame';
import { GitFileSystem, SCHEME } from './content';
import { Controller } from './controller';
import { GRAPH_TAB } from './repositoriesShown';
import { FileBlame } from './fileBlame';
import { hostingTokenKey, tokenOfHost } from './github';
import { registerAskGitardo } from './help';
import { mermaidPreview } from './mermaid';
import { SourceControlSelection } from './sourceControlSelection';
import { showSetupInMenus } from './worktreeSettings';

const GRAPH_VIEW = 'gitardo.graph';
const CHANGES_VIEW = 'gitardo.changes';
const COMMITS_VIEW = 'gitardo.commits';
const SIDE_GRAPH_VIEW = 'gitardo.sideGraph';
const BRANCHES_VIEW = 'gitardo.branches';
const STASHES_VIEW = 'gitardo.stashes';
const REPOSITORIES_VIEW = 'gitardo.repositories';

/** What the extension hands to whoever activates it: the end-to-end tests drive it through this. */
export interface GitardoApi {
  controller: Controller;
  log: vscode.LogOutputChannel;
  fileBlame: FileBlame;
  flowDiff: FlowDiff;
  /** The plugin VS Code's Markdown asks for, which draws the blocks of Mermaid of its preview (`file-view.mermaid`). */
  extendMarkdownIt: ReturnType<typeof mermaidPreview>;
}

export function activate(context: vscode.ExtensionContext): GitardoApi {
  const log = vscode.window.createOutputChannel('Gitardo', { log: true });
  // Gitardo's engine, started at once: it finds the repositories of the workspace, answers every read of the views and
  // runs every operation. Without it, the views and the commands say it is not available (D49). It asks VS Code's
  // sign-in to GitHub and its language models.
  const engine = new WindowEngine(context, log, { githubToken: tokenOfHost(context.secrets), languageModel: answerLanguageModel, languageModels });
  context.subscriptions.push(engine);
  reads.use(() => engine.running);
  const controller = new Controller(context.extensionUri, log, context.workspaceState);
  // A version stored with Git LFS and not downloaded offers **Download**, after which the tabs read it again.
  const fileSystem = new GitFileSystem((side) => controller.sayNotDownloaded(side));
  controller.readAgainAfterDownload = (root) => fileSystem.readAgain(root);
  controller.useEngine(engine);
  controller.useTokenForgetting((host) => Promise.resolve(context.secrets.delete(hostingTokenKey(host))));
  const blameSource = new BlameSource(log);
  const fileBlame = new FileBlame(blameSource, {
    open: (hash, repo) => controller.commitTabs.openCommit(hash, repo),
    reveal: (hash) => controller.history.reveal(hash),
  });
  const lineBlame = new BlameAnnotator(blameSource);
  const heads = new HeadsSeen();
  // What it stages and unstages runs as Gitardo's own operations, and what Gitardo reads again may have moved it.
  const flowDiff = new FlowDiff(context.extensionUri, (root, runs) => controller.runIn(root, runs));
  // The repository shown and the one selected in VS Code's Repositories view follow each other.
  const sourceControl = new SourceControlSelection((root) => controller.repositories.followSourceControl(root), log);
  void sourceControl.start();
  context.subscriptions.push(
    sourceControl,
    controller.onDidChooseRepo((root) => sourceControl.select(root)),
  );

  const graphProvider: vscode.WebviewViewProvider = {
    resolveWebviewView(view) {
      const attachment = controller.attach(view.webview, 'graph');
      view.onDidDispose(() => attachment.dispose());
    },
  };

  /**
   * One of the views in the Source Control side bar of VS Code. `describe` is what its header says after its name,
   * such as how many stashes there are. None of them counts the changes on the icon of the side bar: VS Code does.
   */
  const sideView = (kind: ViewKind, describe?: (state: RepoState) => string | undefined): vscode.WebviewViewProvider => ({
    resolveWebviewView(view) {
      const attachment = controller.attach(view.webview, kind);
      const show = (state: RepoState | null) => {
        view.description = state && describe ? describe(state) : undefined;
      };
      // A view opened once the repository was read says it at once, not only after the next read.
      show(controller.shownState);
      const described = controller.onDidChangeState(show);
      view.onDidDispose(() => vscode.Disposable.from(attachment, described).dispose());
    },
  });

  /**
   * The Repositories view, above Gitardo's other views in the Source Control side bar (`repo.tabs`). What the engine
   * follows for its rows is told of what changed only while the view is in sight.
   */
  const repositoriesProvider: vscode.WebviewViewProvider = {
    resolveWebviewView(view) {
      const attachment = controller.attach(view.webview, 'repositories');
      controller.repositoriesView.visible(view.webview, view.visible);
      const seen = view.onDidChangeVisibility(() => controller.repositoriesView.visible(view.webview, view.visible));
      view.onDidDispose(() => vscode.Disposable.from(attachment, seen).dispose());
    },
  };

  /** The tab of the graph in the editor that follows the repository chosen, opened or brought forward (`repo.tab-follows`). */
  const openInEditor = () => controller.repositories.openFollowing();

  /** Turns a setting that is on or off into the other, for the user wherever they work. */
  const toggleSetting = (name: string) => () => {
    const config = vscode.workspace.getConfiguration('gitardo');
    return config.update(name, !config.get<boolean>(name), vscode.ConfigurationTarget.Global);
  };

  // A way to the graph that is always in sight, as a tab of the editor: the one the panel opens from its own header.
  const status = vscode.window.createStatusBarItem('gitardo.graph', vscode.StatusBarAlignment.Left, 0);
  status.name = 'Gitardo Graph';
  status.text = '$(git-commit) Gitardo';
  status.tooltip = 'Open the Gitardo graph in an editor tab';
  status.command = 'gitardo.openInEditor';
  // Only where there is a repository to show, as the button of the editors that shows the blame of a file: looked
  // for now, since no view may be open to read one, and again when the folders of the workspace change. A repository
  // made later shows them as soon as a view reads it.
  const hasRepository = (has: boolean) => {
    if (has) status.show();
    else status.hide();
    void vscode.commands.executeCommand('setContext', 'gitardo.hasRepository', has);
  };
  // The context menu of the Explorer does not offer the history of the root folder of a repository, which is all of it.
  let rootsInMenus = '';
  const showRootsInMenus = (found: string[]) => {
    const named = Object.fromEntries(found.map((root) => [vscode.Uri.file(root).fsPath, true]));
    if (JSON.stringify(named) === rootsInMenus) return;
    rootsInMenus = JSON.stringify(named);
    void vscode.commands.executeCommand('setContext', 'gitardo.repositoryRoots', named);
  };
  // The context menu of the Explorer offers to stop giving new worktrees what a pattern of its own path gives them.
  let roots: string[] = [];
  const lookForRepos = async () => {
    const folders = (vscode.workspace.workspaceFolders ?? []).map((folder) => folder.uri.fsPath);
    // The engine finds them; without it there are none to show.
    roots = reads.available ? (await reads.discover(folders).catch(() => [])).map((found) => found.folder) : [];
    hasRepository(roots.length > 0);
    showSetupInMenus(roots);
    showRootsInMenus(roots);
  };
  void lookForRepos();
  // The repository is read now, for the views to open with its graph already there rather than wait for git. Until one
  // is open, what changes in it is not read again: the first to open reads it again while it shows what was read here.
  // A very large one can be left until then.
  if (vscode.workspace.getConfiguration('gitardo').get('readOnStartup') !== false) void controller.refresh();
  const setupSettings = ['gitardo.worktrees.linkFolders', 'gitardo.worktrees.copyFiles', 'git.worktreeSymlinkFolders', 'git.worktreeIncludeFiles'];
  const shown = vscode.Disposable.from(
    vscode.workspace.onDidChangeWorkspaceFolders(lookForRepos),
    vscode.workspace.onDidChangeConfiguration((event) => setupSettings.some((setting) => event.affectsConfiguration(setting)) && showSetupInMenus(roots)),
    // Each repository a view shows, the panel's or a tab's.
    controller.onDidReadRepository((state) => {
      hasRepository(true);
      showRootsInMenus([...new Set([...roots, ...state.repos.map((repo) => repo.root)])]);
      flowDiff.repositoryChanged(state.root);
      // A commit made since gives its name to the lines that had none, and a checkout or a reset gives others theirs: a read
      // that left HEAD where it was changes no blame, and a file changed on the disk is read again by the editor.
      if (heads.moved(state.root, state.head.commit)) {
        fileBlame.refresh(state.root);
        lineBlame.refresh();
      }
    }),
  );

  const command = (id: string, handler: (...args: unknown[]) => unknown) => vscode.commands.registerCommand(id, handler);
  /** The files of what VS Code hands to a command of its own list of changes: the files clicked, or the group they are in. */
  const scmFiles = (given: unknown[]): vscode.Uri[] =>
    given.flatMap((each) => {
      const item = each as { resourceUri?: unknown; resourceStates?: unknown } | undefined;
      if (item?.resourceUri instanceof vscode.Uri) return [item.resourceUri];
      return Array.isArray(item?.resourceStates) ? scmFiles(item.resourceStates) : [];
    });
  /** What the Explorer hands to a command of its context menu: the files and folders selected, or the one clicked. */
  const explorerUris = (clicked: unknown, selected: unknown): vscode.Uri[] => {
    const uris = Array.isArray(selected) ? selected.filter((each): each is vscode.Uri => each instanceof vscode.Uri) : [];
    return uris.length ? uris : clicked instanceof vscode.Uri ? [clicked] : [];
  };
  const syncActions: SyncAction[] = [
    'fetch',
    'pull',
    'pullRebase',
    'pullAutostash',
    'pullRebaseAutostash',
    'push',
    'pushForceWithLease',
    'pushForce',
    'sync',
  ];
  const webviewOptions = { webviewOptions: { retainContextWhenHidden: true } };

  // Ask Gitardo: the participant `@gitardo` of VS Code's Chat, and **Gitardo: Ask How To…**, which opens it (D76).
  context.subscriptions.push(...registerAskGitardo(context));

  context.subscriptions.push(
    log,
    controller,
    flowDiff,
    status,
    shown,
    lineBlame,
    fileBlame,
    command('gitardo.fileHistory', (uri) => controller.history.fileHistory(uri instanceof vscode.Uri ? uri : undefined)),
    command('gitardo.folderHistory', (uri) => controller.history.folderHistory(uri instanceof vscode.Uri ? uri : undefined)),
    command('gitardo.lineHistory', () => controller.history.lineHistory()),
    command('gitardo.revealCommit', (hash) => typeof hash === 'string' && controller.history.reveal(hash)),
    command('gitardo.reflog', () => controller.commands.command('reflog')),
    command('gitardo.cleanupBranches', () => controller.commands.command('cleanupBranches')),
    command('gitardo.signInGitHub', () => controller.commands.command('signInGitHub')),
    command('gitardo.signInGitLab', () => controller.commands.command('signInGitLab')),
    command('gitardo.checkOutPullRequest', () => controller.commands.command('checkOutPullRequest')),
    command('gitardo.toggleBlame', toggleSetting('blame.enabled')),
    // Each of the two has a command for the palette and two for the button of the editors, in its two states.
    ...['gitardo.toggleBlameWhitespace', 'gitardo.blameIgnoreWhitespace', 'gitardo.blameCountWhitespace'].map((id) =>
      command(id, toggleSetting('blame.ignoreWhitespaceAndMoves')),
    ),
    ...['gitardo.toggleBlameEveryFile', 'gitardo.blameEveryFile', 'gitardo.blameChosenFiles'].map((id) =>
      command(id, toggleSetting('fileBlame.everyFile')),
    ),
    command('gitardo.openLineCommit', () => fileBlame.openLine()),
    command('gitardo.revealLineCommit', () => fileBlame.revealLine()),
    command('gitardo.blamePrevious', (root, hash, file) => fileBlame.previous(root, hash, file)),
    // The button of an editor names its file, which is not the active one when the button is of another group.
    ...['gitardo.toggleFileBlame', 'gitardo.showFileBlame', 'gitardo.hideFileBlame'].map((id) =>
      command(id, (uri) => fileBlame.toggle(uri instanceof vscode.Uri ? uri : undefined)),
    ),
    command('gitardo.switchIdentity', () => controller.commands.command('switchIdentity')),
    command('gitardo.selectRepository', () => controller.commands.command('selectRepository')),
    command('gitardo.openRepositoryInTab', () => controller.repositories.pickTab()),
    command('gitardo.remotes', () => controller.commands.command('remotes')),
    command('gitardo.bisectReset', () => controller.action({ kind: 'bisectReset' })),
    command('gitardo.compare', () => controller.compareTabs.compare()),
    command('gitardo.compareWith', (uri) => controller.compareTabs.compareWith(uri instanceof vscode.Uri ? uri : undefined)),
    command('gitardo.goToCommit', () => controller.history.goToCommit()),
    command('gitardo.openCommit', (hash) => controller.commitTabs.openCommit(typeof hash === 'string' ? hash : undefined)),
    command('gitardo.resolveConflicts', () => controller.action({ kind: 'resolveConflicts' })),
    command('gitardo.reviewConflicts', () => controller.conflictReviews.reviewConflicts()),
    command('gitardo.resolveConflictsWithAI', () => controller.conflictReviews.reviewConflicts(undefined, true)),
    command('gitardo.chooseConflictModel', () => controller.commands.chooseConflictModel()),
    // The keys of the review, bound while its tab is the active one (`review.keyboard`).
    ...REVIEW_KEYS.map(({ key, command: id }) => command(id, () => controller.conflictReviews.key(key))),
    // The views that list commits put the cursor in their search box at Ctrl+F by themselves. While one of them has the
    // keyboard the key is bound to this, for VS Code to run something other than the search of the editor behind them.
    command('gitardo.find', () => {}),
    command('gitardo.createBranch', () => controller.action({ kind: 'createBranch', at: 'HEAD' })),
    command('gitardo.createBranchWithNoHistory', () => controller.action({ kind: 'createBranchWithNoHistory' })),
    command('gitardo.setUpstream', () => controller.action({ kind: 'setUpstream', name: '' })),
    command('gitardo.pushTags', () => controller.action({ kind: 'pushTags' })),
    command('gitardo.checkTags', () => controller.action({ kind: 'checkTags' })),
    command('gitardo.rememberResolutions', () => controller.action({ kind: 'rememberResolutions', start: true })),
    command('gitardo.stopRememberingResolutions', () => controller.action({ kind: 'rememberResolutions', start: false })),
    command('gitardo.loadMoreHistory', () => controller.action({ kind: 'deepen' })),
    command('gitardo.loadWholeHistory', () => controller.action({ kind: 'unshallow' })),
    command('gitardo.createWorktree', () => controller.action({ kind: 'worktreeAdd' })),
    command('gitardo.switchWorktree', () => controller.commands.command('switchWorktree')),
    command('gitardo.worktreeSetup', () => controller.commands.command('worktreeSetup')),
    command('gitardo.largeFiles', () => controller.commands.command('largeFiles')),
    command('gitardo.insights', (uri) => controller.messages.insights.open(uri instanceof vscode.Uri ? uri : undefined)),
    ...(
      [
        ['gitardo.linkIntoWorktrees', 'link'],
        ['gitardo.copyIntoWorktrees', 'copy'],
        ['gitardo.stopLinkingIntoWorktrees', 'stopLinking'],
        ['gitardo.stopCopyingIntoWorktrees', 'stopCopying'],
      ] as const
    ).map(([id, entry]) => command(id, (uri, uris) => controller.worktreeSetup.fromExplorer(entry, explorerUris(uri, uris)))),
    // What git leaves alone, on the file or the folder the Explorer's menu was opened on.
    ...(['ignore', 'stopTracking', 'hideFromGit', 'showToGit'] as const).map((kind) =>
      command(`gitardo.${kind}`, (uri) => controller.commands.leaveAloneFromExplorer(kind, uri instanceof vscode.Uri ? uri : undefined)),
    ),
    // Git LFS, on the file the Explorer's menu was opened on (`lfs.track`).
    command('gitardo.storeWithLfs', (uri) => controller.commands.storeWithLfsFromExplorer(uri instanceof vscode.Uri ? uri : undefined)),
    command('gitardo.addSubmodule', () => controller.action({ kind: 'submoduleAdd' })),
    command('gitardo.applyPatch', () => controller.action({ kind: 'applyPatch' })),
    vscode.workspace.registerFileSystemProvider(SCHEME, fileSystem, { isReadonly: true, isCaseSensitive: true }),
    vscode.window.registerWebviewViewProvider(GRAPH_VIEW, graphProvider, webviewOptions),
    // The tabs of the graph come back after a reload, on what their pages kept (`repo.keep-tabs`).
    vscode.window.registerWebviewPanelSerializer(GRAPH_TAB, {
      deserializeWebviewPanel: (panel, kept: unknown) => controller.repositories.restoreTab(panel, kept),
    }),
    vscode.window.registerWebviewViewProvider(REPOSITORIES_VIEW, repositoriesProvider, webviewOptions),
    // Hidden until it is asked for: VS Code has its own list of changes just above.
    vscode.window.registerWebviewViewProvider(CHANGES_VIEW, sideView('changes'), webviewOptions),
    vscode.window.registerWebviewViewProvider(
      COMMITS_VIEW,
      // What its commits are of: the branch, and the repository when there are several.
      sideView('commits', (state) => {
        const branch = checkedOutBranch(state) ?? (state.head.commit ? `detached at ${state.head.commit.slice(0, 7)}` : undefined);
        return state.repos.length > 1 ? [state.name, branch].filter(Boolean).join(' · ') : branch;
      }),
      webviewOptions,
    ),
    vscode.window.registerWebviewViewProvider(
      SIDE_GRAPH_VIEW,
      // There is no room there for the box that names the repository, which matters when there are several.
      sideView('sideGraph', (state) => (state.repos.length > 1 ? state.name : undefined)),
      webviewOptions,
    ),
    vscode.window.registerWebviewViewProvider(
      BRANCHES_VIEW,
      sideView('branches', (state) => checkedOutBranch(state) ?? (state.head.commit ? `detached at ${state.head.commit.slice(0, 7)}` : undefined)),
      webviewOptions,
    ),
    vscode.window.registerWebviewViewProvider(
      STASHES_VIEW,
      sideView('stashes', (state) => (state.stashes.length ? String(state.stashes.length) : undefined)),
      webviewOptions,
    ),
    command('gitardo.openGraph', () => vscode.commands.executeCommand(`${GRAPH_VIEW}.focus`)),
    command('gitardo.openChanges', () => vscode.commands.executeCommand(`${CHANGES_VIEW}.focus`)),
    command('gitardo.openRepositories', () => vscode.commands.executeCommand(`${REPOSITORIES_VIEW}.focus`)),
    command('gitardo.openCommits', () => vscode.commands.executeCommand(`${COMMITS_VIEW}.focus`)),
    command('gitardo.openSideGraph', () => vscode.commands.executeCommand(`${SIDE_GRAPH_VIEW}.focus`)),
    command('gitardo.openBranches', () => vscode.commands.executeCommand(`${BRANCHES_VIEW}.focus`)),
    command('gitardo.openStashes', () => vscode.commands.executeCommand(`${STASHES_VIEW}.focus`)),
    command('gitardo.openInEditor', openInEditor),
    command('gitardo.refresh', () => controller.refreshAll()),
    command(SHOW_ACTIVITY, () => controller.activity.show()),
    command('gitardo.showLog', () => log.show()),
    command('gitardo.stash', () => controller.action({ kind: 'stashPush' })),
    // The buttons Gitardo adds to the list of changes of VS Code, in the repository of what they are on.
    command('gitardo.scmStashFile', (...files) => controller.commands.stashFromScm(scmFiles(files), 'files')),
    command('gitardo.scmStashStaged', (...groups) => controller.commands.stashFromScm(scmFiles(groups), 'staged')),
    command('gitardo.scmStashAll', (...groups) => controller.commands.stashFromScm(scmFiles(groups), 'all')),
    command('gitardo.undo', () => controller.action({ kind: 'undo' })),
    command('gitardo.absorbStaged', () => controller.action({ kind: 'absorb' })),
    command('gitardo.squashFixups', () => controller.action({ kind: 'squashFixups' })),
    // Pull is the button, which pulls the way the settings choose: the pull with no option has a command of its own.
    ...syncActions.map((action) => command(`gitardo.${action}`, () => (action === 'pull' ? controller.commands.pull() : controller.commands.sync(action)))),
    command('gitardo.pullPlain', () => controller.commands.sync('pull')),
  );
  return { controller, log, fileBlame, flowDiff, extendMarkdownIt: mermaidPreview(context, log) };
}

export function deactivate(): void {}
