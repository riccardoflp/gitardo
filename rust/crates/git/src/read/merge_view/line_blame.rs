//! Who last changed the lines of a version of a file in conflict (`merge-view.read-line-blame`): the lines of the run
//! a line is in, as git kept them for that version, each with the commit that last changed it in the commit of the
//! version, for the hint of a line of the Merge page.

use std::path::PathBuf;
use std::sync::Arc;

use model::blame::{BlameCommit, BlameLine, BlamedLine};
use model::review::{Version, revision_of};

use super::{Stage, side_arguments};
use crate::read::blame::{BlameLinesRequest, Whitespace, read_lines};
use crate::read::repo::{read_location, read_operation};
use crate::read::review::read_operation_commits;
use crate::{Git, GitError};

/// How many lines of a version one `git blame` reads: the run a line is in.
pub const BLAME_RUN: usize = 200;

/// Which line of which version of which file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LineBlameRequest {
    /// The file in conflict, by its path from the top of the working tree.
    pub file: String,
    /// The version git kept of it.
    pub version: Version,
    /// A line of that version, from 1: the lines of the run it is in are read.
    pub line: usize,
    /// Whether whitespace and moved lines count (`blame.ignoreWhitespaceAndMoves`).
    pub whitespace: Whitespace,
}

/// The lines of a run of a version of a file in conflict, each with who last changed it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct VersionBlame {
    /// The line of the version the first of them is at, from 1.
    pub first_line: usize,
    /// The lines, in order; none when the index does not keep the version, or the line asked is past its end.
    pub lines: Vec<VersionLine>,
}

/// A line of a version of a file in conflict.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VersionLine {
    /// Its text, without what ends it.
    pub text: String,
    /// The commit that last changed it; none when the version is in no commit, or the commit has the line with
    /// another text.
    pub commit: Option<Arc<BlameCommit>>,
}

/// The run of lines a line is in, from 1: its first and its last line, 1 to 200, 201 to 400 and so on.
#[must_use]
pub fn run_of(line: usize) -> (usize, usize) {
    let first = line.saturating_sub(1) / BLAME_RUN * BLAME_RUN + 1;
    (first, first + BLAME_RUN - 1)
}

/// Gives each line of a version the commit git blamed its line with, when the commit has the line with the same
/// text, the spaces at the ends aside: a version git kept that is not the file of the commit says nothing that is not
/// true.
#[must_use]
pub fn pair_lines(shown: &[&str], blamed: &[BlamedLine]) -> Vec<VersionLine> {
    shown
        .iter()
        .enumerate()
        .map(|(index, text)| VersionLine {
            text: (*text).to_owned(),
            commit: match blamed.get(index) {
                Some(BlamedLine {
                    text: committed,
                    blame: Some(BlameLine::Committed(commit)),
                }) if committed.trim() == text.trim() => Some(Arc::clone(commit)),
                _ => None,
            },
        })
        .collect()
}

/// The lines of the run a line of a version of a file in conflict is in, each with the commit that last changed it
/// in the commit of that version: `HEAD` for the current side, and for the incoming side and the base the commits
/// the operation that stopped names (`review.blame-places`), read with one `git blame` (`blame.read-lines`). A
/// version with no commit gives its lines with no blame; a version the index does not keep, and a line past its end,
/// give no line.
///
/// Feature: merge-view.read-line-blame
///
/// # Errors
///
/// When git cannot be started, or prints what this does not understand.
pub fn read_line_blame(git: &Git, request: &LineBlameRequest) -> Result<VersionBlame, GitError> {
    let location = read_location(git)?;
    let git = git.in_directory(&location.folder);
    let stage = match request.version {
        Version::Base => Stage::Base,
        Version::Current => Stage::Current,
        Version::Incoming => Stage::Incoming,
    };
    let kept = git.read_output(&side_arguments(&request.file, stage))?;
    if !kept.is_success() {
        // Git fails for a version the index does not keep: the file is not in conflict, or has no such side.
        return Ok(VersionBlame::default());
    }
    let text = String::from_utf8_lossy(&kept.stdout);
    let (first, last) = run_of(request.line);
    let shown: Vec<&str> = text.lines().skip(first - 1).take(BLAME_RUN).collect();
    if request.line == 0 || request.line >= first + shown.len() {
        return Ok(VersionBlame::default());
    }
    let commits = read_operation_commits(&git, read_operation(&location.git_folder))?;
    let blamed = match revision_of(&commits, request.version) {
        Some(revision) => read_lines(
            &git,
            &BlameLinesRequest {
                path: PathBuf::from(&request.file),
                first,
                last: last.min(first + shown.len() - 1),
                whitespace: request.whitespace,
                revision,
            },
        )?,
        None => Vec::new(),
    };
    Ok(VersionBlame {
        first_line: first,
        lines: pair_lines(&shown, &blamed),
    })
}
