//! `fixup.absorb-targets`: the one commit not pushed each staged change goes to, or why it stays staged.

use std::cmp::Reverse;
use std::collections::BTreeMap;

use crate::CommitId;
use crate::commit::Commit;

use super::{StagedChange, StagedContent, StagedLines, WholeFile};

/// Where the staged changes go: the commits that get a fixup, oldest first, and what stays staged.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Absorption {
    /// The commits that get a fixup, oldest first, each with its changes.
    pub targets: Vec<AbsorbTarget>,
    /// What stays staged, in the order of the files and of their lines, each with its reason.
    pub staying: Vec<Staying>,
}

/// A commit not pushed and the staged changes that go to it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AbsorbTarget {
    /// The commit.
    pub commit: Commit,
    /// Its changes, in the order of the files and of their lines.
    pub changes: Vec<ChangePlace>,
}

/// A change, by the place of its file among the staged files and its own place among the changes of the file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct ChangePlace {
    /// The place of the file among the staged files, from 0.
    pub file: usize,
    /// The place of the change among those of the file, from 0.
    pub change: usize,
}

/// A change, or a whole file, that stays staged.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Staying {
    /// The place of the file among the staged files, from 0.
    pub file: usize,
    /// The place of the change among those of the file; none for a file that stays whole.
    pub change: Option<usize>,
    /// Why it stays.
    pub reason: StayReason,
}

/// Why a staged change has no one commit to go to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum StayReason {
    /// Its lines were last changed by two commits or more.
    SeveralCommits,
    /// Its lines were last changed by a commit that is pushed, or that is before a merge.
    NotInLine,
    /// A commit not pushed made after its own changed a line right beside it.
    BesideLater,
    /// It has no line beside it, or no blame, to go by.
    NoLineBeside,
    /// The file is new.
    NewFile,
    /// The file is deleted.
    DeletedFile,
    /// The file is binary.
    BinaryFile,
    /// The file is staged for something other than a change of lines.
    NotLines,
}

impl StayReason {
    /// The reason in words, as the question of the absorb says it after what stays.
    #[must_use]
    pub fn words(self) -> &'static str {
        match self {
            StayReason::SeveralCommits => "its lines are of several commits",
            StayReason::NotInLine => "its lines are of a commit that is pushed, or before a merge",
            StayReason::BesideLater => "a later commit changed a line beside it",
            StayReason::NoLineBeside => "it has no line beside it to go by",
            StayReason::NewFile => "a new file",
            StayReason::DeletedFile => "a deleted file",
            StayReason::BinaryFile => "a binary file",
            StayReason::NotLines => "not a change of lines",
        }
    }
}

/// For each staged change, the one commit of the line of commits not pushed that last changed its lines, or why it
/// has none. A change that removes lines goes to the commit of those lines, when they are all of one commit of the
/// line and no later commit of the line changed a line right beside them; a change that only adds lines goes by the
/// line before it and the line after it, when no two commits of the line have them. A file staged whole stays.
///
/// Feature: fixup.absorb-targets
#[must_use]
pub fn absorb_targets(staged: &StagedLines) -> Absorption {
    let mut by_age: BTreeMap<Reverse<usize>, Vec<ChangePlace>> = BTreeMap::new();
    let mut staying = Vec::new();
    for (file, staged_file) in staged.files.iter().enumerate() {
        let changes = match &staged_file.content {
            StagedContent::Lines(lines) => &lines.changes,
            StagedContent::Whole(whole) => {
                let reason = whole_reason(*whole);
                staying.push(Staying {
                    file,
                    change: None,
                    reason,
                });
                continue;
            }
        };
        for (change, staged_change) in changes.iter().enumerate() {
            match place_in_line(staged_change, &staged.line) {
                Ok(place) => by_age
                    .entry(Reverse(place))
                    .or_default()
                    .push(ChangePlace { file, change }),
                Err(reason) => staying.push(Staying {
                    file,
                    change: Some(change),
                    reason,
                }),
            }
        }
    }
    let targets = by_age
        .into_iter()
        .filter_map(|(Reverse(place), changes)| {
            let commit = staged.line.get(place)?.clone();
            Some(AbsorbTarget { commit, changes })
        })
        .collect();
    Absorption { targets, staying }
}

/// Why a file staged whole stays.
fn whole_reason(whole: WholeFile) -> StayReason {
    match whole {
        WholeFile::Added => StayReason::NewFile,
        WholeFile::Deleted => StayReason::DeletedFile,
        WholeFile::Binary => StayReason::BinaryFile,
        WholeFile::Other => StayReason::NotLines,
    }
}

/// The place in the line, from 0 for the newest, of the commit a change goes to; or why it stays.
fn place_in_line(change: &StagedChange, line: &[Commit]) -> Result<usize, StayReason> {
    let place_of = |commit: &CommitId| line.iter().position(|of_line| &of_line.id == commit);
    let beside = [&change.blame.before, &change.blame.after];
    if change.place.old_count == 0 {
        if beside.iter().all(|commit| commit.is_none()) {
            return Err(StayReason::NoLineBeside);
        }
        let mut places: Vec<usize> = beside.into_iter().flatten().filter_map(place_of).collect();
        places.dedup();
        return match places.as_slice() {
            [] => Err(StayReason::NotInLine),
            [place] => Ok(*place),
            _ => Err(StayReason::SeveralCommits),
        };
    }
    let place = match change.blame.removed.as_slice() {
        [] => return Err(StayReason::NoLineBeside),
        [commit] => place_of(commit).ok_or(StayReason::NotInLine)?,
        _ => return Err(StayReason::SeveralCommits),
    };
    // A smaller place is a newer commit: the rebase would bring the fixup under a commit that changed the line beside.
    let has_later_beside = beside
        .into_iter()
        .flatten()
        .filter_map(place_of)
        .any(|other| other < place);
    if has_later_beside {
        return Err(StayReason::BesideLater);
    }
    Ok(place)
}

#[cfg(test)]
#[allow(non_snake_case, reason = "tests are named <feature>__<what they check>")]
mod tests;
