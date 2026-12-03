#![allow(non_snake_case, reason = "tests are named <feature>__<what they check>")]

use http::test_server::{Answer, TestServer, answer};
use http::{Cancel, Http, Proxies};
use model::github::{GitHubRepo, ThreadSide, Token};

use super::{ReviewRequest, parse_review_comments, read_review_comments};

/// A comment of an answer of GitHub.
fn comment(author: Option<&str>, body: &str, date: &str) -> String {
    let author = author.map_or_else(|| String::from("null"), |login| format!("{{\"login\": \"{login}\"}}"));
    format!(
        "{{\"author\": {author}, \"body\": \"{body}\", \"createdAt\": \"{date}\", \"url\": \
         \"https://github.com/owner/app/pull/3#discussion_r{}\"}}",
        body.len()
    )
}

/// A thread of an answer: its lines, its side, whether it is resolved, its hunk and its comments.
fn thread((line, original): (&str, u64), side: &str, is_resolved: bool, hunk: &str, comments: &[String]) -> String {
    format!(
        "{{\"isResolved\": {is_resolved}, \"isOutdated\": {}, \"path\": \"src/parser.rs\", \"line\": {line}, \
         \"originalLine\": {original}, \"diffSide\": \"{side}\", \"first\": {{\"nodes\": [{{\"diffHunk\": \"{hunk}\"}}]}}, \
         \"comments\": {{\"nodes\": [{}]}}}}",
        line == "null",
        comments.join(", ")
    )
}

fn answer_of(threads: &[String]) -> String {
    let commits = ["a", "b"]
        .map(|digit| format!("{{\"commit\": {{\"oid\": \"{}\"}}}}", digit.repeat(40)))
        .join(", ");
    format!(
        "{{\"data\": {{\"repository\": {{\"pullRequest\": {{\"commits\": {{\"nodes\": [{commits}]}}, \"reviewThreads\": \
         {{\"nodes\": [{}]}}}}}}}}}}",
        threads.join(", ")
    )
}

fn request() -> ReviewRequest {
    ReviewRequest {
        repository: GitHubRepo {
            owner: String::from("owner"),
            repo: String::from("app"),
        },
        number: 3,
        token: Token(String::from("ghp_secret")),
        cancel: Cancel::new(),
    }
}

fn http_to(server: &TestServer) -> Http {
    Http::new(TestServer::trust(), Proxies::none()).with_address("api.github.com", 443, server.address())
}

/// The hunk a comment on `    let total = a + b;` was written on, as JSON writes it.
const HUNK: &str = "@@ -10,2 +10,3 @@ fn sum() {\\n     let a = 1;\\n+    let total = a + b;";

#[test]
fn github_read_review_comments__a_thread_of_two_comments_with_its_line_its_text_and_the_commits() {
    let comments = [
        comment(Some("ada"), "Why not checked_add?", "2026-11-30T10:15:00Z"),
        comment(None, "Done.", "1970-01-02T00:00:01Z"),
    ];
    let body = answer_of(&[thread(("12", 12), "RIGHT", false, HUNK, &comments)]);
    let review = parse_review_comments(body.as_bytes()).unwrap();
    let commits: Vec<&str> = review.commits.iter().map(model::CommitId::as_str).collect();
    assert_eq!(commits, ["a".repeat(40), "b".repeat(40)]);
    assert_eq!(review.threads.len(), 1);
    let thread = &review.threads[0];
    assert_eq!(
        (thread.path.as_str(), thread.side, thread.line),
        ("src/parser.rs", ThreadSide::New, 12)
    );
    assert_eq!(thread.line_text, "    let total = a + b;");
    assert!(!thread.is_resolved && !thread.is_outdated);
    let said: Vec<(&str, &str, i64)> = thread
        .comments
        .iter()
        .map(|comment| (comment.author.as_str(), comment.body.as_str(), comment.created_at.0))
        .collect();
    assert_eq!(
        said,
        [
            ("ada", "Why not checked_add?", 1_796_033_700),
            ("ghost", "Done.", 86_401)
        ]
    );
    assert!(
        thread.comments[0]
            .url
            .starts_with("https://github.com/owner/app/pull/3#discussion_r")
    );
}

#[test]
fn github_read_review_comments__an_outdated_thread_one_of_the_old_side_and_a_resolved_one() {
    let said = [comment(Some("ada"), "Old.", "2026-11-30T10:15:00Z")];
    let removed = "@@ -7,1 +7,0 @@\\n-old();\\n\\\\ No newline at end of file";
    let body = answer_of(&[
        thread(("null", 7), "RIGHT", false, HUNK, &said),
        thread(("7", 7), "LEFT", true, removed, &said),
        thread(("9", 9), "RIGHT", false, HUNK, &[]),
    ]);
    let review = parse_review_comments(body.as_bytes()).unwrap();
    assert_eq!(review.threads.len(), 2, "a thread with no comment is left out");
    let outdated = &review.threads[0];
    assert_eq!((outdated.line, outdated.is_outdated), (7, true));
    let old = &review.threads[1];
    assert_eq!((old.side, old.is_resolved), (ThreadSide::Old, true));
    assert_eq!(
        old.line_text, "old();",
        "the line that says the file has no last newline is no line"
    );
}

#[test]
fn github_read_review_comments__one_post_with_the_number_among_its_variables_and_the_token_in_a_header_only() {
    let body = answer_of(&[]);
    let server = TestServer::secure(vec![Answer::Bytes(answer("200 OK", &[], body.as_bytes()))]);
    let review = read_review_comments(&http_to(&server), &request()).unwrap();
    assert_eq!((review.commits.len(), review.threads.len()), (2, 0));
    let received = server.received();
    assert_eq!(received.len(), 1);
    let sent = received.first().unwrap();
    assert_eq!(sent.request_line(), "POST /graphql HTTP/1.1");
    assert_eq!(sent.header("host").as_deref(), Some("api.github.com"));
    assert_eq!(sent.header("authorization").as_deref(), Some("Bearer ghp_secret"));
    let text = std::str::from_utf8(&sent.body).unwrap();
    assert!(!text.contains("ghp_secret"));
    let sent_body = json::parse(text).unwrap();
    let variables = sent_body.get("variables").unwrap();
    assert_eq!(
        variables
            .get("number")
            .and_then(json::Value::as_number)
            .and_then(json::Number::as_u64),
        Some(3)
    );
    assert_eq!(variables.get("owner").and_then(json::Value::as_str), Some("owner"));
    let query = sent_body.get("query").and_then(json::Value::as_str).unwrap();
    assert!(query.contains("pullRequest(number: $number)") && query.contains("reviewThreads(first: 100)"));
}

#[test]
fn github_read_review_comments__an_answer_with_errors_gives_the_message_of_the_first() {
    let server = TestServer::secure(vec![
        Answer::Bytes(answer(
            "200 OK",
            &[],
            br#"{"errors":[{"message":"Could not resolve to a PullRequest with the number of 3."}]}"#,
        )),
        Answer::Bytes(answer("401 Unauthorized", &[], b"{}")),
    ]);
    let refused = read_review_comments(&http_to(&server), &request()).unwrap_err();
    assert_eq!(
        refused.to_string(),
        "Could not resolve to a PullRequest with the number of 3."
    );
    let unauthorized = read_review_comments(&http_to(&server), &request()).unwrap_err();
    assert!(unauthorized.is_unauthorized());
}
