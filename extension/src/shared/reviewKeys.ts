import type { ProposalShape } from './proposalLines';
import type { Proposal } from './resolution';

/** What a key of the review asks (`review.keyboard`). */
export type ReviewKey = 'next' | 'previous' | 'accept' | 'acceptSame' | 'current' | 'incoming' | 'ask' | 'byHand' | 'fold' | 'write';

/** The keys of the review, each with the command of `package.json` its key is bound to. */
export const REVIEW_KEYS: { key: ReviewKey; command: string }[] = [
  { key: 'next', command: 'gitardo.review.nextConflict' },
  { key: 'previous', command: 'gitardo.review.previousConflict' },
  { key: 'accept', command: 'gitardo.review.accept' },
  { key: 'acceptSame', command: 'gitardo.review.acceptSame' },
  { key: 'current', command: 'gitardo.review.takeCurrent' },
  { key: 'incoming', command: 'gitardo.review.takeIncoming' },
  { key: 'ask', command: 'gitardo.review.askAI' },
  { key: 'byHand', command: 'gitardo.review.resolveByHand' },
  { key: 'fold', command: 'gitardo.review.fold' },
  { key: 'write', command: 'gitardo.review.write' },
];

/** The conflict in focus, as far as the keys need to know it: what its card shows and offers. */
export interface FocusedConflict {
  /** Where its proposal comes from, or null with nothing proposed. */
  source: Proposal['source'] | null;
  /** What its proposal does with the two sides, which is the choice its card does not offer. */
  shape: ProposalShape | null;
  accepted: boolean;
  folded: boolean;
  /** Whether its proposal has a warning. */
  warned: boolean;
  /** Whether the language model is asked about it now. */
  thinking: boolean;
  /** How many other conflicts are the same, and whether it or one of them is not accepted. */
  same: number;
  sameLeft: boolean;
}

/** What the tab of the review is doing and may do, whatever is in focus. */
export interface ReviewPage {
  /** Whether an operation runs. */
  busy: boolean;
  /** Whether the language model may be asked (`gitardo.conflicts.ai`). */
  ai: boolean;
  /** How many resolutions are accepted. */
  accepted: number;
}

/** What a key does in the tab of the review. */
export type KeyDoes =
  | { does: 'accept'; on: boolean }
  | { does: 'acceptSame' }
  | { does: 'choose'; choice: 'current' | 'incoming' }
  | { does: 'ask' }
  | { does: 'byHand' }
  | { does: 'fold'; folded: boolean }
  | { does: 'write' };

/**
 * The conflict `F7` or `Shift+F7` goes to: the next or the previous of the conflicts shown, round past the ends; with
 * none in focus, or one no longer shown, the first or the last. Null when no conflict is shown.
 */
export function stepFocus(order: string[], focus: string | null, way: 'next' | 'previous'): string | null {
  if (!order.length) return null;
  const at = focus === null ? -1 : order.indexOf(focus);
  if (at < 0) return way === 'next' ? order[0] : order[order.length - 1];
  return order[(at + (way === 'next' ? 1 : order.length - 1)) % order.length];
}

/**
 * What a key does on the conflict in focus: what the button of its card does, and nothing, null, while that button is
 * not offered or no conflict is in focus. **Write** asks no conflict.
 */
export function reviewKey(key: Exclude<ReviewKey, 'next' | 'previous'>, focus: FocusedConflict | null, page: ReviewPage): KeyDoes | null {
  if (key === 'write') return page.accepted > 0 && !page.busy ? { does: 'write' } : null;
  if (!focus) return null;
  const free = !page.busy && !focus.thinking;
  switch (key) {
    case 'accept':
      return focus.source && !page.busy ? { does: 'accept', on: !focus.accepted } : null;
    case 'acceptSame':
      return focus.source && focus.same > 0 && focus.sameLeft && !focus.warned && free ? { does: 'acceptSame' } : null;
    case 'current':
    case 'incoming':
      return free && focus.shape !== key ? { does: 'choose', choice: key } : null;
    case 'ask':
      return page.ai && (focus.source === null || focus.source === 'ai') && free ? { does: 'ask' } : null;
    case 'byHand':
      return { does: 'byHand' };
    case 'fold':
      return { does: 'fold', folded: !focus.folded };
  }
}
