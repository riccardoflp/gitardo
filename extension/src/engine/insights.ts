/**
 * The read of the **Insights** tab (`insights.read-numbers`, version 1.24 of the protocol): the engine counts what the
 * commits of a span changed as git prints them, sends the numbers so far in the notification `read/insights.numbers`,
 * and answers with the last ones. Aborting the signal sends `$/cancel`, which stops git.
 */
import type { NumbersAsked, Numbers } from '../shared/insights';
import type { EngineClient } from './client';
import type { Connection } from './connection';

/** The method of the read, and the notification of its numbers so far. */
export const INSIGHTS_READ = 'read/insights.read-numbers';
export const INSIGHTS_NUMBERS = 'read/insights.numbers';

/** Who takes the numbers so far of each read, by the id of its request, for each connection to an engine. */
const takers = new WeakMap<Connection, Map<number, (numbers: Numbers) => void>>();

/** The takers of a connection, which is told once to hand them the notifications. */
function takersOf(connection: Connection): Map<number, (numbers: Numbers) => void> {
  const known = takers.get(connection);
  if (known) return known;
  const made = new Map<number, (numbers: Numbers) => void>();
  takers.set(connection, made);
  connection.on(INSIGHTS_NUMBERS, (params) => {
    const { read, numbers } = params as { read: number; numbers: Numbers };
    made.get(read)?.(numbers);
  });
  return made;
}

/**
 * The numbers of a history over a span, those so far given to `onNumbers` while git prints. It ends once git does,
 * with the last ones; cancelled, it fails as any read cancelled does, and no numbers come after.
 */
export async function insightsNumbers(
  client: EngineClient,
  repository: string,
  asked: NumbersAsked,
  onNumbers: (numbers: Numbers) => void,
  signal?: AbortSignal,
): Promise<Numbers> {
  const connection = await client.ready();
  await client.ensureOpen(repository);
  const waiting = takersOf(connection);
  const { id, answer } = connection.send<Numbers>(INSIGHTS_READ, { ...asked, repository }, signal);
  waiting.set(id, onNumbers);
  try {
    return await answer;
  } finally {
    waiting.delete(id);
  }
}
