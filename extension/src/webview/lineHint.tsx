import { useEffect, useLayoutEffect, useRef, useState, useSyncExternalStore, type CSSProperties } from 'react';
import { blameOf, hintWords, versionOf, type ShownConflict, type ShownLine, type VersionLines } from '../shared/lineBlame';
import type { ConflictRef } from '../shared/resolution';
import { onMessage, post } from './vscode';
import './lineHint.css';

// The hint of a line of a conflict (`review.line-blame`): what the line says first, where it comes from or which side
// took it out, and under it who last changed it, with a link that shows the commit in the graph. It opens once the
// pointer rests on the line, in place of the tooltip the line had, and stays while the pointer is on the line or on
// the hint. Nothing is drawn beside the lines.

/** How long the pointer rests on a line before its hint opens, in milliseconds. */
export const REST = 400;
/** How long the hint stays once the pointer left the line, for it to reach the hint. */
const LEAVE = 150;

/** What tells the blame of a line: its conflict, and which of its lines it is. */
export interface LineOfConflict {
  ref: ConflictRef;
  conflict: ShownConflict;
  line: ShownLine;
}

/** The hint of a line: what it says first, and what tells its blame when a commit may have the line. */
export interface HintOf {
  first: string | null;
  blame?: LineOfConflict;
}

/** The hint open: its line, the text of the line, and where the line is in the window. */
interface Open {
  hint: HintOf;
  text: string;
  place: { left: number; top: number; bottom: number };
}

const idOf = (ref: ConflictRef, version: string) => `${ref.path}\0${ref.key}\0${version}`;

/** The hint open on the page, and what the engine answered of the lines of each conflict and version. */
const store = {
  open: null as Open | null,
  /** The answers, by conflict and version; null for one the engine could not give. */
  answers: new Map<string, VersionLines | null>(),
  /** What was asked and is not answered yet. */
  asked: new Set<string>(),
  listeners: new Set<() => void>(),
  version: 0,
  timer: undefined as ReturnType<typeof setTimeout> | undefined,
  changed() {
    this.version++;
    for (const listener of this.listeners) listener();
  },
};

/** Opens the hint of a line, and asks who last changed the lines of its conflict the first time one of them is rested on. */
function open(hint: HintOf, text: string, element: HTMLElement): void {
  const box = element.getBoundingClientRect();
  store.open = { hint, text, place: { left: box.left, top: box.top, bottom: box.bottom } };
  const version = hint.blame && versionOf(hint.blame.line, hint.blame.conflict);
  if (hint.blame && version) {
    const id = idOf(hint.blame.ref, version);
    if (!store.answers.has(id) && !store.asked.has(id)) {
      store.asked.add(id);
      post({ type: 'getLineBlame', conflict: hint.blame.ref, version });
    }
  }
  store.changed();
}

/** Closes the hint, at once or once the pointer had the time to reach it. */
function close(after = 0): void {
  clearTimeout(store.timer);
  store.timer = setTimeout(() => {
    if (!store.open) return;
    store.open = null;
    store.changed();
  }, after);
}

/** What a line with a hint does when the pointer comes onto it and leaves it. */
export function hintHandlers(hint: HintOf | undefined, text: string) {
  if (!hint || (hint.first === null && !hint.blame)) return {};
  return {
    onMouseEnter: (event: { currentTarget: HTMLElement }) => {
      const element = event.currentTarget;
      clearTimeout(store.timer);
      store.timer = setTimeout(() => open(hint, text, element), REST);
    },
    onMouseLeave: () => close(LEAVE),
  };
}

/** The answers kept of the conflicts the page no longer has are forgotten. */
export function keepHintsOf(present: (ref: ConflictRef) => boolean): void {
  for (const id of [...store.answers.keys()]) {
    const [path, key] = id.split('\0');
    if (!present({ path, key })) store.answers.delete(id);
  }
}

/** The hint open on the page, drawn over it under its line; one for the whole review. */
export function LineHint() {
  const version = useSyncExternalStore(
    (listener) => {
      store.listeners.add(listener);
      return () => store.listeners.delete(listener);
    },
    () => store.version,
  );
  useEffect(
    () =>
      onMessage((message) => {
        if (message.type !== 'lineBlame') return;
        const id = idOf(message.conflict, message.version);
        store.asked.delete(id);
        // An answer the engine could not give is asked again the next time.
        if (message.lines) store.answers.set(id, message.lines);
        store.changed();
      }),
    [],
  );
  // The page scrolled, or its window changed size: the line is no longer where the hint is.
  useEffect(() => {
    const away = () => store.open && close();
    window.addEventListener('scroll', away, true);
    window.addEventListener('resize', away);
    return () => {
      window.removeEventListener('scroll', away, true);
      window.removeEventListener('resize', away);
    };
  }, []);
  const element = useRef<HTMLDivElement>(null);
  const [style, setStyle] = useState<CSSProperties>({});
  const shown = store.open;
  const blame = shown?.hint.blame;
  const asked = blame && versionOf(blame.line, blame.conflict);
  const answered = blame && asked ? store.answers.get(idOf(blame.ref, asked)) : null;
  const words = shown ? hintWords(shown.hint.first, blame ? blameOf(blame.line, shown.text, blame.conflict, answered) : null) : null;
  const says = !!words && (words.first !== null || words.said !== null);
  // Under its line, or over it when there is no room under; never past the right edge of the page.
  useLayoutEffect(() => {
    if (!shown || !says || !element.current) return;
    const box = element.current.getBoundingClientRect();
    const under = shown.place.bottom + box.height <= window.innerHeight;
    setStyle({ left: Math.max(4, Math.min(shown.place.left, window.innerWidth - box.width - 4)), top: under ? shown.place.bottom : Math.max(4, shown.place.top - box.height) });
  }, [version, says]);
  if (!shown || !words || !says) return null;
  return (
    <div className="line-hint" role="tooltip" ref={element} style={style} onMouseEnter={() => clearTimeout(store.timer)} onMouseLeave={() => close(LEAVE)}>
      {words.first !== null && <div className="first">{words.first}</div>}
      {words.said !== null && <div className="said">{words.said}</div>}
      {words.dated !== null && <div className="dated">{words.dated}</div>}
      {words.link !== null && words.hash !== null && (
        <button
          className="link"
          onClick={() => {
            post({ type: 'reveal', hash: words.hash ?? '' });
            close();
          }}
        >
          {words.link}
        </button>
      )}
    </div>
  );
}
