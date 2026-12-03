//! What an absorb reads: the commits not pushed a fixup can go to, and the staged changes with who last changed their
//! lines (`docs/features/07-history-rewriting.md`, D101).

mod changes;
mod staged_lines;

use std::ffi::OsString;

use model::commit::Commit;

use crate::read::fields::{arguments, read_or_nothing};
use crate::read::log_records::{log_arguments, parse_commits};
use crate::{Git, GitError};

pub use changes::{parse_changes, parse_staged_files};
pub use staged_lines::{
    StagedLinesRequest, blame_arguments, changes_arguments, parse_blamed_lines, read_staged_lines,
    staged_files_arguments,
};

/// The repository whose commits not pushed are read: the one git runs in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct UnpushedLineRequest;

/// The commits from `HEAD` down, by first parents, that no remote branch of any remote has, newest first, as far as
/// the first merge, which is not among them: the commits a fixup can go to. None before the first commit.
///
/// Feature: fixup.read-unpushed-line
///
/// # Errors
///
/// When git cannot be started, fails, or prints what this does not understand.
pub fn read_unpushed_line(git: &Git, request: &UnpushedLineRequest) -> Result<Vec<Commit>, GitError> {
    if read_or_nothing(git, &head_arguments())?.is_none() {
        return Ok(Vec::new());
    }
    parse_unpushed_line(&git.run_read(&unpushed_line_arguments(request))?)
}

/// `git rev-parse --verify --quiet HEAD^{commit}`: the commit checked out, or nothing before the first commit.
#[must_use]
pub fn head_arguments() -> Vec<OsString> {
    arguments(&["rev-parse", "--verify", "--quiet", "HEAD^{commit}"])
}

/// `git log -z --format=… --first-parent HEAD --not --remotes --`.
#[must_use]
pub fn unpushed_line_arguments(_request: &UnpushedLineRequest) -> Vec<OsString> {
    let mut words = log_arguments();
    words.extend(arguments(&["--first-parent", "HEAD", "--not", "--remotes", "--"]));
    words
}

/// The commits that [`unpushed_line_arguments`] listed, cut before the first merge and before a commit that is not the
/// first parent of the one above it.
///
/// # Errors
///
/// When a commit cannot be read.
pub fn parse_unpushed_line(output: &[u8]) -> Result<Vec<Commit>, GitError> {
    let mut line: Vec<Commit> = Vec::new();
    for commit in parse_commits(output)? {
        let follows = line
            .last()
            .is_none_or(|above| above.parents.first() == Some(&commit.id));
        if commit.is_merge() || !follows {
            break;
        }
        line.push(commit);
    }
    Ok(line)
}

#[cfg(test)]
mod tests {
    use super::parse_unpushed_line;

    /// A commit as `git log -z` prints it with the format of the lists.
    fn record(id: char, parents: &[char]) -> String {
        let hash = |letter: &char| letter.to_string().repeat(40);
        let parents: Vec<String> = parents.iter().map(hash).collect();
        format!(
            "{}\x1f{}\x1fAnn\x1fann@example.com\x1f10\x1fCommit {id}\0",
            hash(&id),
            parents.join(" ")
        )
    }

    #[test]
    fn the_line_ends_before_a_merge() {
        let output = [record('d', &['c']), record('c', &['b', 'e']), record('b', &['a'])].concat();
        let line = parse_unpushed_line(output.as_bytes()).unwrap();
        assert_eq!(line.len(), 1);
        assert_eq!(line[0].subject, "Commit d");
    }

    #[test]
    fn the_line_ends_where_a_commit_is_not_the_parent_of_the_one_above() {
        let output = [record('d', &['c']), record('b', &['a'])].concat();
        assert_eq!(parse_unpushed_line(output.as_bytes()).unwrap().len(), 1);
    }
}
