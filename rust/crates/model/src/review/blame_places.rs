//! Where a line of a conflict is in the commits (`review.blame-places`): which commit has each version of a file in
//! conflict, at which line of the file there the lines of a conflict start, and which of them a line shown is.

use super::file::{ReviewConflict, Which};
use super::lines::Origin;
use super::side_diff::SideRow;
use crate::CommitId;
use crate::state::Operation;

/// A version git keeps of a file in conflict.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Version {
    /// The current side's.
    Current,
    /// The incoming side's.
    Incoming,
    /// The base.
    Base,
}

impl Version {
    /// The version of a side.
    #[must_use]
    pub fn of(side: Which) -> Version {
        match side {
            Which::Current => Version::Current,
            Which::Incoming => Version::Incoming,
        }
    }
}

/// What was read of the commits of the operation that stopped.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct OperationCommits {
    /// The operation that stopped; none when the conflicts come from a stash applied.
    pub operation: Option<Operation>,
    /// In a merge, the merge bases of `HEAD` and `MERGE_HEAD` (`git merge-base --all`).
    pub merge_bases: Vec<CommitId>,
    /// How many parents the commit replayed, picked or reverted has.
    pub brought_in_parents: usize,
}

/// The lines of each version git kept of the file, without what ends them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Versions<'a> {
    /// The base, `:1:`.
    pub base: &'a [&'a str],
    /// The current side, `:2:`.
    pub current: &'a [&'a str],
    /// The incoming side, `:3:`.
    pub incoming: &'a [&'a str],
}

/// What the places of a conflict are found from.
#[derive(Clone, Copy, Debug)]
pub struct BlamePlacesInput<'a> {
    /// The commits of the operation that stopped.
    pub commits: &'a OperationCommits,
    /// The conflict.
    pub conflict: &'a ReviewConflict,
    /// The versions git kept of its file.
    pub versions: Versions<'a>,
}

/// Where the lines of a conflict are in the commit of one version.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlamePlace {
    /// The commit, as git is asked for it: `HEAD`, `MERGE_HEAD`, `REBASE_HEAD^`, or the hash of the merge base.
    pub revision: String,
    /// The line of the file in the commit, from 1, the first of the lines found is at.
    pub first_line: usize,
    /// Which of the lines of the conflict in that version ([`ReviewConflict::version_lines`]) the first found is,
    /// from 0.
    pub first_index: usize,
    /// How many lines were found, from that one on.
    pub count: usize,
}

impl BlamePlace {
    /// The line of the file in the commit, from 1, a line of the conflict in that version is at.
    #[must_use]
    pub fn line_of(&self, index: usize) -> Option<usize> {
        let within = index.checked_sub(self.first_index)?;
        (within < self.count).then_some(self.first_line + within)
    }

    /// The last line of the file in the commit, from 1, that is a line of the conflict.
    #[must_use]
    pub fn last_line(&self) -> usize {
        self.first_line + self.count.saturating_sub(1)
    }
}

/// Where the lines of a conflict are in the commits: for each version, none when it has no commit or its lines were
/// not found there.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct BlamePlaces {
    /// In the commit of the current side.
    pub current: Option<BlamePlace>,
    /// In the commit of the incoming side.
    pub incoming: Option<BlamePlace>,
    /// In the commit of the base.
    pub base: Option<BlamePlace>,
}

impl BlamePlaces {
    /// The place of a version.
    #[must_use]
    pub fn of(&self, version: Version) -> Option<&BlamePlace> {
        match version {
            Version::Current => self.current.as_ref(),
            Version::Incoming => self.incoming.as_ref(),
            Version::Base => self.base.as_ref(),
        }
    }

    /// The commit and the line of the file there, from 1, a line shown is at.
    #[must_use]
    pub fn line(&self, spot: LineSpot) -> Option<(&str, usize)> {
        let place = self.of(spot.version)?;
        Some((place.revision.as_str(), place.line_of(spot.index)?))
    }
}

/// A line shown of a conflict: the version it is in, and which of the lines of the conflict in that version it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LineSpot {
    /// The version.
    pub version: Version,
    /// Which of [`ReviewConflict::version_lines`] it is, from 0.
    pub index: usize,
}

impl ReviewConflict {
    /// The lines of the conflict in a version: where the rules found the stretch, the lines of the stretch; otherwise
    /// the lines between the markers, and for the base those git wrote there, when it did.
    #[must_use]
    pub fn version_lines(&self, version: Version) -> Option<&[String]> {
        match (&self.stretch, version) {
            (Some(stretch), Version::Current) => Some(&stretch.current),
            (Some(stretch), Version::Incoming) => Some(&stretch.incoming),
            (Some(stretch), Version::Base) => Some(&stretch.base),
            (None, Version::Current) => Some(&self.current),
            (None, Version::Incoming) => Some(&self.incoming),
            (None, Version::Base) => self.base.as_deref(),
        }
    }

    /// The line of the file, from 0, the lines of a side in a version start at: the start of the stretch, else the
    /// line after the first marker, whose place the first line of the side takes.
    fn first_file_line(&self) -> usize {
        self.stretch
            .as_ref()
            .map_or(self.span.start, |stretch| stretch.file_lines.start)
    }

    /// Which of the lines of a side the first line between the markers is: how many lines the stretch takes above
    /// them.
    #[must_use]
    pub fn lines_above(&self) -> usize {
        self.span.start.saturating_sub(self.first_file_line())
    }
}

/// The commit of each version of a file in conflict, as git is asked for it: the current side first, then the incoming
/// side, then the base. A commit picked, replayed or reverted with more than one parent has no `^` to name.
fn revisions(commits: &OperationCommits) -> [Option<String>; 3] {
    let named = |name: &str| Some(name.to_owned());
    let parent = |name: &str| (commits.brought_in_parents == 1).then(|| format!("{name}^"));
    let (incoming, base) = match commits.operation {
        Some(Operation::Merge) => {
            let base = match commits.merge_bases.as_slice() {
                [only] => Some(only.as_str().to_owned()),
                _ => None,
            };
            (named("MERGE_HEAD"), base)
        }
        Some(Operation::Rebase) => (named("REBASE_HEAD"), parent("REBASE_HEAD")),
        Some(Operation::CherryPick) => (named("CHERRY_PICK_HEAD"), parent("CHERRY_PICK_HEAD")),
        Some(Operation::Revert) => (parent("REVERT_HEAD"), named("REVERT_HEAD")),
        // A patch of `git am` and a stash applied are in no commit that can be named here (Q1803).
        Some(Operation::Patch) | None => (None, None),
    };
    [named("HEAD"), incoming, base]
}

/// The commit of a version of a file in conflict, as git is asked for it, for the review of the resolutions and for
/// the Merge page alike (`merge-view.read-line-blame`); none for a version the operation that stopped names no commit
/// for.
#[must_use]
pub fn revision_of(commits: &OperationCommits, version: Version) -> Option<String> {
    let [current, incoming, base] = revisions(commits);
    match version {
        Version::Current => current,
        Version::Incoming => incoming,
        Version::Base => base,
    }
}

/// Where the lines of a conflict are in the commits, so that they can be blamed.
///
/// The current side is in `HEAD`; the incoming side and the base are in the commits the operation that stopped names,
/// when it names them. The lines start where the stretch of the rules starts in the version git kept for that side;
/// where the rules found no such place, the lines between the markers are looked for in the version as one run, and
/// taken when they are there exactly once.
///
/// Feature: review.blame-places
#[must_use]
pub fn blame_places(input: &BlamePlacesInput<'_>) -> BlamePlaces {
    let [current, incoming, base] = revisions(input.commits);
    let conflict = input.conflict;
    let side = |revision: Option<String>, which: Which| -> Option<BlamePlace> {
        let revision = revision?;
        let (between, version) = match which {
            Which::Current => (&conflict.current, input.versions.current),
            Which::Incoming => (&conflict.incoming, input.versions.incoming),
        };
        let of_stretch = conflict.stretch.as_ref().and_then(|stretch| match which {
            Which::Current => stretch.current_start.map(|start| (start, stretch.current.len())),
            Which::Incoming => stretch.incoming_start.map(|start| (start, stretch.incoming.len())),
        });
        let (first, first_index, count) = match of_stretch {
            Some((first, count)) => (first, 0, count),
            None => (only_run(version, between)?, conflict.lines_above(), between.len()),
        };
        place(revision, (first, first_index, count))
    };
    let base_place = base.and_then(|revision| {
        if let Some(stretch) = &conflict.stretch {
            return place(revision, (stretch.base_start, 0, stretch.base.len()));
        }
        let written = conflict.base.as_deref()?;
        place(revision, (only_run(input.versions.base, written)?, 0, written.len()))
    });
    BlamePlaces {
        current: side(current, Which::Current),
        incoming: side(incoming, Which::Incoming),
        base: base_place,
    }
}

/// A place, from the line of the version its lines start at, counted from 0; none when it has no line.
fn place(revision: String, (first, first_index, count): (usize, usize, usize)) -> Option<BlamePlace> {
    (count > 0).then_some(BlamePlace {
        revision,
        first_line: first + 1,
        first_index,
        count,
    })
}

/// Where some lines are in a version as one run, from 0, when they are there exactly once.
fn only_run(version: &[&str], run: &[String]) -> Option<usize> {
    if run.is_empty() {
        return None;
    }
    let mut starts = version
        .windows(run.len())
        .enumerate()
        .filter(|(_, window)| window.iter().zip(run).all(|(line, wanted)| line == wanted))
        .map(|(start, _)| start);
    let first = starts.next()?;
    starts.next().is_none().then_some(first)
}

/// The line of a version with a text, the spaces at its ends aside, when there is one alone.
fn only_line(lines: &[String], text: &str) -> Option<usize> {
    let mut found = lines
        .iter()
        .enumerate()
        .filter(|(_, line)| super::trimmed(line) == super::trimmed(text))
        .map(|(index, _)| index);
    let first = found.next()?;
    found.next().is_none().then_some(first)
}

/// The lines of a side a column shows, or a proposal is compared with: how many they are, and the line of the file,
/// from 0, the first of them takes the place of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShownSide {
    /// The line of the file the first takes the place of.
    pub first_file_line: usize,
    /// How many lines the side has there.
    pub count: usize,
}

/// Which line of a side each line a column shows is.
#[must_use]
pub fn column_spots(conflict: &ReviewConflict, side: Which, shown: ShownSide) -> Vec<Option<LineSpot>> {
    (0..shown.count)
        .map(|index| column_spot(conflict, side, (shown.first_file_line, index)))
        .collect()
}

/// Which line of a side one line of a column is: the lines of a side are counted from the start of the stretch, or
/// from the first marker, and a line shown before that start, or after the lines of the side, is not one of them.
fn column_spot(conflict: &ReviewConflict, side: Which, (first_file_line, index): (usize, usize)) -> Option<LineSpot> {
    let version = Version::of(side);
    let index = (first_file_line + index).checked_sub(conflict.first_file_line())?;
    (index < conflict.version_lines(version)?.len()).then_some(LineSpot { version, index })
}

/// A line proposed, as `review.proposal-lines` paired it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Paired<'a> {
    /// Its text.
    pub text: &'a str,
    /// Where it comes from.
    pub origin: Origin,
    /// The line of the current side shown it is paired with in order.
    pub from_current: Option<usize>,
    /// The line of the incoming side shown it is paired with in order.
    pub to_incoming: Option<usize>,
}

/// Which line of which version a line proposed is: of the current side for a line of that side or of both, of the
/// incoming side for a line of that side, of the base for a line of the base; a line not paired in order is the one
/// line of its version with its text, when there is one alone. A line that is new or blank is in no commit.
#[must_use]
pub fn proposed_spot(conflict: &ReviewConflict, line: &Paired<'_>, first_file_line: usize) -> Option<LineSpot> {
    let (side, paired) = match line.origin {
        Origin::Current | Origin::Both => (Which::Current, line.from_current),
        Origin::Incoming => (Which::Incoming, line.to_incoming),
        Origin::Base => {
            let index = only_line(conflict.version_lines(Version::Base)?, line.text)?;
            return Some(LineSpot {
                version: Version::Base,
                index,
            });
        }
        Origin::New | Origin::Blank => return None,
    };
    if let Some(index) = paired {
        return column_spot(conflict, side, (first_file_line, index));
    }
    let version = Version::of(side);
    let index = only_line(conflict.version_lines(version)?, line.text)?;
    Some(LineSpot { version, index })
}

/// Which line each row of what a side changed is (`review.side-diff`): a line alike and a line the side wrote are
/// lines of the side, a line it took out is a line of the base.
#[must_use]
pub fn row_spots(side: Which, rows: &[SideRow]) -> Vec<LineSpot> {
    let version = Version::of(side);
    let (mut in_side, mut in_base) = (0, 0);
    rows.iter()
        .map(|row| match row {
            SideRow::Same { .. } => {
                let spot = LineSpot {
                    version,
                    index: in_side,
                };
                in_side += 1;
                in_base += 1;
                spot
            }
            SideRow::Added { .. } => {
                let spot = LineSpot {
                    version,
                    index: in_side,
                };
                in_side += 1;
                spot
            }
            SideRow::Removed { .. } => {
                let spot = LineSpot {
                    version: Version::Base,
                    index: in_base,
                };
                in_base += 1;
                spot
            }
        })
        .collect()
}

#[cfg(test)]
#[path = "blame_places_tests.rs"]
mod tests;
