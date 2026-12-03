//! Which commits GitHub is asked the checks of (`github.checks-to-ask`): those in sight that are not known yet, so that
//! it is asked little.

use std::collections::{BTreeMap, HashMap};

use super::{CHECKS_PER_REQUEST, Checks, ChecksOfCommit, CommitChecks};
use crate::CommitId;

/// How old, in seconds, the answer of a commit whose checks run is before it is asked again.
pub const RUNNING_AGAIN_AFTER: i64 = 60;
/// How old, in seconds, the answer of a commit with no checks is before it is asked again.
pub const NONE_AGAIN_AFTER: i64 = 300;
/// How long, in seconds, nothing is asked after a request that failed.
pub const QUIET_AFTER_FAILURE: i64 = 120;

/// What GitHub said of the checks of a commit, and when.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeptChecks {
    /// What it said.
    pub checks: ChecksOfCommit,
    /// When, in seconds since 1970.
    pub asked_at: i64,
}

/// What is known of the checks of the commits of the repository shown.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ChecksKept {
    /// What GitHub said of each commit asked.
    pub by_commit: BTreeMap<CommitId, KeptChecks>,
    /// Whether a request runs.
    pub is_asking: bool,
    /// When the last request failed, in seconds since 1970; none when the last one did not.
    pub failed_at: Option<i64>,
}

impl ChecksKept {
    /// The checks of a commit, when it has some.
    #[must_use]
    pub fn of_commit(&self, commit: &CommitId) -> Option<&ChecksOfCommit> {
        self.by_commit
            .get(commit)
            .map(|kept| &kept.checks)
            .filter(|checks| checks.state.is_some() || !checks.runs.is_empty())
    }

    /// Takes what a request answered at a moment.
    pub fn keep(&mut self, read: CommitChecks, at: i64) {
        self.is_asking = false;
        self.failed_at = None;
        for (commit, checks) in read.by_commit {
            let _before = self.by_commit.insert(commit, KeptChecks { checks, asked_at: at });
        }
    }

    /// Forgets every answer that may change: all but those of the commits whose checks passed or failed.
    pub fn forget_open(&mut self) {
        self.by_commit
            .retain(|_, kept| matches!(kept.checks.state, Some(Checks::Passed | Checks::Failed)));
    }

    /// Whether the checks of a commit are asked at a moment: never asked, or asked long enough ago for what was said.
    fn wants(&self, commit: &CommitId, now: i64) -> bool {
        let Some(kept) = self.by_commit.get(commit) else {
            return true;
        };
        let age = now - kept.asked_at;
        match kept.checks.state {
            Some(Checks::Passed | Checks::Failed) => false,
            Some(Checks::Running) => age >= RUNNING_AGAIN_AFTER,
            None => age >= NONE_AGAIN_AFTER,
        }
    }
}

/// What the timeline shows, and what is known already.
#[derive(Debug, Clone, Copy)]
pub struct ChecksWanted<'a> {
    /// The commits of the rows drawn, in their order.
    pub in_sight: &'a [&'a CommitId],
    /// The commit selected.
    pub selected: Option<&'a CommitId>,
    /// The commits known not to be pushed (`graph.unpushed`).
    pub unpushed: &'a HashMap<CommitId, String>,
    /// What is known.
    pub kept: &'a ChecksKept,
    /// The moment, in seconds since 1970.
    pub now: i64,
}

/// The commits to ask GitHub the checks of now: the one selected first, then those in sight, each when it is pushed
/// and not known, or known long enough ago for what was said; at most 50, and none while a request runs or for 120
/// seconds after one that failed.
///
/// Feature: github.checks-to-ask
#[must_use]
pub fn checks_to_ask(input: &ChecksWanted<'_>) -> Vec<CommitId> {
    let kept = input.kept;
    if kept.is_asking || kept.failed_at.is_some_and(|at| input.now - at < QUIET_AFTER_FAILURE) {
        return Vec::new();
    }
    let mut asked: Vec<CommitId> = Vec::new();
    for commit in input.selected.into_iter().chain(input.in_sight.iter().copied()) {
        if asked.len() == CHECKS_PER_REQUEST {
            break;
        }
        if !input.unpushed.contains_key(commit) && kept.wants(commit, input.now) && !asked.contains(commit) {
            asked.push(commit.clone());
        }
    }
    asked
}

#[cfg(test)]
#[allow(non_snake_case, reason = "tests are named <feature>__<what they check>")]
mod tests {
    use std::collections::HashMap;

    use super::{ChecksKept, ChecksWanted, KeptChecks, checks_to_ask};
    use crate::CommitId;
    use crate::github::{Checks, ChecksOfCommit, CommitChecks};

    fn commit(number: usize) -> CommitId {
        CommitId::parse(&format!("{number:040x}")).unwrap()
    }

    /// What is known when each of some commits was answered a state at a moment.
    fn kept(answers: &[(usize, Option<Checks>, i64)]) -> ChecksKept {
        let mut kept = ChecksKept::default();
        for (number, state, asked_at) in answers {
            let checks = ChecksOfCommit {
                state: *state,
                runs: Vec::new(),
            };
            let _none = kept.by_commit.insert(
                commit(*number),
                KeptChecks {
                    checks,
                    asked_at: *asked_at,
                },
            );
        }
        kept
    }

    /// What is asked with some commits in sight, one of them selected perhaps, at a moment.
    fn asked(in_sight: &[CommitId], selected: Option<&CommitId>, kept: &ChecksKept, now: i64) -> Vec<CommitId> {
        let in_sight: Vec<&CommitId> = in_sight.iter().collect();
        checks_to_ask(&ChecksWanted {
            in_sight: &in_sight,
            selected,
            unpushed: &HashMap::new(),
            kept,
            now,
        })
    }

    #[test]
    fn github_checks_to_ask__the_commits_in_sight_not_answered_the_one_selected_first() {
        let in_sight: Vec<CommitId> = (1..=5).map(commit).collect();
        let known = kept(&[(1, Some(Checks::Passed), 0), (3, Some(Checks::Failed), 0)]);
        let selected = commit(4);
        assert_eq!(
            asked(&in_sight, Some(&selected), &known, 1_000_000),
            [commit(4), commit(2), commit(5)]
        );
        let elsewhere = commit(9);
        assert_eq!(
            asked(&in_sight, Some(&elsewhere), &known, 1_000_000).first(),
            Some(&commit(9)),
            "the commit selected is asked even out of sight"
        );
    }

    #[test]
    fn github_checks_to_ask__a_commit_not_pushed_is_not_asked() {
        let in_sight = [commit(1), commit(2)];
        let refs: Vec<&CommitId> = in_sight.iter().collect();
        let unpushed = HashMap::from([(commit(1), String::from("origin/main"))]);
        let wanted = ChecksWanted {
            in_sight: &refs,
            selected: Some(&in_sight[0]),
            unpushed: &unpushed,
            kept: &ChecksKept::default(),
            now: 0,
        };
        assert_eq!(checks_to_ask(&wanted), [commit(2)]);
    }

    #[test]
    fn github_checks_to_ask__checks_that_run_are_asked_again_after_60_seconds_and_none_after_300() {
        let in_sight = [commit(1), commit(2)];
        let known = kept(&[(1, Some(Checks::Running), 1000), (2, None, 1000)]);
        assert_eq!(asked(&in_sight, None, &known, 1059), []);
        assert_eq!(asked(&in_sight, None, &known, 1060), [commit(1)]);
        assert_eq!(asked(&in_sight, None, &known, 1299), [commit(1)]);
        assert_eq!(asked(&in_sight, None, &known, 1300), [commit(1), commit(2)]);
    }

    #[test]
    fn github_checks_to_ask__the_first_50_of_60_commits_never_asked() {
        let in_sight: Vec<CommitId> = (1..=60).map(commit).collect();
        let first = asked(&in_sight, None, &ChecksKept::default(), 0);
        assert_eq!(first.len(), 50);
        assert_eq!(first, &in_sight[..50]);
    }

    #[test]
    fn github_checks_to_ask__nothing_while_a_request_runs_nor_right_after_one_that_failed() {
        let in_sight = [commit(1)];
        let mut known = ChecksKept {
            is_asking: true,
            ..ChecksKept::default()
        };
        assert_eq!(asked(&in_sight, None, &known, 0), []);
        known.is_asking = false;
        known.failed_at = Some(1000);
        assert_eq!(asked(&in_sight, None, &known, 1119), []);
        assert_eq!(asked(&in_sight, None, &known, 1120), [commit(1)]);
        let mut read = CommitChecks::default();
        let _none = read.by_commit.insert(commit(1), ChecksOfCommit::default());
        known.keep(read, 1130);
        assert_eq!(known.failed_at, None);
        assert_eq!(known.of_commit(&commit(1)), None, "a commit with no checks shows none");
        known.forget_open();
        assert!(
            known.by_commit.is_empty(),
            "an answer of none is forgotten after a fetch"
        );
    }
}
