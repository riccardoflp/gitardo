/**
 * What is said before the first question to the language model that carries the commits of the lines of a conflict
 * (`ai.history-notice`, D98): the unit tests of `src/shared/aiHistory.ts`, and the setting the engine is sent.
 */
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { contributedKeys, engineSettings } from '../src/engine/settings';
import { AI_HISTORY_AGREED, HISTORY_DETAIL, HISTORY_NOTICE, mayAsk, SEND } from '../src/shared/aiHistory';

/** A workspace state in memory. */
function kept(start: Record<string, unknown> = {}) {
  const values = new Map(Object.entries(start));
  return {
    values,
    get: <T>(key: string) => values.get(key) as T | undefined,
    update: async (key: string, value: unknown) => void values.set(key, value),
  };
}

describe('What is sent of the commits, said before the first time', () => {
  it('tells what is sent before the first question, and asks nothing until the answer is Send', async () => {
    const state = kept();
    const told: string[][] = [];
    const cancel = async (...words: string[]) => void told.push(words);
    expect(await mayAsk(true, state, cancel)).toBe(false);
    expect(told).toEqual([[HISTORY_NOTICE, HISTORY_DETAIL, SEND]]);
    expect(HISTORY_NOTICE).toBe('Send the AI the commits of these lines?');
    expect(HISTORY_DETAIL).toContain('the date and the summary, the first line of the message, of the commit that last changed each line of the two sides');
    expect(HISTORY_DETAIL).toContain('No name and no e-mail address of an author is sent.');
    expect(state.values.has(AI_HISTORY_AGREED)).toBe(false);
    // Asked again, it is told again.
    expect(await mayAsk(true, state, cancel)).toBe(false);
    expect(told).toHaveLength(2);
  });

  it('remembers Send for the workspace, and does not tell again', async () => {
    const state = kept();
    let told = 0;
    const send = async () => {
      told++;
      return SEND;
    };
    expect(await mayAsk(true, state, send)).toBe(true);
    expect(state.values.get(AI_HISTORY_AGREED)).toBe(true);
    expect(await mayAsk(true, state, send)).toBe(true);
    expect(told).toBe(1);
  });

  it('tells nothing with gitardo.conflicts.aiHistory off', async () => {
    const never = async () => {
      throw new Error('nothing is told');
    };
    expect(await mayAsk(false, kept(), never)).toBe(true);
  });

  it('has gitardo.conflicts.aiHistory off by default, with a description that says what is sent, and sends it to the engine under the same name', () => {
    const json = JSON.parse(readFileSync(new URL('../package.json', import.meta.url), 'utf8')) as {
      contributes: { configuration: { title: string; properties?: Record<string, { default?: unknown; markdownDescription?: string }> }[] };
    };
    const categories = json.contributes.configuration;
    const setting = categories.flatMap((category) => Object.entries(category.properties ?? {})).find(([key]) => key === 'gitardo.conflicts.aiHistory')?.[1];
    expect(setting?.default).toBe(false);
    expect(setting?.markdownDescription).toContain('the date and the summary, the first line of the message, of the commit that last changed each line of the two sides');
    expect(setting?.markdownDescription).toContain('No name and no e-mail address of an author is sent');
    expect(contributedKeys(categories)).toContain('conflicts.aiHistory');
    expect(engineSettings({ 'conflicts.aiHistory': true }, new Set(), {}, 0)['conflicts.aiHistory']).toBe(true);
  });
});
