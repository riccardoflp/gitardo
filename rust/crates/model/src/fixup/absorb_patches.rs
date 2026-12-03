//! `fixup.absorb-patches`: the changes of each commit as a patch, each patch made to apply after the ones before it.

use std::collections::BTreeSet;

use super::{Absorption, ChangePlace, LineChanges, StagedChange, StagedContent, StagedLines};

/// One patch for each target of an absorb, in their order, as `git apply --cached --unidiff-zero` takes it. The
/// patches are applied one after another onto an index that is `HEAD`: the place of a change in the old file is where
/// git gave it, moved by what the changes of the patches before it, above it in the file, added or removed; its place
/// in the new file is where git gave it, less what the changes above it that are not applied yet add or remove. The
/// bytes of the lines are as git printed them.
///
/// Feature: fixup.absorb-patches
#[must_use]
pub fn absorb_patches(staged: &StagedLines, absorption: &Absorption) -> Vec<Vec<u8>> {
    let mut applied: BTreeSet<ChangePlace> = BTreeSet::new();
    let mut patches = Vec::new();
    for target in &absorption.targets {
        let mut now = applied.clone();
        now.extend(target.changes.iter().copied());
        let mut patch = Vec::new();
        let mut headed = None;
        for place in &target.changes {
            let Some((lines, change)) = change_at(staged, *place) else {
                continue;
            };
            if headed != Some(place.file) {
                patch.extend_from_slice(&lines.head);
                headed = Some(place.file);
            }
            let moved = Moved {
                before: sum_above(lines, *place, |other| applied.contains(&other)),
                waiting: sum_above(lines, *place, |other| !now.contains(&other)),
            };
            patch.extend(change_header(change, moved).into_bytes());
            patch.extend_from_slice(&change.lines);
        }
        applied = now;
        patches.push(patch);
    }
    patches
}

/// What the changes above a change in its file add, less what they remove.
#[derive(Debug, Clone, Copy)]
struct Moved {
    /// Those the patches before applied already.
    before: i64,
    /// Those not applied yet, once this patch is.
    waiting: i64,
}

/// The lines of a file and one of its changes, by its place.
fn change_at(staged: &StagedLines, place: ChangePlace) -> Option<(&LineChanges, &StagedChange)> {
    match &staged.files.get(place.file)?.content {
        StagedContent::Lines(lines) => Some((lines, lines.changes.get(place.change)?)),
        StagedContent::Whole(_) => None,
    }
}

/// What the changes of a file above one of them add, less what they remove, counting only those wanted.
fn sum_above(lines: &LineChanges, place: ChangePlace, is_wanted: impl Fn(ChangePlace) -> bool) -> i64 {
    lines
        .changes
        .iter()
        .enumerate()
        .take(place.change)
        .filter(|(change, _)| {
            is_wanted(ChangePlace {
                file: place.file,
                change: *change,
            })
        })
        .map(|(_, above)| count(above.place.new_count) - count(above.place.old_count))
        .sum()
}

/// A count of lines as a number that can be taken away from.
fn count(lines: usize) -> i64 {
    i64::try_from(lines).unwrap_or(i64::MAX)
}

/// The `@@` line of a change at its place among what is applied.
fn change_header(change: &StagedChange, moved: Moved) -> String {
    let place = change.place;
    let old_start = (count(place.old_start) + moved.before).max(0);
    let new_start = (count(place.new_start) - moved.waiting).max(0);
    format!(
        "@@ -{old_start},{} +{new_start},{} @@\n",
        place.old_count, place.new_count
    )
}

#[cfg(test)]
#[allow(non_snake_case, reason = "tests are named <feature>__<what they check>")]
mod tests;
