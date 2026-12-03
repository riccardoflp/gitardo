//! Who last changed the lines of the two sides of a conflict (`review.read-sides-blame`): for each line between the
//! markers of each side, the commit that last changed it in the commit of that side, for what the AI is told of them
//! (`ai.conflict-history`).

use std::path::PathBuf;
use std::sync::Arc;

use model::blame::{BlameCommit, BlameLine};
use model::review::{BlamePlaces, ReviewConflict, Version, Which};

use crate::read::blame::{BlameLinesRequest, Whitespace, read_lines};
use crate::{Git, GitError};

/// Which conflict of which file, and where its lines are in the commits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SidesBlameRequest<'a> {
    /// The file in conflict, by its path from the top of the working tree.
    pub path: &'a str,
    /// The conflict.
    pub conflict: &'a ReviewConflict,
    /// Where its lines are in the commits (`review.blame-places`).
    pub places: &'a BlamePlaces,
    /// Whether whitespace and moved lines count (`blame.ignoreWhitespaceAndMoves`).
    pub whitespace: Whitespace,
}

/// The commit that last changed each line between the markers of each side of a conflict; none for a line of a side
/// with no place, that git said nothing of, or that the commit has otherwise than the conflict shows it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SidesBlame {
    /// For each line of the current side, in order.
    pub current: Vec<Option<Arc<BlameCommit>>>,
    /// For each line of the incoming side, in order.
    pub incoming: Vec<Option<Arc<BlameCommit>>>,
}

/// The commit that last changed each line between the markers of each side of a conflict, read with one `git blame`
/// for each side that has a place in a commit (`blame.read-lines`). A side with no place runs no blame.
///
/// Feature: review.read-sides-blame
///
/// # Errors
///
/// When git cannot be started, or prints what this does not understand.
pub fn read_sides_blame(git: &Git, request: &SidesBlameRequest<'_>) -> Result<SidesBlame, GitError> {
    Ok(SidesBlame {
        current: side(git, request, Which::Current)?,
        incoming: side(git, request, Which::Incoming)?,
    })
}

/// The commits of the lines between the markers of one side.
fn side(git: &Git, request: &SidesBlameRequest<'_>, which: Which) -> Result<Vec<Option<Arc<BlameCommit>>>, GitError> {
    let conflict = request.conflict;
    let between = match which {
        Which::Current => &conflict.current,
        Which::Incoming => &conflict.incoming,
    };
    let version = Version::of(which);
    let (Some(place), Some(shown)) = (request.places.of(version), conflict.version_lines(version)) else {
        return Ok(vec![None; between.len()]);
    };
    let blamed = read_lines(
        git,
        &BlameLinesRequest {
            path: PathBuf::from(request.path),
            first: place.first_line,
            last: place.last_line(),
            whitespace: request.whitespace,
            revision: place.revision.clone(),
        },
    )?;
    // The lines between the markers come after those the stretch of the rules takes above them.
    let above = conflict.lines_above();
    let commit_of = |index: usize| {
        let line = blamed.get(index.checked_sub(place.first_index)?)?;
        match &line.blame {
            Some(BlameLine::Committed(commit)) if line.text.trim() == shown.get(index)?.trim() => {
                Some(Arc::clone(commit))
            }
            _ => None,
        }
    };
    Ok((0..between.len()).map(|index| commit_of(above + index)).collect())
}
