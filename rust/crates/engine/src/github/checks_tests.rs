#![allow(non_snake_case, reason = "tests are named <feature>__<what they check>")]

use http::test_server::{Answer, TestServer, answer};
use http::{Cancel, Http, Proxies};
use model::CommitId;
use model::github::{CheckState, Checks, GitHubRepo, Token};

use super::{ChecksRequest, parse_commit_checks, read_commit_checks};

/// The hash of a commit of the tests: 40 times a digit.
fn commit(digit: char) -> CommitId {
    CommitId::parse(&digit.to_string().repeat(40)).unwrap()
}

/// A check run of an answer of GitHub.
fn check_run(name: &str, status: &str, conclusion: Option<&str>) -> String {
    let conclusion = conclusion.map_or_else(|| String::from("null"), |conclusion| format!("\"{conclusion}\""));
    format!(
        "{{\"__typename\": \"CheckRun\", \"name\": \"{name}\", \"status\": \"{status}\", \"conclusion\": {conclusion}, \
         \"detailsUrl\": \"https://github.com/owner/app/runs/{name}\"}}"
    )
}

/// A commit of an answer, with the state of its checks and each of them.
fn rollup(state: &str, nodes: &[String]) -> String {
    format!(
        "{{\"statusCheckRollup\": {{\"state\": \"{state}\", \"contexts\": {{\"nodes\": [{}]}}}}}}",
        nodes.join(", ")
    )
}

/// An answer with what GitHub says of each commit asked, in order: `null` for one it does not have.
fn answer_of(commits: &[String]) -> String {
    let members: Vec<String> = commits
        .iter()
        .enumerate()
        .map(|(place, commit)| format!("\"c{place}\": {commit}"))
        .collect();
    format!("{{\"data\": {{\"repository\": {{{}}}}}}}", members.join(", "))
}

fn request(commits: Vec<CommitId>) -> ChecksRequest {
    ChecksRequest {
        repository: GitHubRepo {
            owner: String::from("owner"),
            repo: String::from("app"),
        },
        commits,
        token: Token(String::from("ghp_secret")),
        cancel: Cancel::new(),
    }
}

/// What reaches `api.github.com` goes to the server of the test, which answers for it over TLS.
fn http_to(server: &TestServer) -> Http {
    Http::new(TestServer::trust(), Proxies::none()).with_address("api.github.com", 443, server.address())
}

#[test]
fn github_read_commit_checks__passed_with_its_names_failed_and_a_commit_github_does_not_have() {
    let passed = rollup(
        "SUCCESS",
        &[
            check_run("build", "COMPLETED", Some("SUCCESS")),
            check_run("test", "COMPLETED", Some("SUCCESS")),
        ],
    );
    let failed = rollup("FAILURE", &[check_run("lint", "COMPLETED", Some("FAILURE"))]);
    let body = answer_of(&[passed, failed, String::from("null")]);
    let commits = [commit('a'), commit('b'), commit('c')];
    let checks = parse_commit_checks(body.as_bytes(), &commits).unwrap();
    let first = &checks.by_commit[&commit('a')];
    assert_eq!(first.state, Some(Checks::Passed));
    let names: Vec<&str> = first.runs.iter().map(|run| run.name.as_str()).collect();
    assert_eq!(names, ["build", "test"]);
    assert_eq!(
        first.runs[0].url.as_deref(),
        Some("https://github.com/owner/app/runs/build")
    );
    let second = &checks.by_commit[&commit('b')];
    assert_eq!(
        (second.state, second.runs[0].state),
        (Some(Checks::Failed), CheckState::Failed)
    );
    let third = &checks.by_commit[&commit('c')];
    assert_eq!((third.state, third.runs.len()), (None, 0));
}

#[test]
fn github_read_commit_checks__a_check_run_that_runs_one_that_did_not_pass_and_one_skipped() {
    let nodes = [
        check_run("running", "IN_PROGRESS", None),
        check_run("queued", "QUEUED", None),
        check_run("timed-out", "COMPLETED", Some("TIMED_OUT")),
        check_run("cancelled", "COMPLETED", Some("CANCELLED")),
        check_run("skipped", "COMPLETED", Some("SKIPPED")),
        check_run("neutral", "COMPLETED", Some("NEUTRAL")),
    ];
    let body = answer_of(&[rollup("PENDING", &nodes)]);
    let checks = parse_commit_checks(body.as_bytes(), &[commit('a')]).unwrap();
    let of_commit = &checks.by_commit[&commit('a')];
    assert_eq!(of_commit.state, Some(Checks::Running));
    let states: Vec<CheckState> = of_commit.runs.iter().map(|run| run.state).collect();
    let (failed, running, skipped) = (CheckState::Failed, CheckState::Running, CheckState::Skipped);
    assert_eq!(states, [running, running, failed, failed, skipped, skipped]);
    let counts = of_commit.counts();
    assert_eq!(
        (counts.failed, counts.running, counts.passed, counts.skipped),
        (2, 2, 0, 2)
    );
    assert_eq!(
        of_commit.listed()[0].name,
        "timed-out",
        "those that failed are listed first"
    );
}

#[test]
fn github_read_commit_checks__a_commit_status_is_listed_by_its_context_with_its_target() {
    let status = |context: &str, state: &str, target: &str| {
        format!(
            "{{\"__typename\": \"StatusContext\", \"context\": \"{context}\", \"state\": \"{state}\", \"targetUrl\": \
             \"{target}\"}}"
        )
    };
    let nodes = [
        status("ci/deploy", "SUCCESS", "https://ci.example.test/1"),
        status("ci/legacy", "ERROR", "javascript:alert(1)"),
        status("ci/wait", "PENDING", ""),
    ];
    let body = answer_of(&[rollup("FAILURE", &nodes)]);
    let checks = parse_commit_checks(body.as_bytes(), &[commit('a')]).unwrap();
    let runs = &checks.by_commit[&commit('a')].runs;
    assert_eq!(
        (runs[0].name.as_str(), runs[0].state, runs[0].url.as_deref()),
        ("ci/deploy", CheckState::Passed, Some("https://ci.example.test/1"))
    );
    assert_eq!(
        (runs[1].state, runs[1].url.as_deref()),
        (CheckState::Failed, None),
        "an address that is not https is no page"
    );
    assert_eq!(runs[2].state, CheckState::Running);
}

#[test]
fn github_read_commit_checks__one_post_with_the_token_in_a_header_only_for_the_first_50_commits() {
    let mut commits: Vec<CommitId> = (0..51)
        .map(|number| CommitId::parse(&format!("{number:040x}")).unwrap())
        .collect();
    let body = answer_of(&[rollup("SUCCESS", &[])]);
    let server = TestServer::secure(vec![Answer::Bytes(answer("200 OK", &[], body.as_bytes()))]);
    let checks = read_commit_checks(&http_to(&server), &request(commits.clone())).unwrap();
    assert_eq!(checks.by_commit.len(), 50, "each commit asked has an answer");
    let last = commits.pop().unwrap();
    assert!(!checks.by_commit.contains_key(&last), "the 51st commit is not asked");
    let received = server.received();
    assert_eq!(received.len(), 1);
    let sent = received.first().unwrap();
    assert_eq!(sent.request_line(), "POST /graphql HTTP/1.1");
    assert_eq!(sent.header("host").as_deref(), Some("api.github.com"));
    assert_eq!(sent.header("authorization").as_deref(), Some("Bearer ghp_secret"));
    let text = std::str::from_utf8(&sent.body).unwrap();
    assert!(!text.contains("ghp_secret"), "the token is in the header only");
    let sent_body = json::parse(text).unwrap();
    let query = sent_body.get("query").and_then(json::Value::as_str).unwrap();
    for commit in &commits {
        assert_eq!(query.matches(commit.as_str()).count(), 1, "{commit} is asked once");
    }
    assert!(!query.contains(last.as_str()));
    assert!(query.contains("c49: object(oid:") && !query.contains("c50:"));
    let variables = sent_body.get("variables").unwrap();
    assert_eq!(variables.get("owner").and_then(json::Value::as_str), Some("owner"));
    assert_eq!(variables.get("repo").and_then(json::Value::as_str), Some("app"));
}

#[test]
fn github_read_commit_checks__a_status_of_github_is_said_and_errors_with_no_data() {
    let server = TestServer::secure(vec![
        Answer::Bytes(answer("403 Forbidden", &[], b"{}")),
        Answer::Bytes(answer("200 OK", &[], br#"{"errors":[{"message":"Bad credentials"}]}"#)),
    ]);
    let forbidden = read_commit_checks(&http_to(&server), &request(vec![commit('a')])).unwrap_err();
    assert_eq!(forbidden.to_string(), "GitHub answered 403 Forbidden");
    let refused = read_commit_checks(&http_to(&server), &request(vec![commit('a')])).unwrap_err();
    assert_eq!(refused.to_string(), "Bad credentials");
    let none = read_commit_checks(&http_to(&server), &request(Vec::new())).unwrap();
    assert!(none.by_commit.is_empty(), "with no commit nothing is sent");
    assert_eq!(server.received().len(), 2);
}
