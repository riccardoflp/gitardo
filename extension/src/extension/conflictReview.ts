import { mayAsk } from '../shared/aiHistory';
import * as path from 'node:path';
import * as vscode from 'vscode';
import { CONFLICT_SIDES, applyReplacements, conflictCount, type ConflictPlan } from '../shared/conflicts';
import { samePath } from '../shared/paths';
import { fingerprint, reviewFiles } from '../shared/review';
import { conflictId, fingerprintOf, sameConflicts } from '../shared/sameConflicts';
import type { ReviewKey } from '../shared/reviewKeys';
import type { BlameVersion, VersionLines } from '../shared/lineBlame';
import { partialResolution, type ConflictAnswer } from '../shared/conflictPrompt';
import type { EngineClient } from '../engine/client';
import { conflictPlans, deletedConflicts, recordedConflicts } from '../engine/conflictPlans';
import type { FileResolutions } from '../engine/messages';
import type { EngineRun } from '../engine/actions';
import { reads, type Repository } from '../engine/reads';
import { engineResolutions } from '../engine/resolutions';
import type { Operation, ToViews, ViewKind } from '../shared/protocol';
import type { Asking, Choice, ConflictRef, ConflictReview, DeletedConflict, Proposal, RecordedConflict, ReviewReport } from '../shared/resolution';
import { conflictModelName } from './ai';
import { proposalUri } from './content';
import { answers, choices } from './answers';
import type { ControllerHost } from './controllerHost';

/** How many conflicts the language model is asked about at the same time. */
const AT_ONCE = 2;
/** How often the tab is sent what the language model has written so far, at most. */
const SEND_EVERY = 120;

/** What the tab of the review needs of the controller. */
export interface ReviewHost {
  attach(webview: vscode.Webview, kind: ViewKind, data: Record<string, string>): vscode.Disposable;
  post(message: ToViews, webview: vscode.Webview): void;
  /** Writes resolutions, with Undo to put back the conflicts: `review.write` of the engine; true once they are written. */
  write(repo: Repository, resolutions: FileResolutions[]): Promise<boolean>;
  /** Whether the rules propose resolutions, and whether the language model can be asked. */
  settings(): { rules: boolean; ai: boolean };
  /** Whether the model may be asked now: with `gitardo.conflicts.aiHistory` on, once the user was told what is sent and agreed. */
  mayAsk(): Promise<boolean>;
}

const errorText = (error: unknown) => (error instanceof Error ? error.message : String(error));

/**
 * The tab where what is proposed for the conflicts of a repository is looked at, accepted all at once or one by one,
 * and written. The rules propose first; the language model is asked about the others when the user wants it.
 */
export class ConflictReviewTab implements vscode.Disposable {
  readonly panel: vscode.WebviewPanel;
  /** Kept apart from the panel, which no longer gives it once it is closed. */
  readonly webview: vscode.Webview;
  private plans: ConflictPlan[] = [];
  private deleted: DeletedConflict[] = [];
  private recorded: RecordedConflict[] = [];
  private others: string[] = [];
  private operation: Operation | null = null;
  private report: ReviewReport | null = null;
  /** How many files of the repository are in conflict, in the review or not. */
  private conflicted = 0;
  private error: string | undefined;
  /** The model the questions go to, as the tab names it, read with the files. */
  private model: string | null = null;
  /** What each side is called, and the subject of its commit, read with the files. */
  private names: [string | null, string | null] = [null, null];
  private subjects: [string | null, string | null] = [null, null];
  /** Where each question to the language model is, by file and fingerprint of the conflict. */
  private readonly asking = new Map<string, Asking>();
  private readonly queue: { path: string; print: string }[] = [];
  private running = 0;
  private cancel?: vscode.CancellationTokenSource;
  private timer?: NodeJS.Timeout;
  private reading?: Promise<void>;
  /**
   * Who last changed the lines of each conflict in each version of its file, once asked for, with the text of the file
   * it was asked of: kept while the tab is open and the file is as it was (`review.line-blame`).
   */
  private readonly blames = new Map<string, { text: string; lines: Promise<VersionLines | null> }>();
  private readonly disposables: vscode.Disposable[] = [];

  constructor(
    private readonly host: ReviewHost,
    readonly repo: Repository,
    /** The files the review is of, or all the files in conflict. */
    private paths: string[] | undefined,
    onDispose: () => void,
  ) {
    this.panel = vscode.window.createWebviewPanel('gitardo.conflicts', `Conflicts · ${path.basename(repo.root)}`, vscode.ViewColumn.Active, {
      retainContextWhenHidden: true,
    });
    this.webview = this.panel.webview;
    this.disposables.push(
      host.attach(this.webview, 'conflicts', { root: repo.root }),
      answers.onDidChange((root) => samePath(root, repo.root) && this.schedule()),
      choices.onDidChange((root) => samePath(root, repo.root) && this.send()),
      vscode.lm.onDidChangeChatModels(() => void this.reload()),
      // Another `blame.ignoreWhitespaceAndMoves` blames other commits.
      vscode.workspace.onDidChangeConfiguration((event) => event.affectsConfiguration('gitardo.blame.ignoreWhitespaceAndMoves') && this.blames.clear()),
    );
    this.panel.onDidDispose(() => {
      this.stop();
      clearTimeout(this.timer);
      this.disposables.forEach((disposable) => disposable.dispose());
      onDispose();
    });
  }

  /** Shows the tab again, of other files when `paths` says so. */
  reveal(paths: string[] | undefined): void {
    if (paths) this.paths = paths;
    this.panel.reveal();
    void this.reload();
  }

  dispose(): void {
    this.panel.dispose();
  }

  /** Reads the files in conflict again, and sends the tab what it shows. */
  reload(): Promise<void> {
    // One read at a time: a second one asked for while one runs follows it.
    const next = (this.reading ?? Promise.resolve()).then(() => this.read());
    this.reading = next.finally(() => {
      if (this.reading === next) this.reading = undefined;
    });
    return next;
  }

  private async read(): Promise<void> {
    try {
      const conflicted = await reads.conflicted(this.repo);
      const files = this.paths ? conflicted.filter((file) => this.paths?.includes(file)) : conflicted;
      // Git wrote a resolution it recorded in some of them, and left them in conflict without markers (`review.recorded`).
      const resolved = await reads.resolvedAsBefore(this.repo).catch(() => []);
      const recorded = files.filter((file) => resolved.some((each) => each.path === file && !each.isStaged));
      this.recorded = await recordedConflicts(reads, this.repo, recorded);
      this.plans = await conflictPlans(
        reads,
        this.repo,
        files.filter((file) => !recorded.includes(file)),
      );
      const unmarked = files.filter((file) => !recorded.includes(file) && !this.plans.some((plan) => plan.path === file));
      this.deleted = await deletedConflicts(reads, this.repo, unmarked);
      this.others = unmarked.filter((file) => !this.deleted.some((each) => each.path === file));
      this.operation = await reads.operation(this.repo).catch(() => null);
      ({ names: this.names, subjects: this.subjects } = await reads.conflictSides(this.repo));
      this.conflicted = conflicted.length;
      this.model = this.host.settings().ai ? await conflictModelName() : null;
      this.error = undefined;
    } catch (error) {
      this.error = errorText(error);
    }
    this.send();
  }

  /** What the tab shows, from the files as they were read last. */
  private review(): ConflictReview {
    const { rules, ai } = this.host.settings();
    const [oursLabel, theirsLabel] = CONFLICT_SIDES[this.operation ?? 'none'];
    const asked = {
      answer: (file: string, print: string) => answers.get(this.repo.root, file, print),
      asking: (file: string, print: string) => this.asking.get(`${file}\0${print}`),
      choice: (file: string, print: string) => choices.get(this.repo.root, file, print),
    };
    return {
      root: this.repo.root,
      operation: this.operation,
      oursLabel,
      theirsLabel,
      oursName: this.names[0],
      theirsName: this.names[1],
      oursSubject: this.subjects[0],
      theirsSubject: this.subjects[1],
      files: reviewFiles(this.plans, rules, asked),
      deleted: this.deleted,
      recorded: this.recorded,
      others: this.others,
      rules,
      ai,
      asking: this.running > 0 || this.queue.length > 0,
      model: this.model,
      report: this.report,
      conflicted: this.conflicted,
    };
  }

  send(): void {
    clearTimeout(this.timer);
    this.timer = undefined;
    if (this.error !== undefined) return this.host.post({ type: 'review', review: null, error: this.error }, this.webview);
    this.host.post({ type: 'review', review: this.review() }, this.webview);
  }

  /** Sends the tab what it shows soon, once for many changes that come close together. */
  private schedule(): void {
    this.timer ??= setTimeout(() => this.send(), SEND_EVERY);
  }

  /** The proposals as they are now for these conflicts, by file. */
  private proposals(refs: ConflictRef[]): Map<string, Proposal[]> {
    const chosen = new Map<string, Proposal[]>();
    for (const file of this.review().files) {
      for (const conflict of file.conflicts) {
        if (!conflict.proposal || !refs.some((ref) => ref.path === file.path && ref.key === conflict.key)) continue;
        chosen.set(file.path, [...(chosen.get(file.path) ?? []), conflict.proposal]);
      }
    }
    return chosen;
  }

  /** Writes the proposals accepted, and says what that did. */
  async write(refs: ConflictRef[]): Promise<void> {
    await this.reading;
    const chosen = this.proposals(refs);
    const files = this.plans.map((plan) => ({ path: plan.path, text: plan.text, conflicts: plan.conflicts.length, proposals: chosen.get(plan.path) ?? [] }));
    const written = files.filter((file) => file.proposals.length);
    if (!written.length) {
      void vscode.window.showErrorMessage('Gitardo: No resolution is accepted.');
      return;
    }
    // The files left without conflicts are staged.
    const staged = written.filter((file) => conflictCount(applyReplacements(file.text, file.proposals)) === 0).length;
    if (!(await this.host.write(this.repo, engineResolutions(files)))) return this.reload();
    const all = written.flatMap((file) => file.proposals);
    this.report = { resolved: all.length, files: written.length, staged, fromAI: all.filter((proposal) => proposal.source === 'ai').length };
    await this.reload();
  }

  /**
   * Puts what the user chose in place of what is proposed for a conflict, or takes the choice back for what was
   * proposed before. Nothing is written: the choice is a proposal like the others, accepted in the tab.
   */
  choose(ref: ConflictRef, choice: Choice | null): void {
    const print = ref.key.slice(ref.key.indexOf(':') + 1);
    if (choice) choices.set(this.repo.root, ref.path, print, choice);
    else choices.delete(this.repo.root, ref.path, print);
  }

  /**
   * **Accept all N** (`review.accept-same`): gives the resolution of a conflict to those of the other files that are
   * the same, the choice of the user or the answer of the language model, in place of a choice they had; then tells
   * the tab which of them to accept, those whose proposal has no warning. In its own file the conflicts that are the
   * same have the same choice and answer already. Nothing is written, and the model is not asked.
   */
  acceptSame(ref: ConflictRef): void {
    const find = (files: ConflictReview['files'], each: ConflictRef) =>
      files.find((file) => file.path === each.path)?.conflicts.find((conflict) => conflict.key === each.key);
    const files = this.review().files;
    const asked = find(files, ref);
    const others = sameConflicts(files).get(conflictId(ref.path, ref.key)) ?? [];
    if (!asked?.proposal || asked.warnings.length || !others.length) return;
    const [root, print] = [this.repo.root, fingerprintOf(ref.key)];
    const choice = choices.get(root, ref.path, print);
    const answer = answers.get(root, ref.path, print);
    for (const other of others.filter((each) => each.path !== ref.path)) {
      if (asked.proposal.source === 'choice' && choice) choices.set(root, other.path, print, choice);
      else choices.delete(root, other.path, print);
      if (asked.proposal.source === 'ai' && answer) answers.set(root, other.path, print, answer);
    }
    const now = this.review().files;
    const plain = [ref, ...others].filter((each) => {
      const conflict = find(now, each);
      return conflict?.proposal && !conflict.warnings.length;
    });
    this.send();
    this.host.post({ type: 'acceptConflicts', conflicts: plain.map(({ path, key }) => ({ path, key })) }, this.webview);
  }

  /**
   * Sends the tab who last changed the lines of a conflict in one version of its file: asked of the engine the first
   * time, with one `git blame`, and kept until the file is read with another text.
   */
  async lineBlame(ref: ConflictRef, version: BlameVersion): Promise<void> {
    await this.reading;
    const print = ref.key.slice(ref.key.indexOf(':') + 1);
    const text = this.plans.find((plan) => plan.path === ref.path)?.text;
    if (text === undefined) return;
    const id = `${ref.path}\0${print}\0${version}`;
    let kept = this.blames.get(id);
    if (kept?.text !== text) {
      // A read that fails says nothing of the lines, and is asked again the next time.
      const lines = reads.reviewLineBlame(this.repo, ref.path, print, version).catch(() => {
        if (this.blames.get(id)?.lines === lines) this.blames.delete(id);
        return null;
      });
      kept = { text, lines };
      this.blames.set(id, kept);
    }
    this.host.post({ type: 'lineBlame', conflict: ref, version, lines: await kept.lines }, this.webview);
  }

  /** Shows each file beside what the proposals accepted would make of it. */
  async preview(refs: ConflictRef[]): Promise<void> {
    await this.reading;
    const chosen = this.proposals(refs);
    const resources = this.plans
      .filter((plan) => chosen.has(plan.path))
      .map((plan) => {
        const onDisk = vscode.Uri.file(path.join(this.repo.root, plan.path));
        return [onDisk, onDisk, proposalUri(this.repo.root, plan.path, applyReplacements(plan.text, chosen.get(plan.path) ?? []))];
      });
    if (resources.length) await vscode.commands.executeCommand('vscode.changes', 'Conflicts resolved as accepted', resources);
  }

  /** Asks the language model about these conflicts, or about all the ones that have nothing proposed. */
  async ask(refs?: ConflictRef[]): Promise<void> {
    await this.reading;
    if (!this.host.settings().ai) {
      void vscode.window
        .showInformationMessage('Gitardo: resolving conflicts with AI is experimental, and it is switched off in the settings.', 'Open Settings')
        .then((choice) => choice && vscode.commands.executeCommand('workbench.action.openSettings', 'gitardo.conflicts.ai'));
      return;
    }
    if (!(await this.host.mayAsk())) return;
    this.report = null;
    for (const file of this.review().files) {
      for (const conflict of file.conflicts) {
        const wanted = refs ? refs.some((ref) => ref.path === file.path && ref.key === conflict.key) : !conflict.proposal;
        // What the rules resolve, they resolve without inventing a line, and what the user chose is theirs: the model is
        // not asked about either.
        if (!wanted || conflict.proposal?.source === 'rules' || conflict.proposal?.source === 'choice') continue;
        const print = conflict.key.slice(conflict.key.indexOf(':') + 1);
        const id = `${file.path}\0${print}`;
        if (this.queue.some((job) => `${job.path}\0${job.print}` === id) || this.asking.get(id)?.state === 'thinking') continue;
        // Asked again: the answer before gives way to the new one.
        answers.delete(this.repo.root, file.path, print);
        this.asking.set(id, { state: 'waiting' });
        this.queue.push({ path: file.path, print });
      }
    }
    this.cancel ??= new vscode.CancellationTokenSource();
    this.send();
    while (this.running < AT_ONCE && this.queue.length) void this.next(this.cancel.token);
  }

  /** Stops the questions under way, and drops the ones waiting. */
  stop(): void {
    this.cancel?.cancel();
    this.cancel?.dispose();
    this.cancel = undefined;
    for (const job of this.queue.splice(0)) this.asking.delete(`${job.path}\0${job.print}`);
    for (const [id, asking] of this.asking) if (asking.state !== 'failed') this.asking.delete(id);
    this.schedule();
  }

  /** Asks the next question waiting, and the ones after it. */
  private async next(token: vscode.CancellationToken): Promise<void> {
    const job = this.queue.shift();
    if (!job) return;
    this.running++;
    const id = `${job.path}\0${job.print}`;
    try {
      const plan = this.plans.find((each) => each.path === job.path);
      const conflict = plan?.conflicts.find((each) => fingerprint(plan.text, each) === job.print);
      if (!plan || !conflict) throw new Error('The conflict is no longer in the file.');
      const onText = (text: string) => {
        if (token.isCancellationRequested) return;
        this.asking.set(id, { state: 'thinking', text: partialResolution(text) });
        this.schedule();
      };
      const client = reads.client();
      this.asking.set(id, { state: 'thinking', text: '' });
      this.schedule();
      const answer = await askOnEngine(client, this.repo.root, plan, conflict, onText, token);
      if (token.isCancellationRequested) return;
      this.asking.delete(id);
      answers.set(this.repo.root, job.path, job.print, answer);
    } catch (error) {
      if (token.isCancellationRequested) this.asking.delete(id);
      else this.asking.set(id, { state: 'failed', error: errorText(error) });
    } finally {
      this.running--;
      this.schedule();
      if (!token.isCancellationRequested) void this.next(token);
    }
  }
}

// The question about one conflict, asked by the engine (`ai.ask-conflict`), which writes the question, reads the names
// of the sides itself, and reads and trims the answer. The review stays here.

/** The lines of a text without what ends them, one for each line break and one for what follows the last. */
const linesWithoutEnds = (text: string) => text.split(/(?<=\n)/).map((line) => line.replace(/\r?\n$/, ''));

/** The lines between two markers of a conflict, without what ends them. */
const sideLines = (text: string) => (text ? text.replace(/\r?\n$/, '').split(/\r?\n/) : []);

/** Asks the engine about one conflict of a file, and gives its answer as the review takes it. */
async function askOnEngine(
  client: EngineClient,
  repository: string,
  plan: ConflictPlan,
  conflict: ConflictPlan['conflicts'][number],
  onText: (text: string) => void,
  token: vscode.CancellationToken,
): Promise<ConflictAnswer> {
  const aborted = new AbortController();
  const listener = token.onCancellationRequested(() => aborted.abort());
  try {
    const asked = {
      start: conflict.from,
      end: conflict.to,
      current: sideLines(conflict.ours),
      incoming: sideLines(conflict.theirs),
      base: conflict.stretch ? sideLines(conflict.stretch.base) : null,
    };
    const answer = await client.askConflict(repository, { path: plan.path, lines: linesWithoutEnds(plan.text), conflict: asked }, onText, aborted.signal);
    if (answer.kind === 'failed') throw new Error(answer.message);
    const text = answer.lines.length ? `${answer.lines.join('\n')}\n` : '';
    return { text, reason: answer.reason, confidence: answer.confidence, model: answer.model };
  } finally {
    listener.dispose();
  }
}

/** Resolving conflicts without choosing a side is experimental: nothing of it is offered, or run, until it is switched on. */
export function autoResolve(): boolean {
  return vscode.workspace.getConfiguration('gitardo').get<boolean>('conflicts.autoResolve') === true;
}

/** Asking a language model how to resolve conflicts is experimental too, with a setting of its own. */
export function resolveWithAI(): boolean {
  return vscode.workspace.getConfiguration('gitardo').get<boolean>('conflicts.ai') === true;
}

/** The tab of the review, one at a time, opened on the repository a group of views shows. */
export class ConflictReviews {
  /** The tab where what is proposed for the conflicts is looked at before it is written. */
  tab?: ConflictReviewTab;

  constructor(private readonly host: Pick<ControllerHost, 'attach' | 'followers' | 'memento' | 'pin' | 'post' | 'requireState' | 'run'>) {}

  /**
   * Opens the tab where what is proposed for the conflicts is looked at, of these files or of all of them, or shows the
   * one open. With `ai` the language model is asked about the conflicts the rules leave.
   */
  async reviewConflicts(paths?: string[], ai = false, on = this.host.followers): Promise<void> {
    const repo = (await this.host.requireState(on)) && on.repo;
    if (!repo) return;
    if (!autoResolve() && !resolveWithAI()) {
      void vscode.window
        .showInformationMessage('Gitardo: resolving conflicts automatically is experimental, and it is switched off in the settings.', 'Open Settings')
        .then((choice) => choice && vscode.commands.executeCommand('workbench.action.openSettings', 'gitardo.conflicts'));
      return;
    }
    const wanted = paths?.filter((file) => typeof file === 'string');
    if (this.tab && samePath(this.tab.repo.root, repo.root)) this.tab.reveal(wanted);
    else {
      this.tab?.dispose();
      const host = {
        attach: (webview: vscode.Webview, kind: ViewKind, data: Record<string, string>) => this.host.attach(webview, kind, data),
        post: (message: ToViews, webview: vscode.Webview) => this.host.post(message, webview),
        write: (on: Repository, resolutions: FileResolutions[]) => this.writeResolutions(on, resolutions),
        settings: () => ({ rules: autoResolve(), ai: resolveWithAI() }),
        mayAsk: () =>
          mayAsk(vscode.workspace.getConfiguration('gitardo').get<boolean>('conflicts.aiHistory') === true, this.host.memento, (message, detail, button) =>
            vscode.window.showInformationMessage(message, { modal: true, detail }, button),
          ),
      };
      const tab: ConflictReviewTab = new ConflictReviewTab(host, repo, wanted, () => {
        this.host.pin(tab.webview, null);
        if (this.tab === tab) this.tab = undefined;
      });
      this.tab = tab;
      this.host.pin(tab.webview, repo);
      await tab.reload();
    }
    if (ai) await this.tab?.ask();
  }

  /** A key of the review (`review.keyboard`): the tab open is told, and does what it asks on the conflict in focus. */
  key(key: ReviewKey): void {
    if (this.tab) this.host.post({ type: 'reviewKey', key }, this.tab.webview);
  }

  /** Writes resolutions of conflicts, and says what is left: the engine's journal keeps how Undo puts the conflicts back. */
  private async writeResolutions(repo: Repository, resolutions: FileResolutions[]): Promise<boolean> {
    let written = false;
    const runs: EngineRun[] = [{ feature: 'review.write', target: { kind: 'resolutions', files: resolutions } }];
    await this.host.run(runs, repo, {}, () => (written = true));
    return written;
  }
}
