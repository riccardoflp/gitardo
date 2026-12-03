//! The checks of the commits of the repository shown, as GitHub says they went (`github.check-mark`,
//! `github.checks-in-details`): what was answered is kept while the repository is shown, one request runs at a time
//! on the thread of the pull requests, and nothing is asked before the pull requests are loaded.

use model::github::{ChecksKept, ChecksOfCommit, CommitChecks};
use model::{CommitId, Timestamp};
use views::text::github as words;

use super::github::{Fetched, GitHubJob, GitHubWork, TokenKept};
use super::message::{Effect, JobId};
use super::state::State;

/// Whether the pull requests of the repository shown are loaded: its main remote is on GitHub and a token is kept.
fn is_loaded(state: &State) -> bool {
    state.github.repository.is_some() && state.github.token == TokenKept::Kept
}

/// What the timeline draws the marks from; none while the pull requests are not loaded, and then it asks nothing.
#[must_use]
pub fn shown(state: &State) -> Option<&ChecksKept> {
    is_loaded(state).then_some(&state.github.checks)
}

/// The checks of a commit, when GitHub said it has some.
#[must_use]
pub fn of_commit<'a>(state: &'a State, commit: &CommitId) -> Option<&'a ChecksOfCommit> {
    shown(state)?.of_commit(commit)
}

/// The timeline asks the checks of the commits of the rows it drew: one request, unless one runs already.
pub(super) fn ask(state: &mut State, commits: Vec<CommitId>) -> Vec<Effect> {
    if !is_loaded(state) || state.github.checks.is_asking || commits.is_empty() {
        return Vec::new();
    }
    let (Some(repository), Some(folder)) = (state.github.repository.clone(), state.github.folder.clone()) else {
        return Vec::new();
    };
    let id = JobId(state.next_job);
    state.next_job += 1;
    state.github.checks.is_asking = true;
    state.github.checks_job = Some(id);
    let work = GitHubWork::ReadChecks { repository, commits };
    vec![Effect::GitHub(GitHubJob { id, folder, work })]
}

/// The checks were read, or not: what GitHub said is kept; what went wrong is a warning line in the Command log, and
/// nothing is said. A token GitHub refused is known not to be kept any more.
pub(super) fn checks_read(state: &mut State, job: JobId, result: Fetched<CommitChecks>, at: i64) -> Vec<Effect> {
    if state.github.checks_job != Some(job) {
        return Vec::new();
    }
    state.github.checks_job = None;
    state.github.checks.is_asking = false;
    match result {
        Fetched::Read(read) => state.github.checks.keep(read, at),
        Fetched::NoToken => state.github.token = TokenKept::Absent,
        Fetched::Failed { said, is_unauthorized } => {
            state.github.checks.failed_at = Some(at);
            if is_unauthorized {
                state.github.token = TokenKept::Absent;
                state.github.pull_requests = None;
            }
            state
                .log
                .record_warning(Timestamp(at), words::could_not_read_checks(&said));
        }
    }
    Vec::new()
}
