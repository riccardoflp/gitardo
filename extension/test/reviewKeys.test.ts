/**
 * The keys of the review of the resolutions (`review.keyboard`): where `F7` and `Shift+F7` go, what each key does on
 * the conflict in focus, and the commands and keys `package.json` binds them to.
 */

import * as fs from 'node:fs';
import * as path from 'node:path';
import { describe, expect, it } from 'vitest';
import { REVIEW_KEYS, reviewKey, stepFocus, type FocusedConflict, type ReviewPage } from '../src/shared/reviewKeys';

/** A conflict in focus the rules propose for, open, not accepted, the same as no other. */
const proposed: FocusedConflict = { source: 'rules', shape: 'mixed', accepted: false, folded: false, warned: false, thinking: false, same: 0, sameLeft: false };
/** A conflict in focus with nothing proposed. */
const unproposed: FocusedConflict = { ...proposed, source: null, shape: null };
/** A tab where nothing runs, the language model may be asked, and nothing is accepted. */
const page: ReviewPage = { busy: false, ai: true, accepted: 0 };

describe('the keys of the review', () => {
  it('review.keyboard: stepFocus goes round the conflicts shown, from none to the first or the last', () => {
    const order = ['a', 'b', 'c'];
    expect(stepFocus(order, null, 'next')).toBe('a');
    expect(stepFocus(order, null, 'previous')).toBe('c');
    expect(stepFocus(order, 'a', 'next')).toBe('b');
    expect(stepFocus(order, 'c', 'next')).toBe('a');
    expect(stepFocus(order, 'a', 'previous')).toBe('c');
    expect(stepFocus(order, 'gone', 'next')).toBe('a');
    expect(stepFocus([], null, 'next')).toBeNull();
  });

  it('review.keyboard: reviewKey accepts and takes back, and has nothing to accept with nothing proposed', () => {
    expect(reviewKey('accept', proposed, page)).toEqual({ does: 'accept', on: true });
    expect(reviewKey('accept', { ...proposed, accepted: true }, page)).toEqual({ does: 'accept', on: false });
    expect(reviewKey('accept', unproposed, page)).toBeNull();
    expect(reviewKey('accept', proposed, { ...page, busy: true })).toBeNull();
    expect(reviewKey('accept', null, page)).toBeNull();
  });

  it('review.keyboard: reviewKey accepts those that are the same only where the button is offered', () => {
    const twice = { ...proposed, same: 1, sameLeft: true };
    expect(reviewKey('acceptSame', twice, page)).toEqual({ does: 'acceptSame' });
    expect(reviewKey('acceptSame', proposed, page)).toBeNull();
    expect(reviewKey('acceptSame', { ...twice, sameLeft: false }, page)).toBeNull();
    expect(reviewKey('acceptSame', { ...twice, warned: true }, page)).toBeNull();
    expect(reviewKey('acceptSame', { ...unproposed, same: 1, sameLeft: true }, page)).toBeNull();
  });

  it('review.keyboard: reviewKey takes a side, but the one the proposal already takes', () => {
    expect(reviewKey('current', unproposed, page)).toEqual({ does: 'choose', choice: 'current' });
    expect(reviewKey('incoming', proposed, page)).toEqual({ does: 'choose', choice: 'incoming' });
    expect(reviewKey('current', { ...proposed, shape: 'current' }, page)).toBeNull();
    expect(reviewKey('incoming', { ...proposed, shape: 'current' }, page)).toEqual({ does: 'choose', choice: 'incoming' });
    expect(reviewKey('current', { ...unproposed, thinking: true }, page)).toBeNull();
  });

  it('review.keyboard: reviewKey asks the AI about nothing proposed or its own proposal, with the setting on', () => {
    expect(reviewKey('ask', unproposed, page)).toEqual({ does: 'ask' });
    expect(reviewKey('ask', { ...proposed, source: 'ai' }, page)).toEqual({ does: 'ask' });
    expect(reviewKey('ask', proposed, page)).toBeNull();
    expect(reviewKey('ask', { ...proposed, source: 'choice' }, page)).toBeNull();
    expect(reviewKey('ask', unproposed, { ...page, ai: false })).toBeNull();
    expect(reviewKey('ask', { ...unproposed, thinking: true }, page)).toBeNull();
  });

  it('review.keyboard: reviewKey resolves by hand, folds and unfolds, and writes only what is accepted', () => {
    expect(reviewKey('byHand', unproposed, page)).toEqual({ does: 'byHand' });
    expect(reviewKey('fold', proposed, page)).toEqual({ does: 'fold', folded: true });
    expect(reviewKey('fold', { ...proposed, folded: true }, page)).toEqual({ does: 'fold', folded: false });
    expect(reviewKey('fold', null, page)).toBeNull();
    expect(reviewKey('write', null, page)).toBeNull();
    expect(reviewKey('write', null, { ...page, accepted: 2 })).toEqual({ does: 'write' });
    expect(reviewKey('write', proposed, { ...page, accepted: 2, busy: true })).toBeNull();
  });

  it('review.keyboard: each command has its key in package.json while the tab of the review is the active one', () => {
    const manifest = JSON.parse(fs.readFileSync(path.resolve(__dirname, '..', 'package.json'), 'utf8')) as {
      contributes: { commands: { command: string }[]; keybindings: { command: string; key: string; mac?: string; when: string }[]; menus: { commandPalette: { command: string; when: string }[] } };
    };
    const when = 'activeWebviewPanelId == gitardo.conflicts';
    const keys = REVIEW_KEYS.map(({ command }) => {
      const bound = manifest.contributes.keybindings.filter((each) => each.command === command);
      expect(bound.map((each) => each.when)).toEqual([when]);
      expect(manifest.contributes.commands.some((each) => each.command === command)).toBe(true);
      expect(manifest.contributes.menus.commandPalette.find((each) => each.command === command)?.when).toBe(when);
      return [bound[0].key, bound[0].mac];
    });
    expect(keys).toEqual([
      ['f7', undefined],
      ['shift+f7', undefined],
      ['alt+a', 'ctrl+alt+a'],
      ['shift+alt+a', 'ctrl+shift+alt+a'],
      ['alt+c', 'ctrl+alt+c'],
      ['alt+i', 'ctrl+alt+i'],
      ['alt+q', 'ctrl+alt+q'],
      ['alt+m', 'ctrl+alt+m'],
      ['alt+l', 'ctrl+alt+l'],
      ['alt+w', 'ctrl+alt+w'],
    ]);
    // No other key of Gitardo is bound to the same key in the same place.
    const all = manifest.contributes.keybindings.map((each) => `${each.key} ${each.when}`);
    expect(new Set(all).size).toBe(all.length);
  });
});
