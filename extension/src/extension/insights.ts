/**
 * The **Insights** tab (`insights.page`, milestone M61): an editor tab for each repository with the numbers of its
 * history over a span of time, the commits of each week, the files changed most often and the people, for what is
 * checked out or a branch, and for all of it or one folder or file. The engine counts them from one `git log
 * --numstat` (`read/insights.read-numbers`) and sends them as it counts; the tab shows them as they come.
 *
 * The history is read when the tab opens, when the span, the branch or the path changes and on **Refresh**, never
 * because the repository was read again; each of those, and closing the tab, cancels the read running. The tab keeps
 * nothing across a reload of the window, and nothing is sent anywhere.
 */
import * as fs from 'node:fs';
import * as path from 'node:path';
import * as vscode from 'vscode';
import { insightsNumbers } from '../engine/insights';
import { type Repository, reads } from '../engine/reads';
import { FIRST_SPAN, type InsightsAsk, type InsightsInfo, type InsightsPath, type Numbers, type Span } from '../shared/insights';
import type { Filter } from '../shared/protocol';
import type { ControllerHost } from './controllerHost';
import { isCancelled } from './repositorySession';

/** A tab open, with what it counts and the numbers so far. */
interface Tab {
  panel: vscode.WebviewPanel;
  repo: Repository;
  branch: string | null;
  path: InsightsPath | null;
  span: Span;
  numbers: Numbers | null;
  failed?: string;
  /** The read running, which another read, or the tab closed, aborts. */
  reading: AbortController | null;
}

/** Two spellings of the same folder are one key, whatever the slashes and, on Windows, the case. */
const keyOf = (root: string) => (process.platform === 'win32' ? path.resolve(root).toLowerCase() : path.resolve(root));

/** The **Insights** tabs, one for each repository. */
export class InsightsTabs {
  private readonly tabs = new Map<string, Tab>();

  constructor(
    private readonly host: Pick<ControllerHost, 'attach' | 'fileHistory' | 'followers' | 'heldFor' | 'log' | 'post' | 'requireState' | 'selectRepo' | 'showRepoOf'>,
    /** Narrows the graph the views show to a search. */
    private readonly setFilter: (filter: Filter) => Promise<void>,
  ) {}

  /**
   * Opens the tab of the repository the views show, or of the one that holds a folder or a file, for that folder or
   * file; the tab open for the repository is shown, counting what was asked.
   */
  async open(uri?: vscode.Uri): Promise<void> {
    if (!(await this.host.requireState())) return;
    if (uri?.scheme === 'file') await this.host.showRepoOf(uri);
    const repo = this.host.followers.repo;
    if (!repo) return;
    const relative = uri?.scheme === 'file' ? path.relative(repo.root, uri.fsPath).replace(/\\/g, '/') : '';
    if (relative.startsWith('..') || path.isAbsolute(relative)) {
      void vscode.window.showWarningMessage('Gitardo: choose a folder or a file of this repository to see its numbers.');
      return;
    }
    const isFolder = !!relative && !!uri && fs.statSync(uri.fsPath, { throwIfNoEntry: false })?.isDirectory() === true;
    this.show(repo, relative ? { path: relative, isFolder } : null);
  }

  /** Opens the tab of a repository, from the menu of its row. */
  async openFor(root: string): Promise<void> {
    await this.host.selectRepo(root);
    await this.open();
  }

  /** Shows the tab of a repository counting all of it or a path, making it when there is none. */
  private show(repo: Repository, counted: InsightsPath | null): void {
    const open = this.tabs.get(keyOf(repo.root));
    if (open) {
      open.panel.reveal();
      if (open.path?.path === counted?.path) return;
      open.path = counted;
      return void this.read(open);
    }
    const title = `Insights · ${path.basename(repo.root)}`;
    const panel = vscode.window.createWebviewPanel('gitardo.insights', title, vscode.ViewColumn.Active, { retainContextWhenHidden: true });
    const tab: Tab = { panel, repo, branch: null, path: counted, span: FIRST_SPAN, numbers: null, reading: null };
    this.tabs.set(keyOf(repo.root), tab);
    const attachment = this.host.attach(panel.webview, 'insights', { root: repo.root });
    panel.onDidDispose(() => {
      attachment.dispose();
      tab.reading?.abort();
      tab.reading = null;
      if (this.tabs.get(keyOf(repo.root)) === tab) this.tabs.delete(keyOf(repo.root));
    });
  }

  /** The tab of a webview, if it is one of these. */
  private tabOf(webview: vscode.Webview): Tab | undefined {
    return [...this.tabs.values()].find((tab) => tab.panel.webview === webview);
  }

  /** The page asks for what it shows, as it opens. */
  async opened(webview: vscode.Webview): Promise<void> {
    const tab = this.tabOf(webview);
    if (!tab) return;
    // A page loaded again while its read runs is sent what there is; one with nothing reads.
    if (tab.reading || tab.numbers || tab.failed) return this.send(tab);
    await this.read(tab);
  }

  /** What the page asks: another span, branch or path, a read again, or a file or a person shown elsewhere. */
  async ask(webview: vscode.Webview, ask: InsightsAsk): Promise<void> {
    const tab = this.tabOf(webview);
    if (!tab || !ask) return;
    const file = (relative: string) => vscode.Uri.file(path.join(tab.repo.root, ...relative.split('/')));
    switch (ask.kind) {
      case 'span':
        tab.span = ask.span;
        return this.read(tab);
      case 'branch':
        tab.branch = typeof ask.branch === 'string' ? ask.branch : null;
        return this.read(tab);
      case 'wholeRepository':
        tab.path = null;
        return this.read(tab);
      case 'ofFile':
        tab.path = { path: ask.path, isFolder: false };
        return this.read(tab);
      case 'refresh':
        return this.read(tab);
      case 'fileHistory':
        return this.host.fileHistory(file(ask.path));
      case 'openFile':
        return void vscode.commands.executeCommand('vscode.open', file(ask.path));
      case 'copyEmail':
        return void vscode.env.clipboard.writeText(ask.email);
      case 'author':
        await this.host.selectRepo(tab.repo.root);
        await vscode.commands.executeCommand('gitardo.graph.focus');
        return this.setFilter({ kind: 'author', query: ask.name });
    }
  }

  /** Counts what the tab asks, in place of the read running, and sends the page the numbers as they come. */
  private async read(tab: Tab): Promise<void> {
    tab.reading?.abort();
    const reading = new AbortController();
    tab.reading = reading;
    tab.numbers = null;
    tab.failed = undefined;
    this.send(tab);
    const current = () => tab.reading === reading;
    const asked = { revision: tab.branch, span: tab.span, path: tab.path?.path ?? null };
    const soFar = (numbers: Numbers) => {
      if (!current()) return;
      tab.numbers = numbers;
      this.send(tab);
    };
    try {
      const numbers = await insightsNumbers(reads.client(), tab.repo.root, asked, soFar, reading.signal);
      if (!current()) return;
      tab.numbers = numbers;
    } catch (error) {
      if (!current() || isCancelled(error)) return;
      tab.failed = error instanceof Error ? error.message : String(error);
      this.host.log.error(tab.failed);
    }
    tab.reading = null;
    this.send(tab);
  }

  /** Sends the page what its tab has. */
  private send(tab: Tab): void {
    const held = this.host.heldFor(tab.repo.root);
    const info: InsightsInfo = {
      name: path.basename(tab.repo.root),
      branch: tab.branch,
      local: held?.branches.map((branch) => branch.name) ?? [],
      remote: held?.remoteBranches.map((branch) => branch.name) ?? [],
      path: tab.path,
      span: tab.span,
      numbers: tab.numbers,
      reading: !!tab.reading,
      failed: tab.failed,
    };
    this.host.post({ type: 'insights', info }, tab.panel.webview);
  }
}
