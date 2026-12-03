import type { ConflictRef, ReviewFile } from './resolution';

/** Another conflict of the review that is the same as one: where it is, and the line of its first marker. */
export interface SameConflict extends ConflictRef {
  line: number;
}

/** A conflict of the review in one word: its file and its key. */
export const conflictId = (path: string, key: string) => `${path}\0${key}`;

/** The fingerprint of a conflict of the review, which its key ends with, after its place in the file. */
export const fingerprintOf = (key: string) => key.slice(key.indexOf(':') + 1);

/**
 * Which conflicts of the review are the same conflict as another (`review.same`): those with the same fingerprint, in
 * one file or in several. For each conflict that is the same as others, by its `conflictId`, the others in the order
 * of the page; a conflict that comes once is not there.
 */
export function sameConflicts(files: Pick<ReviewFile, 'path' | 'conflicts'>[]): Map<string, SameConflict[]> {
  const byPrint = new Map<string, SameConflict[]>();
  for (const file of files) {
    for (const conflict of file.conflicts) {
      const print = fingerprintOf(conflict.key);
      byPrint.set(print, [...(byPrint.get(print) ?? []), { path: file.path, key: conflict.key, line: conflict.line }]);
    }
  }
  const same = new Map<string, SameConflict[]>();
  for (const group of byPrint.values()) {
    if (group.length < 2) continue;
    for (const each of group) same.set(conflictId(each.path, each.key), group.filter((other) => other !== each));
  }
  return same;
}

/** Where the conflicts that are the same as one of a file are: *In this file at line 40; in src/b.rs at line 12*. */
export function samePlaces(path: string, same: SameConflict[]): string {
  const said = same.map((other) => `in ${other.path === path ? 'this file' : other.path} at line ${other.line}`).join('; ');
  return said.charAt(0).toUpperCase() + said.slice(1);
}
