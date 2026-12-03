//! The words of the pull requests of GitHub (`github.load-pull-requests`, `github.read-pull-requests`,
//! `graph.pull-request-badge`, `github.open-pull-request`, `github.offer-after-push`), and of the merge requests of a
//! GitLab (`hosting.load-merge-requests`, `hosting.read-merge-requests`).

use model::hosting::HostingService;

/// The entry of the **…** menu that loads the pull requests.
pub const LOAD_PULL_REQUESTS: &str = "Load pull requests from GitHub";
/// The command of Quick search that loads the pull requests.
pub const SIGN_IN: &str = "Sign in to GitHub";
/// What the Activity tab says while the pull requests are read.
pub const READING_PULL_REQUESTS: &str = "Reading the pull requests from GitHub";
/// What the Activity tab says while the merge requests of a GitLab are read.
pub const READING_MERGE_REQUESTS: &str = "Reading the merge requests from GitLab";
/// The entry of the **…** menu that loads the merge requests of a GitLab (`hosting.load-merge-requests`).
pub const LOAD_MERGE_REQUESTS: &str = "Load merge requests from GitLab";
/// The command of Quick search that loads the merge requests of a GitLab.
pub const SIGN_IN_TO_GITLAB: &str = "Sign in to GitLab";
/// The entry that checks out a pull request: **Check out a pull request…**, **Check out a merge request…** on GitLab.
#[must_use]
pub fn check_out_pull_request(service: HostingService) -> &'static str {
    if service.has_merge_requests() {
        CHECK_OUT_MERGE_REQUEST
    } else {
        CHECK_OUT_PULL_REQUEST
    }
}

/// **Check out a pull request…** (`hosting.checkout-pull-request`).
pub const CHECK_OUT_PULL_REQUEST: &str = "Check out a pull request\u{2026}";

/// **Check out a merge request…** (`hosting.checkout-pull-request`), on GitLab.
pub const CHECK_OUT_MERGE_REQUEST: &str = "Check out a merge request\u{2026}";

/// The entry of the menu of a remote branch whose label shows a pull request: **Check out pull request #12**,
/// **Check out merge request !12** on GitLab.
#[must_use]
pub fn check_out_this_pull_request(service: HostingService, number: u64) -> String {
    format!("Check out {} {}", service.pull_request_words(), service.number(number))
}

/// The line under the tooltip of a badge: **Click to open it on GitHub**.
#[must_use]
pub fn click_to_open(service: HostingService) -> String {
    format!("Click to open it on {}", service.name())
}

/// What is said, or logged, when the pull requests could not be read: `Could not read pull requests. GitHub answered
/// 401 Unauthorized`.
#[must_use]
pub fn could_not_read(said: &str) -> String {
    format!("Could not read pull requests. {said}")
}

/// What is said, or logged, when the merge requests of a GitLab could not be read: `Could not read merge requests.
/// GitLab answered 401 Unauthorized`.
#[must_use]
pub fn could_not_read_merge_requests(said: &str) -> String {
    format!("Could not read merge requests. {said}")
}

/// What is said when the browser of the system could not open a pull request.
#[must_use]
pub fn could_not_open(said: &str) -> String {
    format!("Could not open the browser. {said}")
}

/// The first line of the tooltip of a badge: `Pull request #12: Add the parser · checks passed`; on GitLab `Merge
/// request !12: Add the parser · pipeline passed`.
#[must_use]
pub fn badge_tooltip(service: HostingService, pull_request: &model::github::PullRequest) -> String {
    let kind = match (pull_request.is_draft, service.has_merge_requests()) {
        (true, true) => "Draft merge request",
        (false, true) => "Merge request",
        (true, false) => "Draft pull request",
        (false, false) => "Pull request",
    };
    let what = if service.has_merge_requests() {
        "pipeline"
    } else {
        "checks"
    };
    let checks = match pull_request.checks {
        Some(model::github::Checks::Passed) => format!(" \u{b7} {what} passed"),
        Some(model::github::Checks::Failed) => format!(" \u{b7} {what} failed"),
        Some(model::github::Checks::Running) => format!(" \u{b7} {what} running"),
        None => String::new(),
    };
    let number = service.number(pull_request.number);
    format!("{kind} {number}: {}{checks}", pull_request.title)
}

/// The text of a badge: `#12`, `!12` on GitLab.
#[must_use]
pub fn badge_text(service: HostingService, number: u64) -> String {
    service.number(number)
}

/// What the Activity tab says while the checks of commits are read (`github.read-commit-checks`).
pub const READING_CHECKS: &str = "Reading the checks from GitHub";
/// The name of the line of the checks of a commit in the inspector (`github.checks-in-details`).
pub const CHECKS: &str = "Checks";
/// The tooltip of a check that has a page.
pub const OPEN_CHECK: &str = "Open it on GitHub";

/// What is logged when the checks could not be read: `Could not read the checks. GitHub answered 403 Forbidden`.
#[must_use]
pub fn could_not_read_checks(said: &str) -> String {
    format!("Could not read the checks. {said}")
}

/// The count of each state that has some, those that failed first: `1 failed, 1 running, 3 passed`; with no check
/// listed, what they say together.
#[must_use]
pub fn checks_summary(checks: &model::github::ChecksOfCommit) -> String {
    let counts = checks.counts();
    let parts: Vec<String> = [
        (counts.failed, "failed"),
        (counts.running, "running"),
        (counts.passed, "passed"),
        (counts.skipped, "skipped"),
    ]
    .iter()
    .filter(|(count, _)| *count > 0)
    .map(|(count, state)| format!("{count} {state}"))
    .collect();
    if !parts.is_empty() {
        return parts.join(", ");
    }
    match checks.state {
        Some(model::github::Checks::Passed) => String::from("passed"),
        Some(model::github::Checks::Failed) => String::from("failed"),
        Some(model::github::Checks::Running) => String::from("running"),
        None => String::from("none"),
    }
}

/// The hint of the mark of a commit: `Checks on GitHub: 1 failed, 3 passed`.
#[must_use]
pub fn checks_hint(checks: &model::github::ChecksOfCommit) -> String {
    format!("Checks on GitHub: {}", checks_summary(checks))
}

/// A check as a screen reader says it: `build: failed`.
#[must_use]
pub fn check_line(run: &model::github::CheckRun) -> String {
    let state = match run.state {
        model::github::CheckState::Failed => "failed",
        model::github::CheckState::Running => "running",
        model::github::CheckState::Passed => "passed",
        model::github::CheckState::Skipped => "skipped",
    };
    format!("{}: {state}", run.name)
}

/// The last line of the checks when not all are listed: `and 2 more`.
#[must_use]
pub fn and_more_checks(count: usize) -> String {
    format!("and {count} more")
}

/// What the Activity tab says while the review comments of a pull request are read
/// (`github.read-review-comments`).
pub const READING_REVIEW_COMMENTS: &str = "Reading the review comments from GitHub";
/// What the hint of a thread says first when it is resolved.
pub const RESOLVED: &str = "Resolved";
/// What the hint of a thread says first when GitHub says its line changed since.
pub const OUTDATED: &str = "Outdated";
/// The last line of the hint of the mark of a line.
pub const CLICK_TO_OPEN_THREAD: &str = "Click to open it on GitHub";
/// How many lines of a comment its hint says.
pub const COMMENT_LINES: usize = 12;

/// What is logged when the review comments could not be read: `Could not read the review comments. GitHub answered
/// 403 Forbidden`.
#[must_use]
pub fn could_not_read_review_comments(said: &str) -> String {
    format!("Could not read the review comments. {said}")
}

/// The hint of the mark of a line: each thread, **Resolved** or **Outdated** first when it is, then each comment as
/// `<author> · <date>` with the first lines of its text under it; then **Click to open it on GitHub**.
#[must_use]
pub fn review_hint(threads: &[&model::github::ReviewThread]) -> String {
    let mut lines: Vec<String> = Vec::new();
    for thread in threads {
        let state: Vec<&str> = [(thread.is_resolved, RESOLVED), (thread.is_outdated, OUTDATED)]
            .iter()
            .filter(|(is_so, _)| *is_so)
            .map(|(_, said)| *said)
            .collect();
        if !state.is_empty() {
            lines.push(state.join(" \u{b7} "));
        }
        for comment in &thread.comments {
            let date = crate::text::dates::full_date(comment.created_at.0);
            lines.push(format!("{} \u{b7} {date}", comment.author));
            let text: Vec<&str> = comment.body.lines().collect();
            lines.extend(text.iter().take(COMMENT_LINES).map(|line| (*line).to_owned()));
            if text.len() > COMMENT_LINES {
                lines.push(String::from("\u{2026}"));
            }
            lines.push(String::new());
        }
    }
    lines.push(String::from(CLICK_TO_OPEN_THREAD));
    lines.join("\n")
}
