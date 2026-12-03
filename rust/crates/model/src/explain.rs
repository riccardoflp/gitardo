//! Explain with AI (decision D99): what a commit, some commits, a branch since it left another or a comparison does,
//! asked of the language model from their messages and their diff, and a draft of release notes of the same. What is
//! explained, what git gave of it, the question written from it (`explain.question`) and what was sent with it.

mod question;

pub use question::{ExplainInput, ExplainQuestion, clean_answer, question};

use crate::CommitId;
use crate::compare::CompareMode;

/// The most commits whose messages are read and sent.
pub const MOST_COMMITS: usize = 100;

/// What the page says when there is no commit and no change to send.
pub const NOTHING_TO_EXPLAIN: &str = "There is nothing to explain: no commit and no change.";

/// What is asked of the model about the commits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExplainKind {
    /// What they do and why, in a few lines (`explain.changes`).
    Changes,
    /// A draft of release notes (`explain.release-notes`).
    ReleaseNotes,
}

/// The commits of a branch or of a comparison: those the second commit has that the first has not.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommitRange {
    /// The commit they are counted from: where a branch started, or the first side of a comparison.
    pub from: CommitId,
    /// The commit they lead to: the branch, or the second side.
    pub to: CommitId,
    /// Whether the diff is of what the second changed since the two diverged, or of everything that differs.
    pub mode: CompareMode,
    /// The file or folder it is narrowed to, from the top of the repository; none for the whole repository.
    pub path: Option<String>,
}

/// The commits explained.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Subject {
    /// One commit, or those selected, newest first: each with its own diff.
    Commits(Vec<CommitId>),
    /// The commits of a range, with one diff for all of them.
    Range(CommitRange),
}

impl Subject {
    /// Whether it is one commit alone, which has no release notes.
    #[must_use]
    pub fn is_one_commit(&self) -> bool {
        matches!(self, Subject::Commits(commits) if commits.len() <= 1)
    }
}

/// What the page of an explanation is opened on (`FollowUp::Explain`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExplainTarget {
    /// Its title: `Commit 3f2a1c9`, `3 commits`, `feature since main`.
    pub title: String,
    /// What is asked about the commits.
    pub kind: ExplainKind,
    /// The commits.
    pub subject: Subject,
}

/// A commit as it is sent: its hash and its whole message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MaterialCommit {
    /// Its hash.
    pub id: CommitId,
    /// Its message, without the blank lines around it.
    pub message: String,
}

/// A diff as git printed it: the counts of its files, then its lines.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MaterialDiff {
    /// The commit it is the diff of; none for the one diff of a range.
    pub commit: Option<CommitId>,
    /// The text, bytes that are not UTF-8 replaced.
    pub text: String,
}

/// What git gave of the commits explained (`explain.read-material`).
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Material {
    /// The commits, newest first, at most [`MOST_COMMITS`].
    pub commits: Vec<MaterialCommit>,
    /// Whether there were more commits than are kept.
    pub has_more_commits: bool,
    /// The diffs: one for each commit, or one for a range.
    pub diffs: Vec<MaterialDiff>,
}

/// What was sent with a question, which the page says in a line.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Sent {
    /// How many commits had their message sent.
    pub commits: usize,
    /// Whether older commits were left out.
    pub has_more_commits: bool,
    /// How many characters of diff there were.
    pub diff_characters: usize,
    /// How many of them were sent.
    pub diff_sent: usize,
}

/// What the model answered, and which model it was (`explain.ask`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Explanation {
    /// The model asked.
    pub model: String,
    /// Its answer, cleaned: Markdown.
    pub markdown: String,
}

#[cfg(test)]
#[allow(non_snake_case, reason = "tests are named <feature>__<what they check>")]
mod tests;
