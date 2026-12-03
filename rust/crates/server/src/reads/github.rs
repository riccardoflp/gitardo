//! The reads of GitHub that version 1.21 adds for milestone M58: how the checks of some commits went
//! (`github.read-commit-checks`) and the review comments of a pull request (`github.read-review-comments`), each read
//! with the token VS Code keeps, which the extension is asked for without asking the user to sign in.

use engine::github::{ChecksRequest, GitHubError, ReviewRequest, read_commit_checks, read_review_comments};
use http::{Cancel, Http};
use model::CommitId;
use model::github::{GitHubRepo, Token, detect_remote};
use protocol::reads::{CommitChecksJson, CommitChecksParams, ReviewCommentsJson, ReviewCommentsParams};
use protocol::rpc::{ResponseError, codes};
use serde_json::Value;

use super::Reading;
use crate::session::json;

/// Why GitHub is not asked, or what it is asked with.
enum Access {
    /// The main remote is not on GitHub.
    NotOnGitHub,
    /// The host gave no token.
    NoToken,
    /// The client of the system could not be made: what it said.
    Failed(String),
    /// The repository on GitHub, the token and the client.
    Ready(Box<(GitHubRepo, Token, Http)>),
}

/// The repository on GitHub of the main remote, the token of the host and the client of the system.
fn access(reading: &Reading<'_>) -> Result<Access, ResponseError> {
    let remotes = super::hosting::remotes(reading)?;
    let Some(repository) = detect_remote(&remotes) else {
        return Ok(Access::NotOnGitHub);
    };
    let Some(token) = super::repository::token_of(reading, "github.com")? else {
        return Ok(Access::NoToken);
    };
    Ok(match super::repository::system_http(reading) {
        Ok(http) => Access::Ready(Box::new((repository, token, http))),
        Err(message) => Access::Failed(message),
    })
}

/// What cancels a request: the token of the read.
fn cancel_of(reading: &Reading<'_>) -> Cancel {
    let cancel = reading.cancel.clone();
    Cancel::following(move || cancel.is_cancelled())
}

/// What a request that failed answers: that the read was cancelled, or what GitHub said and whether it refused the
/// token.
fn failure(reading: &Reading<'_>, error: &GitHubError) -> Result<(String, bool), ResponseError> {
    if reading.cancel.is_cancelled() {
        return Err(ResponseError::new(codes::CANCELLED, "The read was cancelled."));
    }
    Ok((error.to_string(), error.is_unauthorized()))
}

/// `read/github.read-commit-checks`: how the checks of some commits went on GitHub, each check by its name.
pub fn commit_checks(reading: &Reading<'_>, params: &CommitChecksParams) -> Result<Value, ResponseError> {
    let (repository, token, http) = match access(reading)? {
        Access::NotOnGitHub => return json(&CommitChecksJson::NotOnGitHub),
        Access::NoToken => return json(&CommitChecksJson::NoToken),
        Access::Failed(message) => {
            return json(&CommitChecksJson::Failed {
                message,
                is_unauthorized: false,
            });
        }
        Access::Ready(ready) => *ready,
    };
    let request = ChecksRequest {
        repository,
        commits: params.commits.iter().filter_map(|text| CommitId::parse(text)).collect(),
        token,
        cancel: cancel_of(reading),
    };
    match read_commit_checks(&http, &request) {
        Ok(checks) => json(&CommitChecksJson::from(&checks)),
        Err(error) => {
            let (message, is_unauthorized) = failure(reading, &error)?;
            json(&CommitChecksJson::Failed {
                message,
                is_unauthorized,
            })
        }
    }
}

/// `read/github.read-review-comments`: the threads of review comments of a pull request, and its commits.
pub fn review_comments(reading: &Reading<'_>, params: &ReviewCommentsParams) -> Result<Value, ResponseError> {
    let (repository, token, http) = match access(reading)? {
        Access::NotOnGitHub => return json(&ReviewCommentsJson::NotOnGitHub),
        Access::NoToken => return json(&ReviewCommentsJson::NoToken),
        Access::Failed(message) => {
            return json(&ReviewCommentsJson::Failed {
                message,
                is_unauthorized: false,
            });
        }
        Access::Ready(ready) => *ready,
    };
    let request = ReviewRequest {
        repository,
        number: params.number,
        token,
        cancel: cancel_of(reading),
    };
    match read_review_comments(&http, &request) {
        Ok(review) => json(&ReviewCommentsJson::from(&review)),
        Err(error) => {
            let (message, is_unauthorized) = failure(reading, &error)?;
            json(&ReviewCommentsJson::Failed {
                message,
                is_unauthorized,
            })
        }
    }
}
