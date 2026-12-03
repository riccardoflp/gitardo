//! The review comments of the pull request of the branch checked out (`github.read-review-comments`,
//! `github.review-comments`): read once a Diff page or the page of a commit is shown, again when that read is 120
//! seconds old, one request at a time on the thread of the pull requests, and forgotten when the branch checked out
//! has another pull request, or none.

use std::path::Path;

use model::Timestamp;
use model::github::ReviewComments;
use views::page::Page;
use views::text::github as words;

use super::github::{Fetched, GitHubJob, GitHubWork, REREAD_AFTER, TokenKept};
use super::message::{Effect, JobId};
use super::state::State;
use crate::persisted::same_folder;

/// What the window knows of the review comments of the pull request of the branch checked out.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct ReviewKept {
    /// The number of the pull request they are of; none while the branch checked out has none.
    pub number: Option<u64>,
    /// The threads, as last read; none before they were.
    pub comments: Option<ReviewComments>,
    /// When they were last asked for, in seconds since 1970, as the repository was last read.
    pub asked_at: Option<i64>,
    /// The job that reads them.
    pub job: Option<JobId>,
}

/// The number of the open pull request of the branch checked out in the repository shown, when the pull requests
/// are loaded and it has one.
fn pull_request_of_head(state: &State) -> Option<u64> {
    if state.github.repository.is_none() || state.github.token != TokenKept::Kept {
        return None;
    }
    let repository = &state.shown_read()?.state;
    let name = repository.checked_out_branch()?;
    let branch = repository.branches.iter().find(|branch| branch.name == name)?;
    super::github::shown(state)
        .of_branch(branch)
        .map(|pull_request| pull_request.number)
}

/// Whether a diff is on the screen for the marks to be on: a Diff page or the page of a commit is shown, or a Diff
/// page is kept beside the inspector, the Changes page or a comparison.
fn shows_a_diff(state: &State) -> bool {
    let beside = || {
        state
            .diff_pages
            .pages
            .iter()
            .any(|page| page.beside.is_some() || page.is_in_changes || page.comparison.is_some())
    };
    matches!(state.page_shown(), Some(Page::Diff(_) | Page::Commit(_))) || beside()
}

/// Reads the review comments when they are wanted: the branch checked out has an open pull request, a diff is on
/// the screen, no read runs, and they were not asked for in the last 120 seconds. The comments of another pull
/// request are forgotten.
pub(super) fn follow(state: &mut State) -> Vec<Effect> {
    let number = pull_request_of_head(state);
    if state.github.review.number != number {
        state.github.review = ReviewKept {
            number,
            ..ReviewKept::default()
        };
    }
    let Some(number) = number else {
        return Vec::new();
    };
    let now = state.github.now;
    let review = &state.github.review;
    let is_fresh = review.asked_at.is_some_and(|at| now - at < REREAD_AFTER);
    if review.job.is_some() || is_fresh || !shows_a_diff(state) {
        return Vec::new();
    }
    let (Some(repository), Some(folder)) = (state.github.repository.clone(), state.github.folder.clone()) else {
        return Vec::new();
    };
    let id = JobId(state.next_job);
    state.next_job += 1;
    state.github.review.job = Some(id);
    state.github.review.asked_at = Some(now);
    let work = GitHubWork::ReadReviewComments { repository, number };
    vec![Effect::GitHub(GitHubJob { id, folder, work })]
}

/// The review comments were read, or not: what went wrong is a warning line in the Command log, and nothing is
/// said. A token GitHub refused is known not to be kept any more.
pub(super) fn review_read(state: &mut State, job: JobId, result: Fetched<ReviewComments>) -> Vec<Effect> {
    if state.github.review.job != Some(job) {
        return Vec::new();
    }
    state.github.review.job = None;
    match result {
        Fetched::Read(comments) => state.github.review.comments = Some(comments),
        Fetched::NoToken => state.github.token = TokenKept::Absent,
        Fetched::Failed { said, is_unauthorized } => {
            if is_unauthorized {
                state.github.token = TokenKept::Absent;
                state.github.pull_requests = None;
            }
            let at = Timestamp(state.github.now);
            state
                .log
                .record_warning(at, words::could_not_read_review_comments(&said));
        }
    }
    Vec::new()
}

/// The review comments a page of a repository draws its marks from: those of the pull request of the branch checked
/// out, when the page is of the repository shown.
#[must_use]
pub fn shown_for<'a>(state: &'a State, folder: &Path) -> Option<&'a ReviewComments> {
    let of_shown = state
        .github
        .folder
        .as_deref()
        .is_some_and(|shown| same_folder(shown, folder));
    state.github.review.comments.as_ref().filter(|_| of_shown)
}
