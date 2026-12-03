//! `fixup.read-staged-lines`: what is staged, cut into changes of lines, with the commits that last changed the lines
//! each change removes and the lines beside it.

use std::collections::BTreeMap;
use std::ffi::OsString;

use model::CommitId;
use model::changes::pathspec;
use model::fixup::{ChangeBlame, LineChanges, StagedChange, StagedContent, StagedFile, StagedLines};

use super::changes::{parse_changes, parse_staged_files};
use super::{UnpushedLineRequest, head_arguments, read_unpushed_line};
use crate::read::blame::parse_line_commits;
use crate::read::fields::{arguments, commit_id, read_or_nothing};
use crate::{Git, GitError};

/// What is being read, for the errors.
const WHAT: &str = "the staged changes";

/// The repository whose staged changes are read: the one git runs in, at the top of its working tree.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct StagedLinesRequest;

/// What is staged: the tree of the index, written by `git write-tree`, which is the one thing this read writes; the
/// commits not pushed; the staged files; and, for each file that is a change of lines, its changes with no line of
/// context, each with the commits that last changed, as of `HEAD`, the lines it removes and the lines right before
/// and after it. One `git blame` runs for a file. Before the first commit nothing is read.
///
/// Feature: fixup.read-staged-lines
///
/// # Errors
///
/// When git cannot be started, fails, or prints what this does not understand.
pub fn read_staged_lines(git: &Git, _request: &StagedLinesRequest) -> Result<StagedLines, GitError> {
    let Some(head) = read_or_nothing(git, &head_arguments())? else {
        return Ok(StagedLines::default());
    };
    let head = commit_id(WHAT, String::from_utf8_lossy(&head).trim())?;
    let tree = String::from_utf8_lossy(&git.run_read(&arguments(&["write-tree"]))?)
        .trim()
        .to_owned();
    let line = read_unpushed_line(git, &UnpushedLineRequest)?;
    let mut files = Vec::new();
    for (path, whole) in parse_staged_files(&git.run_read(&staged_files_arguments())?)? {
        let content = match whole {
            Some(whole) => StagedContent::Whole(whole),
            None => match parse_changes(&git.run_read(&changes_arguments(&path))?)? {
                Ok(lines) => StagedContent::Lines(blamed(git, &path, lines)?),
                Err(whole) => StagedContent::Whole(whole),
            },
        };
        files.push(StagedFile { path, content });
    }
    Ok(StagedLines {
        head: Some(head),
        tree,
        line,
        files,
    })
}

/// `git diff --cached --raw -z --no-abbrev --no-renames HEAD --`: the staged files, each with its modes and what
/// happened to it.
#[must_use]
pub fn staged_files_arguments() -> Vec<OsString> {
    arguments(&[
        "diff",
        "--cached",
        "--raw",
        "-z",
        "--no-abbrev",
        "--no-renames",
        "HEAD",
        "--",
    ])
}

/// `git diff --cached --no-color --no-ext-diff --no-textconv --no-renames --unified=0 --inter-hunk-context=0
/// --src-prefix=a/ --dst-prefix=b/ HEAD -- <file>`: the staged changes of one file with no line of context, whatever
/// the user's configuration says of prefixes, of context and of other programs that compare.
#[must_use]
pub fn changes_arguments(path: &str) -> Vec<OsString> {
    let mut words = arguments(&[
        "diff",
        "--cached",
        "--no-color",
        "--no-ext-diff",
        "--no-textconv",
        "--no-renames",
        "--unified=0",
        "--inter-hunk-context=0",
        "--src-prefix=a/",
        "--dst-prefix=b/",
        "HEAD",
        "--",
    ]);
    words.push(pathspec(path));
    words
}

/// `git blame --porcelain -L <first>,<last> [-L …] HEAD -- <file>`: for each change, the lines it removes with the
/// line before and the line after them, or the two lines it comes between. A range that goes past the end of the file
/// is cut by git, from 2.18.
#[must_use]
pub fn blame_arguments(path: &str, changes: &[StagedChange]) -> Vec<OsString> {
    let mut words = arguments(&["blame", "--porcelain"]);
    for change in changes {
        let (first, last) = blamed_range(change);
        words.push(OsString::from("-L"));
        words.push(OsString::from(format!("{first},{last}")));
    }
    words.push(OsString::from("HEAD"));
    words.push(OsString::from("--"));
    words.push(OsString::from(path));
    words
}

/// The lines of the file of `HEAD` whose commits a change needs: from the line before to the line after.
fn blamed_range(change: &StagedChange) -> (usize, usize) {
    let place = change.place;
    if place.old_count == 0 {
        (place.old_start.max(1), place.old_start + 1)
    } else {
        (
            place.old_start.saturating_sub(1).max(1),
            place.old_start + place.old_count,
        )
    }
}

/// The commit of each line that [`blame_arguments`] blamed, by the number of the line in the file of `HEAD`.
///
/// # Errors
///
/// When a line of the blame cannot be read.
pub fn parse_blamed_lines(output: &[u8]) -> Result<BTreeMap<usize, CommitId>, GitError> {
    parse_line_commits(output)
}

/// The changes of a file with their blame. When git refuses the blame, as for a file that is empty in `HEAD`, they
/// have none.
fn blamed(git: &Git, path: &str, mut lines: LineChanges) -> Result<LineChanges, GitError> {
    let output = git.read_output(&blame_arguments(path, &lines.changes))?;
    if !output.is_success() {
        // Git has no line to blame there: the changes stay with no commit, and the absorb leaves them staged.
        return Ok(lines);
    }
    let commits = parse_blamed_lines(&output.stdout)?;
    for change in &mut lines.changes {
        change.blame = blame_of(change, &commits);
    }
    Ok(lines)
}

/// Who last changed the lines a change removes and those beside it, among the lines blamed.
fn blame_of(change: &StagedChange, commits: &BTreeMap<usize, CommitId>) -> ChangeBlame {
    let place = change.place;
    let at = |line: usize| commits.get(&line).filter(|_| line > 0).cloned();
    if place.old_count == 0 {
        return ChangeBlame {
            removed: Vec::new(),
            before: at(place.old_start),
            after: at(place.old_start + 1),
        };
    }
    let mut removed: Vec<CommitId> = Vec::new();
    for commit in (place.old_start..place.old_start + place.old_count).filter_map(at) {
        if !removed.contains(&commit) {
            removed.push(commit);
        }
    }
    ChangeBlame {
        removed,
        before: at(place.old_start.saturating_sub(1)),
        after: at(place.old_start + place.old_count),
    }
}
