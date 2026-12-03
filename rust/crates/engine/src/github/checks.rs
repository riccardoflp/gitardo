//! The checks of commits on GitHub, each check by its name (`github.read-commit-checks`): one request for up to 50
//! commits, each asked by its hash under a name of its own.

use std::fmt::Write as _;

use http::{Cancel, Http};
use json::Value;
use model::CommitId;
use model::github::{CHECKS_PER_REQUEST, CheckRun, CheckState, ChecksOfCommit, CommitChecks, GitHubRepo, Token};

use super::{Asked, GitHubError, answer_of, post, query_body};

/// What is asked of each commit: what its checks say together, and the first 50 of them, check runs and commit
/// statuses, each with its name, how it went and its page.
const FRAGMENT: &str = "fragment checks on Commit { statusCheckRollup { state contexts(first: 50) { nodes { __typename \
... on CheckRun { name status conclusion detailsUrl } ... on StatusContext { context state targetUrl } } } } }";

/// Whose checks are read, with what.
#[derive(Debug, Clone)]
pub struct ChecksRequest {
    /// The repository on GitHub of the main remote.
    pub repository: GitHubRepo,
    /// The commits: the first 50 are asked.
    pub commits: Vec<CommitId>,
    /// The token it is read with.
    pub token: Token,
    /// What cancels the request.
    pub cancel: Cancel,
}

/// The query that asks the checks of some commits, the first 50 of them: each is `c<i>: object(oid: "<hash>")` of the
/// repository, by its place among them.
#[must_use]
pub fn checks_query(commits: &[CommitId]) -> String {
    let mut query = String::from("query($owner: String!, $repo: String!) { repository(owner: $owner, name: $repo) {");
    for (place, commit) in commits.iter().take(CHECKS_PER_REQUEST).enumerate() {
        // A hash is hexadecimal digits only (`CommitId`), so it is written in the query as it is.
        let _ = write!(query, " c{place}: object(oid: \"{commit}\") {{ ...checks }}");
    }
    query.push_str(" } } ");
    query.push_str(FRAGMENT);
    query
}

/// How the checks of some commits went on GitHub, each check by its name: one `POST` to the GraphQL API, with the
/// token in the `Authorization` header only, for the first 50 commits of the request.
///
/// Feature: github.read-commit-checks
///
/// # Errors
///
/// When the request fails, GitHub answers a status that is not 2xx or with errors and nothing else, or the answer
/// cannot be read.
pub fn read_commit_checks(http: &Http, request: &ChecksRequest) -> Result<CommitChecks, GitHubError> {
    if request.commits.is_empty() {
        return Ok(CommitChecks::default());
    }
    let asked = Asked {
        token: &request.token,
        cancel: &request.cancel,
    };
    let query = checks_query(&request.commits);
    let body = post(http, &asked, &query_body(&query, &request.repository, &[]))?;
    parse_commit_checks(&body, &request.commits)
}

/// The checks of an answer of GitHub, for the commits asked, in the order they were asked: each has an answer, with
/// no state and no check when GitHub does not have the commit or ran nothing on it.
///
/// # Errors
///
/// When the answer has errors and no repository, or is not what was asked for.
pub fn parse_commit_checks(body: &[u8], commits: &[CommitId]) -> Result<CommitChecks, GitHubError> {
    let (answer, refused) = answer_of(body)?;
    let Some(repository) = answer.get("data").and_then(|data| data.get("repository")) else {
        return Err(match refused {
            Some(message) => GitHubError::Refused(message),
            None => GitHubError::Unreadable(String::from("it has no repository")),
        });
    };
    let mut checks = CommitChecks::default();
    for (place, commit) in commits.iter().take(CHECKS_PER_REQUEST).enumerate() {
        let rollup = repository
            .get(&format!("c{place}"))
            .and_then(|object| object.get("statusCheckRollup"));
        let of_commit = rollup.map(checks_of_commit).unwrap_or_default();
        let _first = checks.by_commit.entry(commit.clone()).or_insert(of_commit);
    }
    Ok(checks)
}

/// What a `statusCheckRollup` says: the state of the checks together, and each of them.
fn checks_of_commit(rollup: &Value) -> ChecksOfCommit {
    let nodes = rollup
        .get("contexts")
        .and_then(|contexts| contexts.get("nodes"))
        .and_then(Value::as_array)
        .unwrap_or_default();
    ChecksOfCommit {
        state: rollup.get("state").and_then(Value::as_str).and_then(super::checks),
        runs: nodes.iter().filter_map(check_run).collect(),
    }
}

/// A check of the answer: a check run by its name, or a commit status by its context; none when it has no name.
fn check_run(node: &Value) -> Option<CheckRun> {
    let text = |name: &str| node.get(name).and_then(Value::as_str);
    let page = |name: &str| text(name).filter(|url| url.starts_with("https://")).map(str::to_owned);
    if let Some(context) = text("context") {
        return Some(CheckRun {
            name: context.to_owned(),
            state: match text("state") {
                Some("SUCCESS") => CheckState::Passed,
                Some("FAILURE" | "ERROR") => CheckState::Failed,
                // `PENDING` and `EXPECTED`, and a state GitHub adds later, are not over.
                _ => CheckState::Running,
            },
            url: page("targetUrl"),
        });
    }
    let state = if text("status") == Some("COMPLETED") {
        match text("conclusion") {
            Some("SUCCESS") => CheckState::Passed,
            Some("NEUTRAL" | "SKIPPED") => CheckState::Skipped,
            // `FAILURE`, `CANCELLED`, `TIMED_OUT`, `ACTION_REQUIRED`, `STARTUP_FAILURE` and `STALE` did not pass.
            _ => CheckState::Failed,
        }
    } else {
        CheckState::Running
    };
    Some(CheckRun {
        name: text("name")?.to_owned(),
        state,
        url: page("detailsUrl"),
    })
}
