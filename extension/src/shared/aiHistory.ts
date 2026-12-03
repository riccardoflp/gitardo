// What the language model is told of the commits of the lines of a conflict, said before the first question that
// carries it (`ai.history-notice`, D98): with `gitardo.conflicts.aiHistory` on, nothing is asked until the user read
// what is sent and answered **Send**, which is remembered for the workspace.

/** The key of the workspace state that says the user agreed. */
export const AI_HISTORY_AGREED = 'gitardo.aiHistoryAgreed';

/** The question, its detail and the button that agrees. */
export const HISTORY_NOTICE = 'Send the AI the commits of these lines?';
export const HISTORY_DETAIL =
  'With each question about a conflict, Gitardo also sends the language model the date and the summary, the first line of the message, of the commit that last changed each line of the two sides. No name and no e-mail address of an author is sent. The setting gitardo.conflicts.aiHistory turns this off.';
export const SEND = 'Send';

/** What is kept between runs, as VS Code's workspace state is. */
export interface Kept {
  get<T>(key: string): T | undefined;
  update(key: string, value: unknown): PromiseLike<void>;
}

/**
 * Whether the language model may be asked: at once with the setting off, or once it was agreed to; otherwise the user
 * is told what is sent, and only **Send** asks, and is remembered. Any other answer asks nothing and remembers nothing.
 */
export async function mayAsk(on: boolean, kept: Kept, tell: (message: string, detail: string, button: string) => PromiseLike<string | undefined>): Promise<boolean> {
  if (!on || kept.get<boolean>(AI_HISTORY_AGREED) === true) return true;
  if ((await tell(HISTORY_NOTICE, HISTORY_DETAIL, SEND)) !== SEND) return false;
  await kept.update(AI_HISTORY_AGREED, true);
  return true;
}
