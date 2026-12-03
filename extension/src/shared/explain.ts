/**
 * Explain with AI (`explain.changes`, `explain.release-notes`, `explain.page`, milestone M57): the shapes of the
 * follow-up that opens the tab of an explanation and of `read/explain.ask` (protocol 1.20,
 * `rust/crates/protocol/src/explain.rs`), what the tab says was sent, and the Markdown of an answer read into the
 * blocks the tab draws, with no HTML of the model's ever put in the page.
 */

/** What is asked about the commits: what they do, or a draft of their release notes. */
export type ExplainAsks = 'changes' | 'releaseNotes';

/** The commits explained: some, each with its diff, or those the second commit has that the first has not. */
export type ExplainSubject =
  | { kind: 'commits'; commits: string[] }
  | { kind: 'range'; from: string; to: string; mode: 'sinceDiverged' | 'everything'; path?: string };

/** What the tab of an explanation is opened on, as the follow-up `explain` of the engine gives it. */
export interface ExplainTarget {
  /** **Commit 3f2a1c9**, **feature since main**. */
  title: string;
  asks: ExplainAsks;
  subject: ExplainSubject;
}

/** What was sent to the model with the question. */
export interface ExplainSent {
  commits: number;
  hasMoreCommits: boolean;
  diffCharacters: number;
  diffSent: number;
}

/** The answer of `read/explain.ask`. */
export type ExplainAnswer = { kind: 'answered'; markdown: string; model: string; sent: ExplainSent } | { kind: 'failed'; message: string };

/** What the tab shows: the answer as it comes, whole with what was sent, stopped, or why there is none. */
export type ExplainRead =
  | { kind: 'asking'; target: ExplainTarget; text: string }
  | { kind: 'answered'; target: ExplainTarget; markdown: string; model: string; sent: ExplainSent }
  | { kind: 'stopped'; target: ExplainTarget; text: string }
  | { kind: 'failed'; target: ExplainTarget; message: string };

/** The title of the tab. */
export const EXPLAIN_TAB = 'Explain with AI';

/** What the tab says when nothing came of an answer that was stopped. */
export const STOPPED = 'Stopped before the first words.';

/** Whether what is explained is one commit alone, which has no release notes to draft. */
export const isOneCommit = (subject: ExplainSubject) => subject.kind === 'commits' && subject.commits.length <= 1;

/** The same commits, asked the other question. */
export function otherQuestion(target: ExplainTarget): ExplainTarget {
  return { ...target, asks: target.asks === 'changes' ? 'releaseNotes' : 'changes' };
}

/** A count with a comma between thousands: `12,400`. */
const thousands = (count: number) => String(count).replace(/\B(?=(\d{3})+(?!\d))/g, ',');

/**
 * What was sent, in one line, as Gitardo Desktop says it with the language model of VS Code in place of the AI provider:
 * *Sent to the language model of VS Code: the messages of 3 commits and their diff, 12,400 characters.*
 */
export function sentWords(sent: ExplainSent): string {
  const count = thousands(sent.commits);
  const messages = sent.hasMoreCommits
    ? `the messages of the newest ${count} commits`
    : sent.commits === 1
      ? 'the message of 1 commit'
      : `the messages of ${count} commits`;
  const whose = sent.commits === 1 ? 'its' : 'their';
  const diff =
    sent.diffSent < sent.diffCharacters
      ? `the first ${thousands(sent.diffSent)} of the ${thousands(sent.diffCharacters)} characters of ${whose} diff.`
      : `${whose} diff, ${thousands(sent.diffCharacters)} characters.`;
  return `Sent to the language model of VS Code: ${messages} and ${diff}`;
}

/** What is under a whole answer: the model that wrote it, and that it can be wrong. */
export const writtenBy = (model: string) => `Written by ${model} from what was sent. It can be wrong: check it against the changes.`;

/** A run of text of an answer: plain, bold, in italics, code, or a link to an address of the web. */
export interface Span {
  text: string;
  bold?: boolean;
  italic?: boolean;
  code?: boolean;
  href?: string;
}

/** A block of an answer: a heading, a paragraph, a list or a block of code. */
export type Block =
  | { kind: 'heading'; level: number; spans: Span[] }
  | { kind: 'paragraph'; spans: Span[] }
  | { kind: 'list'; ordered: boolean; items: Span[][] }
  | { kind: 'code'; text: string };

/** The runs of a line: `code`, **bold**, *italics* and [links](https://…) to the web; anything else is text as it is. */
export function spansOf(line: string): Span[] {
  const spans: Span[] = [];
  const marks = /`([^`]+)`|\*\*([^*]+)\*\*|\*([^*\s][^*]*)\*|\[([^\]]+)\]\((https?:\/\/[^\s)]+)\)/g;
  let from = 0;
  for (const found of line.matchAll(marks)) {
    if (found.index > from) spans.push({ text: line.slice(from, found.index) });
    const [whole, code, bold, italic, label, href] = found;
    if (code !== undefined) spans.push({ text: code, code: true });
    else if (bold !== undefined) spans.push({ text: bold, bold: true });
    else if (italic !== undefined) spans.push({ text: italic, italic: true });
    else spans.push({ text: label, href });
    from = found.index + whole.length;
  }
  if (from < line.length) spans.push({ text: line.slice(from) });
  return spans;
}

/**
 * The blocks of the Markdown of an answer, as far as a model writes it for an explanation or for release notes:
 * headings, paragraphs, lists with `-`, `*` or numbers, whose lines indented go on with their item, and blocks of code
 * between fences. What it does not know stays text.
 */
export function markdownBlocks(markdown: string): Block[] {
  const blocks: Block[] = [];
  let code: string[] | null = null;
  for (const line of markdown.replace(/\r\n/g, '\n').split('\n')) {
    if (code) {
      if (line.trimStart().startsWith('```')) {
        blocks.push({ kind: 'code', text: code.join('\n') });
        code = null;
      } else code.push(line);
      continue;
    }
    const last = blocks[blocks.length - 1];
    const heading = /^(#{1,6})\s+(.*)$/.exec(line);
    const item = /^\s*(?:([-*+])|(\d+)[.)])\s+(.*)$/.exec(line);
    if (line.trimStart().startsWith('```')) code = [];
    else if (!line.trim()) blocks.push({ kind: 'paragraph', spans: [] });
    else if (heading) blocks.push({ kind: 'heading', level: heading[1].length, spans: spansOf(heading[2]) });
    else if (item) {
      const ordered = item[2] !== undefined;
      if (last?.kind === 'list' && last.ordered === ordered) last.items.push(spansOf(item[3]));
      else blocks.push({ kind: 'list', ordered, items: [spansOf(item[3])] });
    } else if (last?.kind === 'list' && /^\s+/.test(line)) last.items[last.items.length - 1].push({ text: ' ' }, ...spansOf(line.trim()));
    else if (last?.kind === 'paragraph' && last.spans.length) last.spans.push({ text: ' ' }, ...spansOf(line.trim()));
    else blocks.push({ kind: 'paragraph', spans: spansOf(line.trim()) });
  }
  // A fence the answer has not closed yet, while it comes, is code all the same.
  if (code) blocks.push({ kind: 'code', text: code.join('\n') });
  return blocks.filter((block) => block.kind !== 'paragraph' || block.spans.length > 0);
}
