//! The checks of commits on GitHub, each by its name (`github.read-commit-checks`): what GitHub ran on a commit, check
//! runs and commit statuses, and how each went.

use std::collections::BTreeMap;

use super::Checks;
use crate::CommitId;

/// How many commits one request asks the checks of.
pub const CHECKS_PER_REQUEST: usize = 50;

/// How a check of a commit went.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum CheckState {
    /// It failed, was cancelled or timed out.
    Failed,
    /// It still runs, or waits to.
    Running,
    /// It passed.
    Passed,
    /// It was skipped, or says nothing either way.
    Skipped,
}

/// A check of a commit: a check run, or a commit status.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckRun {
    /// Its name: `build (ubuntu-latest)`.
    pub name: String,
    /// How it went.
    pub state: CheckState,
    /// Its page on GitHub, when it has one.
    pub url: Option<String>,
}

/// How many checks of a commit are in each state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CheckCounts {
    /// Those that failed.
    pub failed: usize,
    /// Those that run.
    pub running: usize,
    /// Those that passed.
    pub passed: usize,
    /// Those skipped.
    pub skipped: usize,
}

/// What GitHub says of the checks of one commit.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ChecksOfCommit {
    /// What they say together; none when the commit has no checks, or GitHub does not have the commit.
    pub state: Option<Checks>,
    /// The checks, in the order GitHub gave.
    pub runs: Vec<CheckRun>,
}

impl ChecksOfCommit {
    /// How many of its checks are in each state.
    #[must_use]
    pub fn counts(&self) -> CheckCounts {
        let count = |state: CheckState| self.runs.iter().filter(|run| run.state == state).count();
        CheckCounts {
            failed: count(CheckState::Failed),
            running: count(CheckState::Running),
            passed: count(CheckState::Passed),
            skipped: count(CheckState::Skipped),
        }
    }

    /// Its checks as the details list them: those that failed first, then those that run, those that passed and
    /// those skipped, each group in the order GitHub gave.
    #[must_use]
    pub fn listed(&self) -> Vec<&CheckRun> {
        let mut listed: Vec<&CheckRun> = self.runs.iter().collect();
        listed.sort_by_key(|run| run.state);
        listed
    }
}

/// What GitHub says of the checks of some commits, each commit asked with its answer.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CommitChecks {
    /// The checks, by their commit.
    pub by_commit: BTreeMap<CommitId, ChecksOfCommit>,
}
