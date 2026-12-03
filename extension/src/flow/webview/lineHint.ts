import * as monaco from 'monaco-editor/esm/vs/editor/editor.api.js';
import { type BlameVersion, hintWords, runBlameOf, runHas, type RunLines } from '../../shared/lineBlame';
import '../../webview/lineHint.css';

// The hint of a line of a side or of the base in the Flow Merge (`merge-view.line-blame`): who last changed the line,
// in the words of the hint of the review of the conflicts, with a link that shows the commit in the graph. It opens
// once the pointer rests on the line, and stays while the pointer is on the line or on the hint. The result has none,
// and nothing is drawn beside the lines.

type Editor = monaco.editor.IStandaloneCodeEditor;

/** How long the pointer rests on a line before its hint opens, in milliseconds, as in the review. */
const REST = 400;
/** How long the hint stays once the pointer left the line, for it to reach the hint. */
const LEAVE = 150;

/** What the page asks of the extension for its hints. */
export interface HintHost {
  /** Who last changed the lines of a version around a line, from 1. */
  ask(version: BlameVersion, line: number): void;
  /** Show a commit in the graph. */
  reveal(hash: string): void;
}

/** The line the pointer is on, or the hint is open on. */
interface At {
  version: BlameVersion;
  line: number;
}

const sameLine = (one: At | null, other: At | null) => one?.version === other?.version && one?.line === other?.line;

/** The hints of the lines of the panes of the sides and of the base. */
export class LineHints {
  /** The runs of lines the engine answered, by version. */
  private readonly answers = new Map<BlameVersion, RunLines[]>();
  /** The versions asked about and not answered yet. */
  private readonly asked = new Set<BlameVersion>();
  private readonly element = document.createElement('div');
  private pointed: At | null = null;
  private open: At | null = null;
  private timer: ReturnType<typeof setTimeout> | undefined;

  constructor(
    private readonly panes: Record<BlameVersion, Editor>,
    private readonly host: HintHost,
  ) {
    this.element.className = 'line-hint';
    this.element.setAttribute('role', 'tooltip');
    this.element.hidden = true;
    this.element.addEventListener('mouseenter', () => clearTimeout(this.timer));
    this.element.addEventListener('mouseleave', () => this.close(LEAVE));
    document.body.appendChild(this.element);
    for (const version of Object.keys(panes) as BlameVersion[]) {
      const editor = panes[version];
      editor.onMouseMove((event) => this.moved(lineOf(event.target) === null ? null : { version, line: lineOf(event.target) as number }));
      editor.onMouseLeave(() => this.moved(null));
      // The line is no longer where the hint is.
      editor.onDidScrollChange(() => this.close());
    }
  }

  /** The versions of the file changed: what was answered of them is forgotten. */
  forget(): void {
    this.answers.clear();
    this.close();
  }

  /** The engine answered the lines of a version around a line; null when it could not, which is asked again. */
  answered(version: BlameVersion, lines: RunLines | null): void {
    this.asked.delete(version);
    if (lines && lines.lines.length > 0) this.answers.set(version, [...(this.answers.get(version) ?? []), lines]);
    // The pointer went on to a line of another run meanwhile.
    if (lines && this.open?.version === version && !this.has(this.open)) this.ask(this.open);
    this.render();
  }

  private has(at: At): boolean {
    return (this.answers.get(at.version) ?? []).some((run) => runHas(run, at.line));
  }

  private ask(at: At): void {
    if (this.has(at) || this.asked.has(at.version)) return;
    this.asked.add(at.version);
    this.host.ask(at.version, at.line);
  }

  /** The pointer is on a line, or on none: its hint opens once it rested there, and the one open closes. */
  private moved(at: At | null): void {
    if (sameLine(at, this.pointed)) return;
    this.pointed = at;
    clearTimeout(this.timer);
    if (!at) return this.close(LEAVE);
    this.timer = setTimeout(() => {
      this.open = at;
      this.ask(at);
      this.render();
    }, REST);
  }

  /** Closes the hint, at once or once the pointer had the time to reach it. */
  private close(after = 0): void {
    clearTimeout(this.timer);
    this.timer = setTimeout(() => {
      this.open = null;
      this.render();
    }, after);
  }

  /** Draws the hint under its line, or over it when there is no room under; nothing while its line has no blame. */
  private render(): void {
    const at = this.open;
    const editor = at && this.panes[at.version];
    const text = at && editor?.getModel()?.getLineContent(Math.min(at.line, editor.getModel()?.getLineCount() ?? 1));
    const words = at && typeof text === 'string' ? hintWords(null, runBlameOf(at.line, text, this.answers.get(at.version) ?? [])) : null;
    const place = at && editor ? placeOf(editor, at.line) : null;
    if (!words?.said || !place) {
      this.element.hidden = true;
      return;
    }
    const row = (className: string, said: string | null) => {
      const element = document.createElement('div');
      element.className = className;
      element.textContent = said;
      return element;
    };
    const link = document.createElement('button');
    link.className = 'link';
    link.textContent = words.link;
    link.addEventListener('click', () => {
      this.host.reveal(words.hash ?? '');
      this.close();
    });
    this.element.replaceChildren(row('said', words.said), row('dated', words.dated), link);
    this.element.hidden = false;
    const box = this.element.getBoundingClientRect();
    const under = place.bottom + box.height <= window.innerHeight;
    this.element.style.left = `${Math.max(4, Math.min(place.left, window.innerWidth - box.width - 4))}px`;
    this.element.style.top = `${under ? place.bottom : Math.max(4, place.top - box.height)}px`;
  }
}

/** The line of the text the pointer is on, from 1; null over the margin, a filler between lines or the room under the last line. */
function lineOf(target: monaco.editor.IMouseTarget): number | null {
  const { CONTENT_TEXT, CONTENT_EMPTY } = monaco.editor.MouseTargetType;
  if (target.type !== CONTENT_TEXT && target.type !== CONTENT_EMPTY) return null;
  if (target.type === CONTENT_EMPTY && target.detail.isAfterLines) return null;
  return target.position?.lineNumber ?? null;
}

/** Where a line of a pane is in the window; null when it is out of sight. */
function placeOf(editor: Editor, line: number): { left: number; top: number; bottom: number } | null {
  const at = editor.getScrolledVisiblePosition({ lineNumber: line, column: 1 });
  const box = editor.getDomNode()?.getBoundingClientRect();
  if (!at || !box) return null;
  return { left: box.left + editor.getLayoutInfo().contentLeft, top: box.top + at.top, bottom: box.top + at.top + at.height };
}
