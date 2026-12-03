import * as fs from 'node:fs';
import * as http from 'node:http';
import * as path from 'node:path';
import { binaryName } from '../engine/binary';
import { EngineClient } from '../engine/client';
import { conflictPlans, deletedConflicts } from '../engine/conflictPlans';
import { graphState, historyOf, matchesOnEngine, positionOnEngine, readCommits } from '../engine/graph';
import { Reads, type Repository, repositoryName } from '../engine/reads';
import { engineSettings } from '../engine/settings';
import { samePath } from '../shared/paths';
import { repositoryRows } from '../shared/repositories';
import { groupRepositories } from '../shared/repositoryGroups';
import { pruneScope } from '../shared/scope';
import type { Conflict } from '../shared/conflicts';
import { CONFLICT_SIDES } from '../shared/conflicts';
import { fingerprint, reviewFiles, type Answer } from '../shared/review';
import { addressed, languageMap, readFileIconTheme } from '../extension/fileIconTheme';
import {
  GRAPH_COLUMNS,
  WORKTREE,
  type BranchSort,
  type CompareMode,
  type Filter,
  type HostMessage,
  type RepoState,
  type Scope,
  type ViewKind,
  type WebviewMessage,
} from '../shared/protocol';
import { sortRefs } from '../shared/refs';
import { ALL_PARTS, partsIn } from '../shared/stateParts';
import type { Asking, Choice } from '../shared/resolution';
import { conflictId, fingerprintOf, sameConflicts } from '../shared/sameConflicts';
import { cleanCommands, cleanPatterns, type SetupLayer, type SetupSource } from '../shared/worktreeSetup';

// Usage: node dist/dev-server.js [--port=5174] [--icon-theme=<file>] [--engine=<binary>] [--islands] [folder...]   (every repository found in the folders can be chosen in the page)
// Read-only: actions that would change the repository or open an editor are only logged. The repositories are read by
// Gitardo's engine: the binary of `--engine=`, else of GITARDO_ENGINE, else the debug build of rust/. `--islands` draws the
// graph as `gitardo.graph.islands` on does.

const PAGE_SIZE = 1000;
const options = process.argv.slice(2).filter((argument) => argument.startsWith('--'));
/** The graph as islands on a darker ground, as `gitardo.graph.islands` says in VS Code. */
const islands = options.includes('--islands');
const port = Number(options.find((option) => option.startsWith('--port='))?.slice(7) ?? process.env.PORT ?? 5174);
const assets = __dirname;
const engineBinary =
  options.find((option) => option.startsWith('--engine='))?.slice(9) ??
  process.env.GITARDO_ENGINE ??
  path.resolve(assets, '../../rust/target/debug', binaryName());

/** Where VS Code keeps its own extensions, in the places it is installed in: newer versions on Windows in a folder of their own. */
function builtInExtensions(): string | undefined {
  const windows = path.join(process.env.LOCALAPPDATA ?? '', 'Programs', 'Microsoft VS Code');
  const versions = fs.existsSync(windows) ? fs.readdirSync(windows).map((name) => path.join(windows, name)) : [];
  const apps = [windows, ...versions, '/usr/share/code'].map((folder) => path.join(folder, 'resources', 'app'));
  apps.push('/Applications/Visual Studio Code.app/Contents/Resources/app');
  return apps.map((app) => path.join(app, 'extensions')).find((folder) => fs.existsSync(path.join(folder, 'theme-seti')));
}

/**
 * The file icon theme of the preview: the one given with `--icon-theme=` (its JSON file, or `none`), else Seti, the
 * theme VS Code starts with, from where VS Code is installed. Its files are served from the folder of its extension.
 */
const extensions = builtInExtensions();
const iconThemeOption = options.find((option) => option.startsWith('--icon-theme='))?.slice(13);
const iconThemeFile =
  iconThemeOption === 'none'
    ? undefined
    : iconThemeOption
      ? path.resolve(iconThemeOption)
      : extensions && path.join(extensions, 'theme-seti', 'icons', 'vs-seti-icon-theme.json');
const iconThemeRoot = iconThemeFile && extensionFolder(iconThemeFile);

/** The folder of the extension a file is in: the nearest with a manifest, else the file's own. */
function extensionFolder(file: string): string {
  for (let folder = path.dirname(file); folder !== path.dirname(folder); folder = path.dirname(folder)) {
    if (fs.existsSync(path.join(folder, 'package.json'))) return folder;
  }
  return path.dirname(file);
}

/** The languages of the extensions of VS Code, for the icons a theme gives a language. */
const languages = languageMap(
  (extensions ? fs.readdirSync(extensions) : []).flatMap((name) => {
    try {
      return [JSON.parse(fs.readFileSync(path.join(extensions!, name, 'package.json'), 'utf8'))];
    } catch {
      return [];
    }
  }),
);

const THEMES = {
  dark: {
    foreground: '#cccccc',
    background: '#181818',
    description: '#9d9d9d',
    border: '#2b2b2b',
    hover: '#2a2d2e',
    selection: '#04395e',
    inactiveSelection: '#37373d',
    button: '#313131',
    buttonHover: '#3c3c3c',
    input: '#313131',
    badge: '#616161',
    menu: '#1f1f1f',
    link: '#4daafc',
  },
  light: {
    foreground: '#3b3b3b',
    background: '#f8f8f8',
    description: '#717171',
    border: '#e5e5e5',
    hover: '#f2f2f2',
    selection: '#e8e8e8',
    inactiveSelection: '#e4e6f1',
    button: '#e5e5e5',
    buttonHover: '#cccccc',
    input: '#ffffff',
    badge: '#cccccc',
    menu: '#ffffff',
    link: '#005fb8',
  },
};

const VIEWS: ViewKind[] = ['graph', 'changes', 'commits', 'sideGraph', 'branches', 'stashes', 'commit', 'compare', 'worktreeSetup', 'conflicts', 'repositories'];

/** How long the language model the preview pretends to ask waits for its turn, and then writes. */
const PRETEND_WAIT = 1500;
const PRETEND_WRITE = 6000;
/** What the preview calls the language model it pretends. */
const PRETEND_MODEL = 'A pretended model';

/** `data` is what the extension would write on the page: the view it is, and for a commit which one. */
function page(theme: keyof typeof THEMES, data: Record<string, string>): string {
  const attributes = Object.entries(data).map(([name, value]) => `data-${name}="${value.replace(/[&<>"]/g, '')}"`).join(' ');
  const t = THEMES[theme];
  const dark = theme === 'dark';
  return `<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width, initial-scale=1.0">
<title>Gitardo preview</title>
<style>
:root {
  --vscode-font-family: "Segoe UI", system-ui, sans-serif;
  --vscode-font-size: 13px;
  --vscode-editor-font-family: Consolas, monospace;
  --vscode-foreground: ${t.foreground};
  --vscode-descriptionForeground: ${t.description};
  --vscode-panel-border: ${t.border};
  --vscode-panel-background: ${t.background};
  --vscode-focusBorder: #0078d4;
  --vscode-progressBar-background: #0078d4;
  --vscode-list-hoverBackground: ${t.hover};
  --vscode-list-activeSelectionBackground: ${t.selection};
  --vscode-list-activeSelectionForeground: ${dark ? '#ffffff' : '#000000'};
  --vscode-list-inactiveSelectionBackground: ${t.inactiveSelection};
  --vscode-button-secondaryBackground: ${t.button};
  --vscode-button-secondaryForeground: ${t.foreground};
  --vscode-button-secondaryHoverBackground: ${t.buttonHover};
  --vscode-button-background: #0078d4;
  --vscode-button-foreground: #ffffff;
  --vscode-button-hoverBackground: #026ec1;
  --vscode-errorForeground: ${dark ? '#f85149' : '#c72e0f'};
  --vscode-editor-background: ${dark ? '#1f1f1f' : '#ffffff'};
  --vscode-editorWidget-background: ${dark ? '#202020' : '#f3f3f3'};
  --vscode-testing-iconPassed: ${dark ? '#73c991' : '#388a34'};
  --vscode-testing-iconFailed: ${dark ? '#f14c4c' : '#e51400'};
  --vscode-testing-iconQueued: ${dark ? '#cca700' : '#bf8803'};
  --vscode-diffEditor-insertedLineBackground: ${dark ? '#9bb95533' : '#9ccc2c40'};
  --vscode-diffEditor-removedLineBackground: ${dark ? '#ff000033' : '#ff000033'};
  --vscode-editorLineNumber-foreground: ${dark ? '#6e7681' : '#6e7681'};
  --vscode-editorGroupHeader-tabsBackground: ${dark ? '#181818' : '#f8f8f8'};
  --vscode-list-dropBackground: ${dark ? '#383b3d' : '#d6ebff'};
  --vscode-inputValidation-warningBackground: ${dark ? '#352a05' : '#f6f5d2'};
  --vscode-inputValidation-warningBorder: #b89500;
  --vscode-toolbar-hoverBackground: ${t.hover};
  --vscode-input-background: ${t.input};
  --vscode-input-foreground: ${t.foreground};
  --vscode-input-placeholderForeground: ${t.description};
  --vscode-badge-background: ${t.badge};
  --vscode-badge-foreground: ${dark ? '#f8f8f8' : '#3b3b3b'};
  --vscode-menu-background: ${t.menu};
  --vscode-menu-foreground: ${t.foreground};
  --vscode-menu-selectionBackground: #0078d4;
  --vscode-menu-selectionForeground: #ffffff;
  --vscode-textLink-foreground: ${t.link};
  --vscode-gitDecoration-addedResourceForeground: ${dark ? '#81b88b' : '#587c0c'};
  --vscode-gitDecoration-modifiedResourceForeground: ${dark ? '#e2c08d' : '#895503'};
  --vscode-gitDecoration-deletedResourceForeground: ${dark ? '#c74e39' : '#ad0707'};
  --vscode-gitDecoration-renamedResourceForeground: ${dark ? '#73c991' : '#007100'};
  --vscode-gitDecoration-untrackedResourceForeground: ${dark ? '#73c991' : '#007100'};
  --vscode-gitDecoration-conflictingResourceForeground: ${dark ? '#e4676b' : '#ad0707'};
}
body { background: ${t.background}; }
</style>
<link href="/webview/index.css" rel="stylesheet">
</head>
<body class="vscode-${theme}" ${attributes}>
<div id="root"></div>
<script>
window.acquireVsCodeApi = () => ({
  async postMessage(message) {
    const response = await fetch('/message?theme=${theme}', { method: 'POST', body: JSON.stringify(message) });
    for (const reply of await response.json()) window.postMessage(reply, '*');
  },
  getState: () => JSON.parse(sessionStorage.getItem('gitardo') || 'null'),
  // Hands the state back, as the one of VS Code does.
  setState: (state) => (sessionStorage.setItem('gitardo', JSON.stringify(state)), state),
});
</script>
<script type="module" src="/webview/index.js"></script>
</body>
</html>`;
}

async function main() {
  const given = process.argv.slice(2).filter((argument) => !argument.startsWith('--'));
  const folders = (given.length ? given : ['.']).map((folder) => path.resolve(folder));
  if (!fs.existsSync(engineBinary)) {
    throw new Error(`Gitardo's engine is not at ${engineBinary}: build it with cargo build -p server in rust/, or name it with --engine=.`);
  }
  const log = { info: () => {}, warn: console.warn, error: console.error, debug: () => {} };
  const settings = engineSettings({}, new Set(), {}, 0);
  const client = new EngineClient({ binary: engineBinary, clientVersion: '0.0.0-preview', settings: () => settings, logLevel: () => 'info', log });
  const reads = new Reads(() => client);
  const discovered = await reads.discover(folders);
  const roots = discovered.map((found) => found.folder);
  const grouped = groupRepositories(discovered).map(({ repository, depth }) => ({ repository: { ...repository, name: repositoryName(repository.folder, folders) }, depth }));
  const repos = grouped.map(({ repository, depth }) => ({ root: repository.folder, name: repository.name, depth }));
  let repo: Repository | null = roots.length ? { root: roots[0] } : null;
  let limit = PAGE_SIZE;
  let filter: Filter | null = null;
  let scope: Scope | null = null;
  /** What the references of each repository list, by its folder, and what the settings of the graph would say, kept while the server runs. */
  const listed = new Map<string, Scope>();
  let showStashes = true;
  let traceSelected = true;
  let firstParent = false;
  let graphColumns = GRAPH_COLUMNS;
  let dateSeparators = true;
  let combineUpstream = true;
  let oneLane = false;
  let compactRows = true;
  let branchSort: BranchSort = 'name';
  /** Kept while the server runs, for each repository. */
  const favorites = new Map<string, string[]>();
  /** The worktrees of the repository shown, which the views can be pointed at, and the repository to go back to. */
  let worktrees: string[] = [];
  let home: (typeof repos)[number] | null = null;
  const inRoots = (dir: string) => roots.find((root) => samePath(root, dir));
  /** The settings of new worktrees, kept while the server runs, as the page saves them. */
  const setup: { user: SetupLayer; workspace: SetupLayer } = { user: {}, workspace: {} };
  /** The two sides of the tab of a comparison, as `from=` and `to=` name them, once the page of one was asked for. */
  let compared: { from: string; to: string; mode: CompareMode; path: string | null } | null = null;
  /** Whether the page is the review of the conflicts, which is sent the review when it is ready. */
  let reviewing = false;
  /** Whether the page is the Repositories view, which is sent its rows in place of the state. */
  let listing = false;
  /** The folders of the rows of the Repositories view, each of which a click shows. */
  let rowFolders: string[] = [];

  /**
   * The rows of the Repositories view: what the engine says each repository found and each of its worktrees is on, read
   * once while the server runs since nothing watches their folders here, and the one shown from its own read.
   */
  async function repositories(): Promise<HostMessage[]> {
    const summaries = await client.summaries(roots);
    const shown = repo ? await reads.parts(repo, true) : null;
    const rows = repositoryRows({ repositories: grouped, summaries, state: shown, running: null });
    rowFolders = rows.map((row) => row.folder);
    const parts = shown && { root: shown.folder, home: null, agentsWindow: false, worktrees: shown.worktrees, submodules: shown.submodules };
    return [{ type: 'repositories', rows, shown: parts }];
  }
  /**
   * When each conflict was asked about, by file and fingerprint. There is no language model here: the preview pretends,
   * and answers a little more each time the page asks for the review again.
   */
  const pretended = new Map<string, number>();
  /** What was chosen in the review in place of what is proposed, by file and fingerprint, while the server runs. */
  const chosen = new Map<string, Choice>();

  async function review(): Promise<HostMessage[]> {
    if (!repo) return [{ type: 'review', review: null, error: 'No repository.' }];
    const conflicted = await reads.conflicted(repo);
    const plans = await conflictPlans(reads, repo, conflicted);
    const operation = await reads.operation(repo).catch(() => null);
    const [oursLabel, theirsLabel] = CONFLICT_SIDES[operation ?? 'none'];
    const {
      names: [oursName, theirsName],
      subjects: [oursSubject, theirsSubject],
    } = await reads.conflictSides(repo);
    const sides = new Map(plans.flatMap((plan) => plan.conflicts.map((conflict): [string, Conflict] => [`${plan.path}\0${fingerprint(plan.text, conflict)}`, conflict])));
    const now = Date.now();
    const pretend = (id: string) => {
      const conflict = sides.get(id);
      return conflict && `${conflict.ours}${conflict.theirs}`;
    };
    const asked = {
      answer: (file: string, print: string): Answer | undefined => {
        const id = `${file}\0${print}`;
        const at = pretended.get(id);
        const text = pretend(id);
        if (at === undefined || text === undefined || now - at < PRETEND_WAIT + PRETEND_WRITE) return undefined;
        return { text, reason: 'The preview has no language model: it puts the two sides one after the other.', confidence: 'low', model: PRETEND_MODEL };
      },
      asking: (file: string, print: string): Asking | undefined => {
        const id = `${file}\0${print}`;
        const at = pretended.get(id);
        const text = pretend(id) ?? '';
        if (at === undefined) return undefined;
        if (now - at < PRETEND_WAIT) return { state: 'waiting' };
        return { state: 'thinking', text: text.slice(0, Math.floor((text.length * (now - at - PRETEND_WAIT)) / PRETEND_WRITE)) };
      },
      choice: (file: string, print: string) => chosen.get(`${file}\0${print}`),
    };
    const files = reviewFiles(plans, true, asked);
    const busy = files.some((file) => file.conflicts.some((conflict) => conflict.asking && conflict.asking.state !== 'failed'));
    const unmarked = conflicted.filter((file) => !plans.some((plan) => plan.path === file));
    const deleted = await deletedConflicts(reads, repo, unmarked);
    const others = unmarked.filter((file) => !deleted.some((each) => each.path === file));
    const shown = { root: repo.root, operation, oursLabel, theirsLabel, oursName, theirsName, oursSubject, theirsSubject, files, deleted, others, rules: true, ai: true, asking: busy, model: PRETEND_MODEL, report: null, conflicted: conflicted.length };
    return [{ type: 'review', review: shown }];
  }

  async function comparison(): Promise<HostMessage[]> {
    if (!repo || !compared) return [];
    const side = async (name: string) => {
      if (name === WORKTREE) return { name: 'Working tree', hash: WORKTREE, live: true };
      const hash = await reads.resolve(repo!, name);
      return hash && { name: hash.startsWith(name) ? hash.slice(0, 7) : name, hash, live: !hash.startsWith(name) };
    };
    const [from, to] = await Promise.all([side(compared.from), side(compared.to)]);
    if (!from || !to) return [{ type: 'compareView', view: null, error: 'Git does not know these.' }];
    const found = await reads.compareSides(repo, from.hash, to.hash, compared.mode, compared.path);
    if (!found) return [{ type: 'compareView', view: null }];
    const patch = await reads.comparePatch(repo, found.files, found.since, to.hash, compared.path);
    return [
      { type: 'compareView', view: { from, to, mode: compared.mode, ...found } },
      { type: 'comparePatch', since: found.since, to: to.hash, patch },
    ];
  }

  async function worktreeSetup(): Promise<HostMessage[]> {
    if (!repo) return [{ type: 'worktreeSetup', info: null, error: 'No repository.' }];
    const one = (kind: 'link' | 'copy'): [string[], SetupSource] =>
      setup.workspace[kind] ? [setup.workspace[kind]!, 'workspace'] : setup.user[kind] ? [setup.user[kind]!, 'user'] : [[], 'none'];
    const [link, linkFrom] = one('link');
    const [copy, copyFrom] = one('copy');
    const commands = setup.workspace.commands ?? setup.user.commands;
    const commandsFrom: SetupSource = setup.workspace.commands ? 'workspace' : setup.user.commands ? 'user' : 'none';
    const others = (await reads.parts(repo)).worktrees.filter((worktree) => !worktree.isMissing && !samePath(worktree.folder, repo!.root)).length;
    const info = {
      root: repo.root,
      entries: await reads.setupIgnored(repo.root),
      commands: { effective: commands ?? [], from: commandsFrom, proposed: await reads.setupCommands(repo.root) },
      user: setup.user,
      workspace: { ...setup.workspace, name: path.basename(repo.root), file: path.join(repo.root, '.vscode', 'settings.json') },
      vscode: { link: [], copy: [] },
      effective: { link, copy, linkFrom, copyFrom },
      worktrees: others,
    };
    return [{ type: 'worktreeSetup', info }];
  }

  async function state(): Promise<HostMessage[]> {
    if (!repo) return [{ type: 'state', state: null }];
    const root = repo.root;
    const hosting = await reads.hosting(root);
    const asked = { limit, filter, scope, stashes: showStashes, firstParent };
    const read = await graphState(client, root, await reads.parts(repo, true), asked, (wanted) => readCommits(client, root, wanted, PAGE_SIZE));
    scope = read.scope;
    worktrees = read.worktrees.filter((worktree) => !worktree.isMissing).map((worktree) => worktree.folder);
    const away = inRoots(read.root) ? null : home;
    // Every part, each time: the preview keeps nothing of what each page was sent.
    const shown: RepoState = { ...sortRefs(read, branchSort), favorites: favorites.get(read.root) ?? [], defaultPull: 'pullRebaseAutostash', repos, hosting, agentsWindow: true, worktreesRoot: null, openBranches: 'checkout', listed: pruneScope(listed.get(read.root), read), sortOrder: branchSort, traceSelected, oneLane, compactRows, graphColumns, dateSeparators, combineUpstream, islands, resolveWithAI: true, home: away, keepOpen: false, signOff: false, tagMarks: null };
    return [{ type: 'state', state: partsIn(shown, ALL_PARTS), parts: [...ALL_PARTS] }];
  }

  /** `light` for a page in the light theme, which can have other file icons. */
  async function handle(message: WebviewMessage, light: boolean): Promise<HostMessage[]> {
    switch (message.type) {
      case 'selectRepo': {
        const root = inRoots(message.root) ?? [...worktrees, ...rowFolders].find((dir) => samePath(dir, message.root));
        if (!root) return [];
        const shown = repo && inRoots(repo.root);
        if (shown) home = repos.find((each) => each.root === shown) ?? home;
        repo = { root };
        filter = null;
        scope = null;
        limit = PAGE_SIZE;
        return state();
      }
      case 'setFilter':
        filter = message.filter;
        limit = PAGE_SIZE;
        return state();
      case 'setScope':
        scope = message.scope;
        limit = PAGE_SIZE;
        return state();
      case 'setListed':
        if (!repo) return [];
        if (message.listed) listed.set(repo.root, message.listed);
        else listed.delete(repo.root);
        return state();
      case 'setShowStashes':
        showStashes = message.show === true;
        return state();
      case 'setDateSeparators':
        dateSeparators = message.show === true;
        return state();
      case 'setCombineUpstream':
        combineUpstream = message.combine === true;
        return state();
      case 'setBranchSort':
        branchSort = message.sort === 'date' ? 'date' : 'name';
        return state();
      case 'setGraphColumns':
        graphColumns = GRAPH_COLUMNS.filter((column) => message.columns.includes(column));
        return state();
      case 'setFirstParent':
        firstParent = message.only === true;
        return state();
      case 'setOneLane':
        oneLane = message.one === true;
        return state();
      case 'setCompactRows':
        compactRows = message.compact === true;
        return state();
      case 'setTraceSelected':
        traceSelected = message.trace === true;
        return state();
      case 'setFavorite': {
        if (!repo) return [];
        const others = (favorites.get(repo.root) ?? []).filter((ref) => ref !== message.ref);
        favorites.set(repo.root, message.favorite ? [...others, message.ref] : others);
        return state();
      }
      case 'loadMore':
        limit += PAGE_SIZE;
        return state();
      case 'focus':
        return [];
      // No editors here: nothing is ever unsaved.
      case 'save':
      case 'compareWithSaved':
        return [];
      // Nor tabs of the graph: the page is the one view there is.
      case 'openInTab':
      case 'closeTab':
        return [];
      case 'ready':
        return [...(await state()), ...(await comparison()), ...(reviewing ? await review() : [])];
      case 'getReview':
        return review();
      case 'askAI': {
        const [shown] = await review();
        const files = shown.type === 'review' ? (shown.review?.files ?? []) : [];
        for (const file of files) {
          for (const conflict of file.conflicts) {
            const wanted = message.conflicts ? message.conflicts.some((ref) => ref.path === file.path && ref.key === conflict.key) : !conflict.proposal;
            if (wanted && conflict.proposal?.source !== 'rules' && conflict.proposal?.source !== 'choice') pretended.set(`${file.path}\0${conflict.key.slice(conflict.key.indexOf(':') + 1)}`, Date.now());
          }
        }
        return review();
      }
      case 'stopAsking':
        pretended.clear();
        return review();
      case 'getLineBlame': {
        const print = message.conflict.key.slice(message.conflict.key.indexOf(':') + 1);
        const lines = repo ? await reads.reviewLineBlame(repo, message.conflict.path, print, message.version).catch(() => null) : null;
        return [{ type: 'lineBlame', conflict: message.conflict, version: message.version, lines }];
      }
      case 'chooseResolution': {
        const id = `${message.conflict.path}\0${message.conflict.key.slice(message.conflict.key.indexOf(':') + 1)}`;
        if (message.choice) chosen.set(id, message.choice);
        else chosen.delete(id);
        return review();
      }
      case 'acceptSame': {
        // The choice of a conflict is given to those of the other files that are the same, and all of them accepted.
        const sent = await review();
        const files = sent.flatMap((each) => (each.type === 'review' && each.review ? each.review.files : []));
        const others = sameConflicts(files).get(conflictId(message.conflict.path, message.conflict.key)) ?? [];
        const print = fingerprintOf(message.conflict.key);
        const choice = chosen.get(`${message.conflict.path}\0${print}`);
        for (const other of others) if (choice) chosen.set(`${other.path}\0${print}`, choice);
        return [...(await review()), { type: 'acceptConflicts', conflicts: [message.conflict, ...others].map(({ path, key }) => ({ path, key })) }];
      }
      case 'chooseConflictModel':
        // The preview has no language model to choose.
        return [];
      case 'refresh':
        return state();
      case 'swapCompare':
        if (compared) compared = { ...compared, from: compared.to, to: compared.from };
        return comparison();
      case 'setCompareMode':
        if (compared) compared = { ...compared, mode: message.mode };
        return comparison();
      case 'setComparePath':
        if (compared) compared = { ...compared, path: message.path };
        return comparison();
      case 'getLog': {
        const log = repo && (await reads.branchLog(repo, message.limit));
        return log ? [{ type: 'log', log }] : [];
      }
      case 'getComparison': {
        const comparison = repo && (await reads.compare(repo, message.from, message.to));
        return comparison ? [{ type: 'comparison', comparison }] : [];
      }
      case 'show':
        return [{ type: 'reveal', hash: message.hash }];
      case 'trace':
        // A page of the preview is one view: there is no graph beside the branches to bring the history out in.
        return [];
      case 'goTo': {
        const hash = repo && (await reads.resolve(repo, message.revision));
        if (!repo || !hash) return [];
        const root = repo.root;
        const position = async (narrowed: Filter | null, branches: Scope | null) =>
          positionOnEngine(client, root, hash, await historyOf(client, root, narrowed, branches, null, firstParent)).catch(() => -1);
        const shown = filter;
        const among = scope;
        let index = await position(shown, among);
        if (index < 0 && shown) {
          filter = null;
          index = await position(null, among);
        }
        if (index < 0 && among) {
          scope = null;
          index = await position(null, null);
        }
        if (index < 0) {
          filter = { kind: 'ref', ref: hash, lost: true };
          index = 0;
        }
        limit = Math.max(filter === shown && scope === among ? limit : PAGE_SIZE, (Math.floor(index / PAGE_SIZE) + 1) * PAGE_SIZE);
        return [...(await state()), { type: 'reveal', hash }];
      }
      case 'find': {
        const { search } = message;
        const searched = filter && 'query' in filter ? null : filter;
        const found =
          repo &&
          (await historyOf(client, repo.root, searched, scope, null, firstParent)
            .then((history) => matchesOnEngine(client, repo!.root, search, history))
            .catch(() => null));
        return [{ type: 'found', search, ...(found ?? { hashes: [], more: false, failed: true }) }];
      }
      case 'getDetail':
        return [{ type: 'detail', hash: message.hash, detail: (repo && (await reads.commitDetail(repo, message.hash))) ?? null }];
      case 'getPatch': {
        const detail = repo && (await reads.commitDetail(repo, message.hash));
        return [{ type: 'patch', hash: message.hash, patch: (repo && detail && (await reads.commitPatch(repo, detail))) ?? null }];
      }
      case 'getWorktreeSetup':
        return worktreeSetup();
      case 'previewWorktreeSetup': {
        if (!repo) return [];
        const patterns = { link: cleanPatterns(message.patterns.link), copy: cleanPatterns(message.patterns.copy) };
        return [{ type: 'worktreeSetupPreview', patterns: message.patterns, preview: await reads.setupPreview(repo.root, patterns) }];
      }
      // No theme of VS Code here: the page takes the colors of Dark+ or Light+.
      case 'syntaxTheme':
        return [{ type: 'syntaxTheme', theme: null }];
      case 'fileIcons': {
        if (!iconThemeFile || !iconThemeRoot) return [{ type: 'fileIcons', theme: null }];
        const theme = await readFileIconTheme(iconThemeFile, light ? 'light' : 'dark');
        const address = (file: string) => `/icon-theme/${path.relative(iconThemeRoot, file).split(path.sep).map(encodeURIComponent).join('/')}`;
        return [{ type: 'fileIcons', theme: addressed(theme, languages, address) }];
      }
      case 'saveWorktreeSetup':
        setup[message.target] = message.patterns
          ? {
              link: cleanPatterns(message.patterns.link),
              copy: cleanPatterns(message.patterns.copy),
              commands: message.commands ? cleanCommands(message.commands) : setup[message.target].commands,
            }
          : {};
        return worktreeSetup();
      default:
        console.log('not available in the preview:', JSON.stringify(message));
        return [];
    }
  }

  const types: Record<string, string> = {
    '.js': 'text/javascript',
    '.css': 'text/css',
    '.ttf': 'font/ttf',
    '.woff': 'font/woff',
    '.woff2': 'font/woff2',
    '.svg': 'image/svg+xml',
    '.png': 'image/png',
  };

  http
    .createServer(async (request, response) => {
      const url = new URL(request.url ?? '/', 'http://localhost');
      try {
        if (request.method === 'POST' && url.pathname === '/message') {
          let body = '';
          for await (const chunk of request) body += chunk;
          response.setHeader('Content-Type', 'application/json');
          const replies = await handle(JSON.parse(body), url.searchParams.get('theme') === 'light');
          // The Repositories view is sent its rows wherever another view is sent the state.
          const states = replies.filter((reply) => reply.type === 'state');
          response.end(JSON.stringify(listing && states.length ? [...replies.filter((reply) => reply.type !== 'state'), ...(await repositories())] : replies));
        } else if (url.pathname === '/') {
          response.setHeader('Content-Type', 'text/html');
          const theme = url.searchParams.get('theme') === 'light' ? 'light' : 'dark';
          const view = VIEWS.find((candidate) => candidate === url.searchParams.get('view')) ?? 'graph';
          reviewing = view === 'conflicts';
          listing = view === 'repositories';
          // The tab of a commit: of the one asked for with `commit=`, or of the last.
          const commit = view === 'commit' && repo ? await reads.resolve(repo, url.searchParams.get('commit') ?? 'HEAD') : null;
          const files = url.searchParams.get('files') === 'list' ? 'list' : 'tree';
          // The tab of a comparison: of `from=` and `to=`, the branch checked out and the one before it when not given.
          if (view === 'compare' && repo) {
            const mode = url.searchParams.get('mode') === 'direct' ? 'direct' : 'diverged';
            compared = { from: url.searchParams.get('from') ?? 'HEAD~1', to: url.searchParams.get('to') ?? 'HEAD', mode, path: url.searchParams.get('path') };
            response.end(page(theme, { view, root: repo.root, files }));
          } else response.end(page(theme, commit && repo ? { view, commit, root: repo.root, files } : { view }));
        } else if (url.pathname.startsWith('/icon-theme/') && iconThemeRoot) {
          // The files of the file icon theme, never out of its extension.
          const parts = url.pathname.slice(12).split('/').map(decodeURIComponent);
          const file = path.join(iconThemeRoot, ...parts.filter((part) => part && part !== '..'));
          if (!file.startsWith(iconThemeRoot + path.sep)) throw new Error(`Not a file of the icon theme: ${url.pathname}`);
          response.setHeader('Content-Type', types[path.extname(file)] ?? 'application/octet-stream');
          response.end(fs.readFileSync(file));
        } else {
          // In folders too, such as the script that colors code and its chunks: never out of the build.
          const file = path.join(assets, ...url.pathname.split('/').filter((part) => part && part !== '..'));
          response.setHeader('Content-Type', types[path.extname(file)] ?? 'application/octet-stream');
          response.end(fs.readFileSync(file));
        }
      } catch (error) {
        response.statusCode = 500;
        response.end(String(error));
      }
    })
    .listen(port, '127.0.0.1', () => console.log(`Gitardo preview of ${roots.join(', ') || 'no repository'} on http://localhost:${port}`));
}

void main();
