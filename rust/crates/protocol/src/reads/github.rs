//! The JSON of the reads of GitHub that version 1.21 adds for milestone M58: `read/github.read-commit-checks`, how
//! the checks of some commits went, each by its name, and `read/github.read-review-comments`, the threads of review
//! comments of a pull request with its commits.

use std::collections::BTreeMap;

use model::github::{
    CheckRun, CheckState, Checks, ChecksOfCommit, CommitChecks, ReviewComment, ReviewComments, ReviewThread, ThreadSide,
};
use serde::{Deserialize, Serialize};

use super::ChecksJson;

/// The parameters of `read/github.read-commit-checks`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CommitChecksParams {
    /// The repository.
    pub repository: String,
    /// The full hashes of the commits: the first 50 are asked, and what is no hash is left out.
    pub commits: Vec<String>,
}

/// The answer of `read/github.read-commit-checks`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum CommitChecksJson {
    /// What GitHub said of each commit asked, by its full hash.
    Read {
        /// The checks.
        by_commit: BTreeMap<String, ChecksOfCommitJson>,
    },
    /// The main remote is not on GitHub, or there is none.
    NotOnGitHub,
    /// The host gave no token.
    NoToken,
    /// GitHub could not be asked, or refused.
    Failed {
        /// What went wrong, in words.
        message: String,
        /// Whether GitHub refused the token.
        is_unauthorized: bool,
    },
}

/// What GitHub says of the checks of one commit (`ChecksOfCommit` of `model`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChecksOfCommitJson {
    /// What they say together; none when the commit has no checks, or GitHub does not have it.
    pub state: Option<ChecksJson>,
    /// The checks, in the order GitHub gave.
    pub runs: Vec<CheckRunJson>,
}

/// A check of a commit (`CheckRun` of `model`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CheckRunJson {
    /// Its name.
    pub name: String,
    /// How it went.
    pub state: CheckStateJson,
    /// Its page on GitHub, when it has one.
    pub url: Option<String>,
}

/// How a check went.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[allow(
    missing_docs,
    reason = "each is the state of a check of model that it is named after"
)]
pub enum CheckStateJson {
    Failed,
    Running,
    Passed,
    Skipped,
}

impl From<&CommitChecks> for CommitChecksJson {
    fn from(checks: &CommitChecks) -> CommitChecksJson {
        CommitChecksJson::Read {
            by_commit: checks
                .by_commit
                .iter()
                .map(|(commit, checks)| (commit.as_str().to_owned(), ChecksOfCommitJson::from(checks)))
                .collect(),
        }
    }
}

impl From<&ChecksOfCommit> for ChecksOfCommitJson {
    fn from(checks: &ChecksOfCommit) -> ChecksOfCommitJson {
        ChecksOfCommitJson {
            state: checks.state.map(|state| match state {
                Checks::Passed => ChecksJson::Passed,
                Checks::Failed => ChecksJson::Failed,
                Checks::Running => ChecksJson::Running,
            }),
            runs: checks.runs.iter().map(CheckRunJson::from).collect(),
        }
    }
}

impl From<&CheckRun> for CheckRunJson {
    fn from(run: &CheckRun) -> CheckRunJson {
        CheckRunJson {
            name: run.name.clone(),
            state: match run.state {
                CheckState::Failed => CheckStateJson::Failed,
                CheckState::Running => CheckStateJson::Running,
                CheckState::Passed => CheckStateJson::Passed,
                CheckState::Skipped => CheckStateJson::Skipped,
            },
            url: run.url.clone(),
        }
    }
}

/// The parameters of `read/github.read-review-comments`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReviewCommentsParams {
    /// The repository.
    pub repository: String,
    /// The number of the pull request.
    pub number: u64,
}

/// The answer of `read/github.read-review-comments`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum ReviewCommentsJson {
    /// The threads of the pull request, and its commits.
    Read {
        /// The full hashes of the commits of the pull request.
        commits: Vec<String>,
        /// The threads, in the order GitHub gave.
        threads: Vec<ReviewThreadJson>,
    },
    /// The main remote is not on GitHub, or there is none.
    NotOnGitHub,
    /// The host gave no token.
    NoToken,
    /// GitHub could not be asked, or refused.
    Failed {
        /// What went wrong, in words.
        message: String,
        /// Whether GitHub refused the token.
        is_unauthorized: bool,
    },
}

/// A thread of review comments (`ReviewThread` of `model`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReviewThreadJson {
    /// The file it is about.
    pub path: String,
    /// The side of the diff its line is on.
    pub side: ThreadSideJson,
    /// The number of its line in the file of its side, from 1.
    pub line: usize,
    /// The text of that line when the comment was written.
    pub line_text: String,
    /// Whether it is resolved.
    pub is_resolved: bool,
    /// Whether GitHub says the line changed since.
    pub is_outdated: bool,
    /// Its comments, in order.
    pub comments: Vec<ReviewCommentJson>,
}

/// The side of a diff a thread is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ThreadSideJson {
    /// The version before.
    Old,
    /// The version after.
    New,
}

/// A comment of a thread (`ReviewComment` of `model`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReviewCommentJson {
    /// The login of who wrote it.
    pub author: String,
    /// Its text, as written.
    pub body: String,
    /// When it was written, in seconds since 1970.
    pub created_at: i64,
    /// Its address on GitHub.
    pub url: String,
}

impl From<&ReviewComments> for ReviewCommentsJson {
    fn from(review: &ReviewComments) -> ReviewCommentsJson {
        ReviewCommentsJson::Read {
            commits: review.commits.iter().map(|commit| commit.as_str().to_owned()).collect(),
            threads: review.threads.iter().map(ReviewThreadJson::from).collect(),
        }
    }
}

impl From<&ReviewThread> for ReviewThreadJson {
    fn from(thread: &ReviewThread) -> ReviewThreadJson {
        ReviewThreadJson {
            path: thread.path.clone(),
            side: match thread.side {
                ThreadSide::Old => ThreadSideJson::Old,
                ThreadSide::New => ThreadSideJson::New,
            },
            line: thread.line,
            line_text: thread.line_text.clone(),
            is_resolved: thread.is_resolved,
            is_outdated: thread.is_outdated,
            comments: thread.comments.iter().map(ReviewCommentJson::from).collect(),
        }
    }
}

impl From<&ReviewComment> for ReviewCommentJson {
    fn from(comment: &ReviewComment) -> ReviewCommentJson {
        ReviewCommentJson {
            author: comment.author.clone(),
            body: comment.body.clone(),
            created_at: comment.created_at.0,
            url: comment.url.clone(),
        }
    }
}
