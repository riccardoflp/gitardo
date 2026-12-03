//! The review comments of the pull request of the branch checked out, on the lines of the Diff page and of the page
//! of a commit (`github.review-comments`): read once such a page is shown, placed on the lines they were written on.
//! GitHub is the server of the test.

use app::store::State;
use engine::{GITHUB_TOKEN, SecretStore as _};
use http::test_server::{Answer, answer};
use model::github::{ReviewComment, ReviewThread, ThreadSide};
use platform::accesskit::{Role, TreeUpdate};
use render::ThemeName;
use views::Intent;
use views::commit_page::CommitPageIntent;
use views::diff::DiffIntent;
use views::github::{ReviewMarks, review_comments_view};
use views::graph::GraphIntent;
use views::page::Page;

use super::super::commit_page::PAGE;
use super::super::diff::{DIFF, head_to_working_tree};
use super::super::inspector::row_id;
use super::super::support::Window;
use super::{GitHubPlace, pull_request_12};

/// The address of the thread of the tests.
const THREAD: &str = "https://github.com/owner/app/pull/12#discussion_r1";

/// GitHub's answer with the commits of pull request #12 and one thread, on the line `b` that the commit **Add b to a**
/// added as line 2 of `a.txt`.
fn review_answer(commit: &str, is_resolved: bool) -> Answer {
    let body = format!(
        "{{\"data\": {{\"repository\": {{\"pullRequest\": {{\"commits\": {{\"nodes\": [{{\"commit\": {{\"oid\": \
         \"{commit}\"}}}}]}}, \"reviewThreads\": {{\"nodes\": [{{\"isResolved\": {is_resolved}, \"isOutdated\": false, \
         \"path\": \"a.txt\", \"line\": 2, \"originalLine\": 2, \"diffSide\": \"RIGHT\", \"first\": {{\"nodes\": \
         [{{\"diffHunk\": \"@@ -1 +1,2 @@\\n a\\n+b\"}}]}}, \"comments\": {{\"nodes\": [{{\"author\": {{\"login\": \
         \"ada\"}}, \"body\": \"Why b?\", \"createdAt\": \"2026-11-30T10:15:00Z\", \"url\": \"{THREAD}\"}}]}}}}]}}}}}}}}}}"
    );
    Answer::Bytes(answer("200 OK", &[], body.as_bytes()))
}

/// A repository on GitHub with `feature` checked out, one commit ahead of `main` (**Add b to a**), its pull requests
/// to be read with the kept token, and the hash of that commit.
fn on_feature(answers: Vec<Answer>) -> (GitHubPlace, String) {
    let mut place = GitHubPlace::new("https://github.com/owner/app.git", false, answers);
    place.repository.checkout("feature");
    let commit = place.repository.commit("Add b to a", &[("a.txt", "a\nb\n")]);
    place.secrets.write(GITHUB_TOKEN, "kept-token").unwrap();
    (place, commit)
}

/// The place of the tests with pull request #12 of `feature` and its thread, whose commit is known only once made:
/// the repository is made once to learn the hash, which is the same every time, and again with GitHub's answers.
fn with_thread(is_resolved: bool) -> (GitHubPlace, State, String) {
    let (_, commit) = on_feature(Vec::new());
    let (place, again) = on_feature(vec![pull_request_12(), review_answer(&commit, is_resolved)]);
    assert_eq!(
        commit, again,
        "the commits of the tests have the same hash at every run"
    );
    let state = place.open();
    (place, state, commit)
}

/// Reduces an intent, runs what it starts and the requests it sends, leaving out what the frames ask of the checks.
fn ask(place: &GitHubPlace, state: &mut State, intent: Intent) {
    let _ = place.give(state, vec![intent]);
}

/// Opens the Diff page of `a.txt` between `HEAD` and the working tree, where a line `c` was added at its end.
fn open_diff(place: &GitHubPlace, state: &mut State) {
    std::fs::write(place.repository.path().join("a.txt"), "a\nb\nc\n").unwrap();
    let target = head_to_working_tree("a.txt");
    ask(place, state, Intent::Diff(DiffIntent::Open(Box::new(target))));
}

/// The requests for the review comments GitHub got.
fn review_requests(place: &GitHubPlace) -> usize {
    let received = place.server.received();
    let bodies = received.iter().map(|received| String::from_utf8_lossy(&received.body));
    bodies.filter(|body| body.contains("reviewThreads(first: 100)")).count()
}

/// The marks of the review comments in a tree: what each says.
fn marks(tree: &TreeUpdate) -> Vec<String> {
    tree.nodes
        .iter()
        .filter(|(_, node)| node.role() == Role::Button)
        .filter_map(|(_, node)| node.label())
        .filter(|label| label.ends_with("Click to open it on GitHub") && label.contains(" \u{b7} "))
        .filter(|label| !label.starts_with("Pull request"))
        .map(str::to_owned)
        .collect()
}

#[test]
fn github_review_comments__the_diff_page_of_a_file_of_the_working_tree_has_the_mark_on_the_line_with_its_hint() {
    let (place, mut state, _) = with_thread(false);
    open_diff(&place, &mut state);
    assert!(matches!(state.page_shown(), Some(Page::Diff(_))));
    let (_, tree) = Window::new(ThemeName::Dark, DIFF).draw(&state, &[]);
    let said = marks(&tree);
    assert_eq!(said.len(), 1, "one line has a thread: {said:?}");
    assert!(said[0].starts_with("ada \u{b7} "), "{}", said[0]);
    assert!(said[0].contains("\nWhy b?\n"), "{}", said[0]);
    std::fs::write(place.repository.path().join("a.txt"), "new first line\na\nb\n").unwrap();
    ask(&place, &mut state, Intent::Refresh);
    let (_, moved) = Window::new(ThemeName::Dark, DIFF).draw(&state, &[]);
    assert_eq!(
        marks(&moved),
        [] as [String; 0],
        "line 2 is no longer the line of the comment"
    );
}

#[test]
fn github_review_comments__the_page_of_a_commit_of_the_pull_request_has_the_mark_and_another_commit_has_none() {
    let (place, mut state, _) = with_thread(false);
    let show_changes = |place: &GitHubPlace, state: &mut State, subject: &str| {
        let commit = row_id(state, subject);
        ask(place, state, Intent::Graph(GraphIntent::Open(commit)));
        let Some(Page::Commit(id)) = state.page_shown() else {
            panic!("the page of a commit is shown");
        };
        ask(
            place,
            state,
            Intent::CommitPage(id, CommitPageIntent::ShowChanges(true)),
        );
    };
    show_changes(&place, &mut state, "Add b to a");
    let (_, tree) = Window::new(ThemeName::Dark, PAGE).draw(&state, &[]);
    assert_eq!(marks(&tree).len(), 1, "the line added has the thread");
    show_changes(&place, &mut state, "Add a");
    let (_, other) = Window::new(ThemeName::Dark, PAGE).draw(&state, &[]);
    assert_eq!(
        marks(&other).len(),
        0,
        "a commit that is not of the pull request has none"
    );
    assert_eq!(review_requests(&place), 1, "the second page asks nothing more");
}

#[test]
fn github_review_comments__a_click_on_the_mark_opens_the_address_of_the_thread() {
    let (place, mut state, _) = with_thread(false);
    open_diff(&place, &mut state);
    let mut window = Window::new(ThemeName::Dark, DIFF);
    let (_, tree) = window.draw(&state, &[]);
    let hint = marks(&tree).remove(0);
    let clicked = window.click(&state, Role::Button, &hint);
    assert!(clicked.contains(&Intent::OpenUrl(String::from(THREAD))), "{clicked:?}");
}

#[test]
fn github_review_comments__nothing_is_asked_while_no_diff_is_shown_nor_when_the_branch_has_no_pull_request() {
    let (place, mut state, _) = with_thread(false);
    ask(&place, &mut state, Intent::Refresh);
    assert_eq!(review_requests(&place), 0, "the timeline alone asks nothing");
    open_diff(&place, &mut state);
    assert_eq!(review_requests(&place), 1);
    ask(&place, &mut state, Intent::Refresh);
    assert_eq!(
        review_requests(&place),
        1,
        "a read 120 seconds old or less is not made again"
    );
    let answers = vec![pull_request_12(), review_answer(&"a".repeat(40), false)];
    let other = GitHubPlace::new("https://github.com/owner/app.git", false, answers);
    other.secrets.write(GITHUB_TOKEN, "kept-token").unwrap();
    let mut on_main = other.open();
    open_diff(&other, &mut on_main);
    assert_eq!(review_requests(&other), 0, "main has no pull request");
    assert_eq!(on_main.github.review.comments, None);
}

#[test]
fn github_review_comments__a_resolved_thread_says_resolved_and_its_mark_is_muted() {
    let (place, mut state, _) = with_thread(true);
    open_diff(&place, &mut state);
    let (_, tree) = Window::new(ThemeName::Dark, DIFF).draw(&state, &[]);
    let said = marks(&tree);
    assert!(said[0].starts_with("Resolved\nada \u{b7} "), "{said:?}");
    let threads = &state.github.review.comments.as_ref().unwrap().threads;
    let on_line: Vec<&ReviewThread> = threads.iter().collect();
    let mark = ReviewMarks {
        threads: &on_line,
        key: (0, 0, ThreadSide::New),
    };
    assert!(mark.is_resolved());
}

/// A thread of the tests of the mark alone.
fn thread(is_resolved: bool) -> ReviewThread {
    ReviewThread {
        path: String::from("a.txt"),
        side: ThreadSide::New,
        line: 2,
        line_text: String::from("b"),
        is_resolved,
        is_outdated: false,
        comments: vec![ReviewComment {
            author: String::from("ada"),
            body: String::from("Why b?"),
            created_at: model::Timestamp(1_796_033_700),
            url: String::from(THREAD),
        }],
    }
}

#[test]
fn github_review_comments__the_mark_matches_its_snapshots_in_each_theme() {
    let (open, resolved) = (thread(false), thread(true));
    for (theme, name) in [(ThemeName::Dark, "dark"), (ThemeName::Light, "light")] {
        let mut window = Window::new(theme, (64, 24));
        let ((), tree) = window.frame(&[], |ui| {
            for (place, thread) in [&open, &resolved].into_iter().enumerate() {
                #[allow(clippy::cast_precision_loss, reason = "two marks side by side")]
                let cell = ui::Rect::new(8.0 + 28.0 * place as f32, 0.0, 28.0, 24.0);
                let threads = [thread];
                let mark = ReviewMarks {
                    threads: &threads,
                    key: (0, place, ThreadSide::New),
                };
                let _ = ui.clip(cell, |ui| review_comments_view(&mark, ui));
            }
        });
        assert_eq!(marks(&tree).len(), 2);
        window.assert_snapshot(&format!("github-review-comments-{name}"));
    }
}
