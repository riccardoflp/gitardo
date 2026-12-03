/**
 * The tab of an explanation (`explain.page`, milestone M57), which the follow-up `explain` of `explain.changes` and of
 * `explain.release-notes` opens. There is one, as on the desktop: asking for another explanation shows it in the same
 * tab, and the question before it is cancelled. The engine reads the commits, writes the question and asks a language
 * model of VS Code (`read/explain.ask`); the tab shows the text as it comes, then the answer with what was sent.
 * Nothing is kept once the tab closes.
 */
import * as vscode from 'vscode';
import { type Repository, reads } from '../engine/reads';
import { EXPLAIN_TAB, type ExplainRead, type ExplainTarget, isOneCommit, otherQuestion } from '../shared/explain';
import type { ToViews, ViewKind } from '../shared/protocol';

/** What the tab asks of the controller: its page, the repository its messages are about, the activity, and its posts. */
export interface ExplainHost {
  attach(webview: vscode.Webview, kind: ViewKind, data?: Record<string, string>): vscode.Disposable;
  pin(webview: vscode.Webview, repo: Repository | null): void;
  track<T>(title: string, work: () => Promise<T>): Promise<T>;
  post(message: ToViews, to: vscode.Webview): void;
}

/** What the engine or VS Code said of a question that failed. */
const errorText = (error: unknown) => (error instanceof Error ? error.message : String(error));

export class ExplainTab {
  private panel: vscode.WebviewPanel | undefined;
  private read: ExplainRead | undefined;
  private repo: Repository | undefined;
  /** What cancels the question whose answer comes. */
  private asking: AbortController | undefined;

  constructor(private readonly host: ExplainHost) {}

  /** Whether a webview is that of this tab. */
  shows(webview: vscode.Webview): boolean {
    return this.panel?.webview === webview;
  }

  /** The tab has loaded: it is sent what it shows. */
  ready(): void {
    if (this.panel && this.read) this.host.post({ type: 'explain', read: this.read }, this.panel.webview);
  }

  /** Opens the tab, or shows the one open, on commits of a repository, and asks the engine about them now. */
  async open(target: ExplainTarget, repo: Repository): Promise<void> {
    const panel = this.panel ?? this.create();
    panel.reveal();
    this.host.pin(panel.webview, repo);
    this.repo = repo;
    this.asking?.abort();
    const asking = new AbortController();
    this.asking = asking;
    this.show({ kind: 'asking', target, text: '' });
    const onText = (text: string) => {
      if (this.asking === asking) this.show({ kind: 'asking', target, text });
    };
    let read: ExplainRead;
    try {
      const answer = await this.host.track('Explaining with AI', () => reads.client().askExplain(repo.root, target, onText, asking.signal));
      read = answer.kind === 'answered' ? { ...answer, target } : { kind: 'failed', target, message: answer.message };
    } catch (failure) {
      read = { kind: 'failed', target, message: errorText(failure) };
    }
    // A question stopped, or another asked meanwhile, shows nothing of this one.
    if (this.asking !== asking) return;
    this.asking = undefined;
    this.show(read);
  }

  /** What the tab asks: the answer stopped, the same asked again, or the other question asked about the same commits. */
  async asked(ask: 'stop' | 'again' | 'other'): Promise<void> {
    const read = this.read;
    if (!read || !this.repo) return;
    if (ask === 'stop') {
      if (read.kind !== 'asking') return;
      this.asking?.abort();
      this.asking = undefined;
      return this.show({ kind: 'stopped', target: read.target, text: read.text });
    }
    if (ask === 'other' && isOneCommit(read.target.subject)) return;
    return this.open(ask === 'other' ? otherQuestion(read.target) : read.target, this.repo);
  }

  private show(read: ExplainRead): void {
    this.read = read;
    this.ready();
  }

  private create(): vscode.WebviewPanel {
    const panel = vscode.window.createWebviewPanel('gitardo.explain', EXPLAIN_TAB, vscode.ViewColumn.Active, {
      retainContextWhenHidden: true,
      // The search of VS Code, for a word of the answer.
      enableFindWidget: true,
    });
    const { webview } = panel;
    const attachment = this.host.attach(webview, 'explain');
    this.panel = panel;
    panel.onDidDispose(() => {
      attachment.dispose();
      this.host.pin(webview, null);
      if (this.panel !== panel) return;
      // Closing the tab closes the question and forgets the answer.
      this.asking?.abort();
      this.asking = undefined;
      this.panel = undefined;
      this.read = undefined;
    });
    return panel;
  }
}
