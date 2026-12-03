//! The checks of the commits on their rows and in the inspector (`github.check-mark`, `github.checks-in-details`):
//! asked for the rows the timeline drew once the pull requests are loaded, one request at a time, and what GitHub
//! said drawn. GitHub is the server of the test.

use app::store::{Message, State};
use engine::{GITHUB_TOKEN, SecretStore as _};
use http::test_server::{Answer, answer};
use model::github::{CheckRun, CheckState, Checks, ChecksOfCommit};
use platform::accesskit::{Role, TreeUpdate};
use render::ThemeName;
use views::Intent;
use views::github::{CheckMark, ChecksInDetails, check_mark_view, checks_in_details_view};
use views::graph::{GraphIntent, Selected, TimelineSwitch};

use super::super::inspector::row_id;
use super::super::support::{Window, find, has, run, says};
use super::{GitHubPlace, pull_request_12};

/// The hint of a commit with one check failed and one passed.
const FAILED_HINT: &str = "Checks on GitHub: 1 failed, 1 passed";

/// A window wide and tall enough for the inspector beside the timeline, with the lines of the checks.
const WITH_INSPECTOR: (u32, u32) = (1400, 700);

/// A check run of an answer of GitHub.
fn check_run(name: &str, conclusion: &str) -> String {
    format!(
        "{{\"__typename\": \"CheckRun\", \"name\": \"{name}\", \"status\": \"COMPLETED\", \"conclusion\": \
         \"{conclusion}\", \"detailsUrl\": \"https://github.com/owner/app/runs/{name}\"}}"
    )
}

/// GitHub's answer for the commits asked, in order: the state of the checks of each and its check runs, or `null`.
fn checks_answer(commits: &[Option<(&str, Vec<String>)>]) -> Answer {
    let members: Vec<String> = commits
        .iter()
        .enumerate()
        .map(|(place, commit)| match commit {
            Some((state, runs)) => format!(
                "\"c{place}\": {{\"statusCheckRollup\": {{\"state\": \"{state}\", \"contexts\": {{\"nodes\": [{}]}}}}}}",
                runs.join(", ")
            ),
            None => format!("\"c{place}\": null"),
        })
        .collect();
    let body = format!("{{\"data\": {{\"repository\": {{{}}}}}}}", members.join(", "));
    Answer::Bytes(answer("200 OK", &[], body.as_bytes()))
}

/// The checks of a commit that failed `lint` and passed `build`.
#[allow(
    clippy::unnecessary_wraps,
    reason = "an answer of the table, beside the commits GitHub does not have"
)]
fn failed() -> Option<(&'static str, Vec<String>)> {
    Some((
        "FAILURE",
        vec![check_run("build", "SUCCESS"), check_run("lint", "FAILURE")],
    ))
}

/// A window on a repository on GitHub with a second commit, the pull requests read with the kept token, and GitHub
/// answering the checks next.
fn loaded(checks: Vec<Answer>) -> (GitHubPlace, State) {
    let mut answers = vec![pull_request_12()];
    answers.extend(checks);
    let mut place = GitHubPlace::new("https://github.com/owner/app.git", false, answers);
    let _ = place.repository.commit("Add b", &[("b.txt", "b\n")]);
    place.secrets.write(GITHUB_TOKEN, "kept-token").unwrap();
    let state = place.open();
    (place, state)
}

/// Draws the window, gives the store what the frame asked, and draws it again: the tree of the second frame.
fn drawn(place: &GitHubPlace, state: &mut State, window: &mut Window) -> TreeUpdate {
    let (intents, _) = window.draw(state, &[]);
    let _ = place.give(state, intents);
    window.draw(state, &[]).1
}

/// How many nodes of a tree are the mark of the checks of a commit.
fn marks(tree: &TreeUpdate) -> usize {
    tree.nodes
        .iter()
        .filter(|(_, node)| {
            let said = node.label().or(node.value()).unwrap_or_default();
            said.starts_with("Checks on GitHub:")
        })
        .count()
}

/// How many requests for the checks GitHub got.
fn checks_requests(place: &GitHubPlace) -> Vec<String> {
    place
        .server
        .received()
        .iter()
        .map(|received| String::from_utf8_lossy(&received.body).into_owned())
        .filter(|body| body.contains("statusCheckRollup { state contexts"))
        .collect()
}

#[test]
fn github_check_mark__a_commit_whose_checks_failed_has_the_mark_with_its_hint_and_one_with_none_has_none() {
    let (place, mut state) = loaded(vec![checks_answer(&[failed(), None])]);
    let mut window = Window::new(ThemeName::Dark, super::BADGES);
    let tree = drawn(&place, &mut state, &mut window);
    assert!(says(&tree, FAILED_HINT), "the mark says how the checks went");
    assert_eq!(marks(&tree), 1, "the commit with no checks has no mark");
    let kept = &state.github.checks.by_commit;
    assert_eq!(kept.len(), 2, "both commits have an answer");
    let states: Vec<Option<Checks>> = kept.values().map(|kept| kept.checks.state).collect();
    assert!(states.contains(&Some(Checks::Failed)) && states.contains(&None));
}

#[test]
fn github_check_mark__before_the_pull_requests_are_loaded_no_request_is_sent_and_no_row_has_a_mark() {
    let place = GitHubPlace::new(
        "https://github.com/owner/app.git",
        false,
        vec![checks_answer(&[failed()])],
    );
    let mut state = place.open();
    let mut window = Window::new(ThemeName::Dark, super::BADGES);
    let (intents, _) = window.draw(&state, &[]);
    assert!(
        !intents
            .iter()
            .any(|intent| matches!(intent, Intent::Graph(GraphIntent::AskChecks(_)))),
        "the timeline asks nothing"
    );
    let asked = Intent::Graph(GraphIntent::AskChecks(vec![row_id(&state, "Add a")]));
    let _ = place.give(&mut state, vec![asked]);
    assert_eq!(place.server.received().len(), 0, "nothing is sent with no token kept");
    assert_eq!(marks(&window.draw(&state, &[]).1), 0);
}

#[test]
fn github_check_mark__the_rows_in_sight_are_asked_in_one_request_and_drawing_them_again_sends_none() {
    let (place, mut state) = loaded(vec![checks_answer(&[failed(), None])]);
    let mut window = Window::new(ThemeName::Dark, super::BADGES);
    let _ = drawn(&place, &mut state, &mut window);
    let requests = checks_requests(&place);
    assert_eq!(requests.len(), 1);
    for subject in ["Add a", "Add b"] {
        let commit = row_id(&state, subject);
        assert_eq!(
            requests[0].matches(commit.as_str()).count(),
            1,
            "{subject} is asked once"
        );
    }
    let (intents, _) = window.draw(&state, &[]);
    let _ = place.give(&mut state, intents);
    let effects = run(&mut state, Message::Intent(Intent::Refresh));
    place.serve(&mut state, &effects);
    let _ = drawn(&place, &mut state, &mut window);
    assert_eq!(checks_requests(&place).len(), 1, "what is known is not asked again");
}

#[test]
fn github_check_mark__a_request_that_fails_says_nothing_and_leaves_a_warning_line_in_the_command_log() {
    let forbidden = Answer::Bytes(answer("403 Forbidden", &[], b"{}"));
    let (place, mut state) = loaded(vec![forbidden]);
    let mut window = Window::new(ThemeName::Dark, super::BADGES);
    let tree = drawn(&place, &mut state, &mut window);
    assert_eq!(marks(&tree), 0);
    assert_eq!(state.operations.said, None, "nothing is said");
    let logged = state
        .log
        .entries()
        .any(|entry| entry.line == "Could not read the checks. GitHub answered 403 Forbidden");
    assert!(logged);
    let _ = drawn(&place, &mut state, &mut window);
    assert_eq!(
        checks_requests(&place).len(),
        1,
        "nothing is asked right after a failure"
    );
}

#[test]
fn github_check_mark__the_mark_is_drawn_on_a_row_on_one_line_too() {
    let (place, mut state) = loaded(vec![checks_answer(&[failed(), None])]);
    state.settings.switches = state.settings.switches.with(TimelineSwitch::CompactRows, true);
    let mut window = Window::new(ThemeName::Dark, super::BADGES);
    let tree = drawn(&place, &mut state, &mut window);
    assert!(says(&tree, FAILED_HINT));
}

/// What GitHub says of a commit whose checks say a state together, with one check of that state.
fn of_state(state: Checks, check: CheckState) -> ChecksOfCommit {
    ChecksOfCommit {
        state: Some(state),
        runs: vec![CheckRun {
            name: String::from("build"),
            state: check,
            url: None,
        }],
    }
}

#[test]
fn github_check_mark__the_mark_of_each_state_matches_its_snapshots_in_each_theme() {
    let states = [
        (
            of_state(Checks::Passed, CheckState::Passed),
            "Checks on GitHub: 1 passed",
        ),
        (
            of_state(Checks::Failed, CheckState::Failed),
            "Checks on GitHub: 1 failed",
        ),
        (
            of_state(Checks::Running, CheckState::Running),
            "Checks on GitHub: 1 running",
        ),
    ];
    for (theme, name) in [(ThemeName::Dark, "dark"), (ThemeName::Light, "light")] {
        let mut window = Window::new(theme, (96, 28));
        let ((), tree) = window.frame(&[], |ui| {
            for (place, (checks, _)) in states.iter().enumerate() {
                #[allow(clippy::cast_precision_loss, reason = "three marks side by side")]
                let cell = ui::Rect::new(8.0 + 28.0 * place as f32, 0.0, 28.0, 28.0);
                let mark = CheckMark { checks, row: place };
                let _ = ui.clip(cell, |ui| check_mark_view(&mark, ui));
            }
        });
        for (_, hint) in &states {
            assert!(says(&tree, hint), "{hint}");
        }
        window.assert_snapshot(&format!("github-check-mark-{name}"));
    }
}

/// Selects a commit of the timeline by the start of its subject.
fn select(place: &GitHubPlace, state: &mut State, subject: &str) {
    let commit = row_id(state, subject);
    let selected = Intent::Graph(GraphIntent::Select(Selected::Commit(commit)));
    let _ = place.give(state, vec![selected]);
}

#[test]
fn github_checks_in_details__the_line_checks_counts_them_and_lists_each_by_name_the_failed_first() {
    let (place, mut state) = loaded(vec![checks_answer(&[failed(), failed()])]);
    let mut window = Window::new(ThemeName::Dark, WITH_INSPECTOR);
    let _ = drawn(&place, &mut state, &mut window);
    select(&place, &mut state, "Add b");
    let tree = drawn(&place, &mut state, &mut window);
    assert!(says(&tree, "Checks"));
    assert!(says(&tree, "1 failed, 1 passed"));
    let top = |name: &str| find(&tree, Role::Button, name).bounds().unwrap().y0;
    assert!(
        top("lint: failed") < top("build: passed"),
        "the check that failed is first"
    );
}

#[test]
fn github_checks_in_details__a_click_on_a_check_opens_its_page_on_github() {
    let (place, mut state) = loaded(vec![checks_answer(&[failed(), failed()])]);
    let mut window = Window::new(ThemeName::Dark, WITH_INSPECTOR);
    let _ = drawn(&place, &mut state, &mut window);
    select(&place, &mut state, "Add b");
    let _ = drawn(&place, &mut state, &mut window);
    let clicked = window.click(&state, Role::Button, "lint: failed");
    assert_eq!(
        clicked,
        [Intent::OpenUrl(String::from("https://github.com/owner/app/runs/lint"))]
    );
}

#[test]
fn github_checks_in_details__a_commit_with_no_checks_has_no_line() {
    let (place, mut state) = loaded(vec![checks_answer(&[None, None])]);
    let mut window = Window::new(ThemeName::Dark, WITH_INSPECTOR);
    let _ = drawn(&place, &mut state, &mut window);
    select(&place, &mut state, "Add b");
    let tree = drawn(&place, &mut state, &mut window);
    assert!(says(&tree, "Author"), "the details are shown");
    assert!(!says(&tree, "Checks"));
}

/// The checks of a commit with some check runs, each passed but the last, which failed.
fn many(count: usize) -> ChecksOfCommit {
    let runs = (1..=count)
        .map(|number| CheckRun {
            name: format!("job {number}"),
            state: if number == count {
                CheckState::Failed
            } else {
                CheckState::Passed
            },
            url: Some(format!("https://github.com/owner/app/runs/{number}")),
        })
        .collect();
    ChecksOfCommit {
        state: Some(Checks::Failed),
        runs,
    }
}

/// Draws the lines of the checks alone, in a theme, and gives the window and its tree.
fn lines(theme: ThemeName, checks: &ChecksOfCommit) -> (Window, TreeUpdate) {
    let mut window = Window::new(theme, (420, 360));
    let state = ChecksInDetails {
        checks,
        key_width: 84.0,
    };
    let (_, tree) = window.frame(&[], |ui| checks_in_details_view(&state, ui));
    (window, tree)
}

#[test]
fn github_checks_in_details__a_commit_with_12_checks_lists_10_and_says_and_2_more() {
    let checks = many(12);
    assert_eq!(views::github::checks_in_details_lines(&checks), 12);
    let (_, tree) = lines(ThemeName::Dark, &checks);
    let listed = tree
        .nodes
        .iter()
        .filter(|(_, node)| node.role() == Role::Button && node.label().is_some_and(|label| label.starts_with("job ")))
        .count();
    assert_eq!(listed, 10);
    assert!(
        has(&tree, Role::Button, "job 12: failed"),
        "the one that failed is listed"
    );
    assert!(says(&tree, "and 2 more"));
}

#[test]
fn github_checks_in_details__the_lines_match_their_snapshots_in_each_theme() {
    let checks = ChecksOfCommit {
        state: Some(Checks::Failed),
        runs: [
            ("build", CheckState::Passed),
            ("lint", CheckState::Failed),
            ("deploy", CheckState::Skipped),
            ("test (windows)", CheckState::Running),
        ]
        .map(|(name, state)| CheckRun {
            name: name.to_owned(),
            state,
            url: None,
        })
        .to_vec(),
    };
    for (theme, name) in [(ThemeName::Dark, "dark"), (ThemeName::Light, "light")] {
        let mut window = Window::new(theme, (420, 150));
        let state = ChecksInDetails {
            checks: &checks,
            key_width: 84.0,
        };
        let (_, tree) = window.frame(&[], |ui| checks_in_details_view(&state, ui));
        assert!(says(&tree, "1 failed, 1 running, 1 passed, 1 skipped"));
        window.assert_snapshot(&format!("github-checks-in-details-{name}"));
    }
}
