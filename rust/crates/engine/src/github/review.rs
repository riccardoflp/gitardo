//! The review comments of a pull request on GitHub, in threads, each with the line it is about, and the commits of
//! the pull request (`github.read-review-comments`).

use http::{Cancel, Http};
use json::Value;
use model::github::{GitHubRepo, ReviewComment, ReviewComments, ReviewThread, ThreadSide, Token};
use model::{CommitId, Timestamp};

use super::{Asked, GitHubError, answer_of, post, query_body};

/// What is asked of GitHub: the first 250 commits of the pull request, and its first 100 threads of review comments,
/// each with whether it is resolved or outdated, its file, its line, its side, the hunk its first comment was written
/// on and its first 30 comments.
pub const REVIEW_QUERY: &str = "query($owner: String!, $repo: String!, $number: Int!) { repository(owner: $owner, \
name: $repo) { pullRequest(number: $number) { commits(first: 250) { nodes { commit { oid } } } reviewThreads(first: \
100) { nodes { isResolved isOutdated path line originalLine diffSide first: comments(first: 1) { nodes { diffHunk } } \
comments(first: 30) { nodes { author { login } body createdAt url } } } } } } }";

/// Whose review comments are read, with what.
#[derive(Debug, Clone)]
pub struct ReviewRequest {
    /// The repository on GitHub of the main remote.
    pub repository: GitHubRepo,
    /// The number of the pull request.
    pub number: u64,
    /// The token it is read with.
    pub token: Token,
    /// What cancels the request.
    pub cancel: Cancel,
}

/// The threads of review comments of a pull request and its commits: one `POST` of [`REVIEW_QUERY`] to the GraphQL
/// API, with the token in the `Authorization` header only.
///
/// Feature: github.read-review-comments
///
/// # Errors
///
/// When the request fails, GitHub answers a status that is not 2xx or with errors, or the answer cannot be read.
pub fn read_review_comments(http: &Http, request: &ReviewRequest) -> Result<ReviewComments, GitHubError> {
    let asked = Asked {
        token: &request.token,
        cancel: &request.cancel,
    };
    let number = [("number", Value::from(request.number))];
    let body = post(http, &asked, &query_body(REVIEW_QUERY, &request.repository, &number))?;
    parse_review_comments(&body)
}

/// The threads and the commits of an answer of GitHub; a thread with no comment, no line or no file is left out.
///
/// # Errors
///
/// When the answer has errors, or is not what was asked for.
pub fn parse_review_comments(body: &[u8]) -> Result<ReviewComments, GitHubError> {
    let (answer, refused) = answer_of(body)?;
    if let Some(message) = refused {
        return Err(GitHubError::Refused(message));
    }
    let pull_request = answer
        .get("data")
        .and_then(|data| data.get("repository"))
        .and_then(|repository| repository.get("pullRequest"))
        .filter(|pull_request| !pull_request.is_null())
        .ok_or_else(|| GitHubError::Unreadable(String::from("it has no pull request")))?;
    let nodes = |name: &str| {
        pull_request
            .get(name)
            .and_then(|list| list.get("nodes"))
            .and_then(Value::as_array)
            .unwrap_or_default()
    };
    let commits = nodes("commits")
        .iter()
        .filter_map(|node| node.get("commit")?.get("oid")?.as_str())
        .filter_map(CommitId::parse)
        .collect();
    let threads = nodes("reviewThreads").iter().filter_map(thread).collect();
    Ok(ReviewComments { commits, threads })
}

/// A thread of the answer; none when it has no comment, no line or no file.
fn thread(node: &Value) -> Option<ReviewThread> {
    let nodes_of = |name: &str| {
        node.get(name)
            .and_then(|list| list.get("nodes"))
            .and_then(Value::as_array)
            .unwrap_or_default()
    };
    let line = |name: &str| node.get(name).and_then(Value::as_number).and_then(json::Number::as_u64);
    let hunk = nodes_of("first").first()?.get("diffHunk")?.as_str()?;
    let comments: Vec<ReviewComment> = nodes_of("comments").iter().filter_map(comment).collect();
    if comments.is_empty() {
        return None;
    }
    Some(ReviewThread {
        path: node.get("path")?.as_str().filter(|path| !path.is_empty())?.to_owned(),
        side: match node.get("diffSide").and_then(Value::as_str) {
            Some("LEFT") => ThreadSide::Old,
            _ => ThreadSide::New,
        },
        line: usize::try_from(line("line").or_else(|| line("originalLine"))?).ok()?,
        line_text: commented_line(hunk).to_owned(),
        is_resolved: node.get("isResolved").and_then(Value::as_bool).unwrap_or(false),
        is_outdated: node.get("isOutdated").and_then(Value::as_bool).unwrap_or(false),
        comments,
    })
}

/// A comment of the answer; none when it has no text or no address.
fn comment(node: &Value) -> Option<ReviewComment> {
    let text = |name: &str| node.get(name).and_then(Value::as_str);
    let author = node
        .get("author")
        .and_then(|author| author.get("login"))
        .and_then(Value::as_str)
        .unwrap_or("ghost");
    Some(ReviewComment {
        author: author.to_owned(),
        body: text("body")?.to_owned(),
        created_at: Timestamp(text("createdAt").and_then(seconds_of).unwrap_or(0)),
        url: text("url").filter(|url| url.starts_with("https://"))?.to_owned(),
    })
}

/// The line a comment was written on: the last line of its hunk, without the character that says whether the line
/// was added, removed or left.
fn commented_line(hunk: &str) -> &str {
    let last = hunk
        .lines()
        .rev()
        .find(|line| !line.starts_with('\\'))
        .unwrap_or_default();
    let mut characters = last.chars();
    let _sign = characters.next();
    characters.as_str()
}

/// A date of GitHub, `2026-11-30T10:15:00Z`, as seconds since 1970; none when it is not written so.
fn seconds_of(date: &str) -> Option<i64> {
    let number = |range: std::ops::Range<usize>| date.get(range)?.parse::<i64>().ok();
    let (year, month, day) = (number(0..4)?, number(5..7)?, number(8..10)?);
    let (hour, minute, second) = (number(11..13)?, number(14..16)?, number(17..19)?);
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) || !date.ends_with('Z') {
        return None;
    }
    // The days from 1970 of a date of the Gregorian calendar, counted in years that start in March, so that the day
    // a leap year adds is the last of its year.
    let shifted_year = if month <= 2 { year - 1 } else { year };
    let era = shifted_year.div_euclid(400);
    let year_of_era = shifted_year.rem_euclid(400);
    let day_of_year = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    let days = era * 146_097 + day_of_era - 719_468;
    Some(days * 86_400 + hour * 3_600 + minute * 60 + second)
}
