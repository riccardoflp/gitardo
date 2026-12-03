//! A bisect from the window: started and marked from the menu of a commit, answered and ended from the banner above the
//! commits, and the message that names the first bad commit.

use app::store::{Message, State};
use model::CommitId;
use model::contract::{Answer, AnswerKey, Answers, FeatureId, Target};
use platform::accesskit::Role;
use render::ThemeName;
use testkit::Repository;
use views::Intent;
use views::feature::FeatureIntent;
use views::graph::GraphIntent;
use views::text::bisect as words;

use super::showing;
use super::support::{OperationsDriver, Window, has, says};

/// The size of the window of the tests.
const WIDE: (u32, u32) = (1200, 560);

/// `main` with the commits `A` to `E`, one after the other, their hashes in that order.
fn five_commits() -> (Repository, Vec<CommitId>) {
    let mut repository = Repository::new();
    let hashes = ["a", "b", "c", "d", "e"]
        .iter()
        .map(|name| {
            let hash = repository.commit(&format!("Add {name}"), &[(&format!("{name}.txt"), "line\n")]);
            CommitId::parse(hash.trim()).unwrap()
        })
        .collect();
    (repository, hashes)
}

/// The commit of a letter, `A` to `E`.
fn at(hashes: &[CommitId], letter: char) -> CommitId {
    hashes
        .get(usize::from(u8::try_from(letter).unwrap() - b'A'))
        .unwrap()
        .clone()
}

/// Runs `git bisect` in the repository with some words.
fn bisect(repository: &Repository, words: &[&str]) {
    let mut arguments = vec!["bisect"];
    arguments.extend_from_slice(words);
    let _said = repository.git(&arguments);
}

/// Gives the operation thread the intents of a frame, then waits until the operation ends, confirming its plan.
fn give_until_ended(driver: &OperationsDriver, state: &mut State, intents: Vec<Intent>) {
    for intent in intents {
        driver.intent(state, intent);
    }
    loop {
        match driver.next(state) {
            Message::FeatureConfirms(_) => driver.intent(state, Intent::Feature(FeatureIntent::Confirm(true))),
            Message::FeatureEnded { .. } => return,
            _ => {}
        }
    }
}

/// The intent of an entry of the menu of a commit that gives a mark.
fn marked(feature: &'static str, commit: &CommitId, mark: &str) -> Vec<Intent> {
    let answers = Answers::new().with(AnswerKey("mark"), Answer::Choice(mark.to_owned()));
    vec![Intent::Feature(FeatureIntent::RunWith(
        FeatureId(feature),
        Target::Commit(commit.clone()),
        answers,
    ))]
}

/// The git commands the operations ran, as the Command log has them.
fn logged(state: &State) -> Vec<String> {
    state
        .log
        .entries()
        .filter(|entry| super::support::is_ran(entry))
        .map(|entry| entry.line.clone())
        .collect()
}

/// The commit checked out.
fn head(repository: &Repository) -> CommitId {
    CommitId::parse(repository.git(&["rev-parse", "HEAD"]).trim()).unwrap()
}

#[test]
fn bisect_start__start_bad_on_e_runs_start_and_bad_and_the_banner_asks_for_a_good_commit() {
    let (repository, hashes) = five_commits();
    let e = at(&hashes, 'E');
    let mut state = showing(repository.path().to_path_buf());
    let driver = OperationsDriver::new();
    give_until_ended(&driver, &mut state, marked("bisect.start", &e, "bad"));
    assert_eq!(
        logged(&state),
        ["git bisect start".to_owned(), format!("git bisect bad {e}")]
    );
    let (_, tree) = Window::new(ThemeName::Dark, WIDE).draw(&state, &[]);
    assert!(says(&tree, words::MARK_GOOD_TO_BEGIN));
    assert!(has(&tree, Role::Button, words::END));
}

#[test]
fn bisect_mark__with_e_marked_bad_marking_a_good_checks_out_a_commit_between_them() {
    let (repository, hashes) = five_commits();
    let (a, e) = (at(&hashes, 'A'), at(&hashes, 'E'));
    bisect(&repository, &["start"]);
    bisect(&repository, &["bad", e.as_str()]);
    let mut state = showing(repository.path().to_path_buf());
    let driver = OperationsDriver::new();
    give_until_ended(&driver, &mut state, marked("bisect.mark", &a, "good"));
    assert_eq!(logged(&state), [format!("git bisect good {a}")]);
    let between = head(&repository);
    assert!(
        hashes.get(1..4).unwrap().contains(&between),
        "{between} is between A and E"
    );
    let (_, tree) = Window::new(ThemeName::Dark, WIDE).draw(&state, &[]);
    assert!(says(&tree, &words::test(between.short(), 4)));
}

#[test]
fn bisect_mark__marking_the_last_commit_left_says_which_is_the_first_bad_one_with_the_two_buttons() {
    let (repository, hashes) = five_commits();
    let (c, d) = (at(&hashes, 'C'), at(&hashes, 'D'));
    bisect(&repository, &["start", at(&hashes, 'E').as_str(), c.as_str()]);
    assert_eq!(head(&repository), d, "git checks out D, between C and E");
    let mut state = showing(repository.path().to_path_buf());
    let driver = OperationsDriver::new();
    give_until_ended(&driver, &mut state, marked("bisect.mark", &d, "bad"));
    let mut window = Window::new(ThemeName::Dark, WIDE);
    // What was said is drawn, and the store keeps when (`activity.said`).
    let (shown, tree) = window.draw(&state, &[]);
    super::pointer::apply(&mut state, shown);
    assert!(says(&tree, &words::first_bad(d.short(), "Add d")));
    assert!(has(&tree, Role::Button, words::SHOW_IN_TIMELINE));
    assert!(has(&tree, Role::Button, words::END_BISECT));
    assert_eq!(
        window.click(&state, Role::Button, words::SHOW_IN_TIMELINE),
        [Intent::Graph(GraphIntent::GoTo(d))]
    );
}

#[test]
fn bisect_answer__good_runs_git_bisect_good_and_the_count_of_the_banner_goes_down() {
    let (repository, hashes) = five_commits();
    bisect(
        &repository,
        &["start", at(&hashes, 'E').as_str(), at(&hashes, 'A').as_str()],
    );
    let mut state = showing(repository.path().to_path_buf());
    let mut window = Window::new(ThemeName::Dark, WIDE);
    let (_, tree) = window.draw(&state, &[]);
    assert!(says(&tree, &words::test(head(&repository).short(), 4)));
    let driver = OperationsDriver::new();
    let good = window.click(&state, Role::Button, words::GOOD);
    give_until_ended(&driver, &mut state, good);
    assert_eq!(logged(&state), ["git bisect good"]);
    let remaining = state.shown_read().unwrap().state.bisect.as_ref().unwrap().remaining;
    assert!(remaining.is_some_and(|remaining| remaining < 4), "{remaining:?}");
    let (_, tree) = window.draw(&state, &[]);
    assert!(!says(&tree, &words::test(head(&repository).short(), 4)));
}

#[test]
fn bisect_answer__skip_runs_git_bisect_skip_and_the_commit_gets_the_mark_skipped() {
    let (repository, hashes) = five_commits();
    bisect(
        &repository,
        &["start", at(&hashes, 'E').as_str(), at(&hashes, 'A').as_str()],
    );
    let tested = head(&repository);
    let mut state = showing(repository.path().to_path_buf());
    let mut window = Window::new(ThemeName::Dark, WIDE);
    let driver = OperationsDriver::new();
    let skip = window.click(&state, Role::Button, words::SKIP);
    give_until_ended(&driver, &mut state, skip);
    assert_eq!(logged(&state), ["git bisect skip"]);
    let bisect = state.shown_read().unwrap().state.bisect.clone().unwrap();
    assert_eq!(bisect.skipped, [tested]);
    let (_, tree) = window.draw(&state, &[]);
    assert!(says(&tree, words::SKIPPED_MARK));
}

#[test]
fn bisect_answer__the_answer_that_leaves_one_commit_says_the_first_bad_one_with_the_two_buttons() {
    let (repository, hashes) = five_commits();
    bisect(
        &repository,
        &["start", at(&hashes, 'E').as_str(), at(&hashes, 'C').as_str()],
    );
    let mut state = showing(repository.path().to_path_buf());
    let mut window = Window::new(ThemeName::Dark, WIDE);
    let driver = OperationsDriver::new();
    let good = window.click(&state, Role::Button, words::GOOD);
    give_until_ended(&driver, &mut state, good);
    let e = at(&hashes, 'E');
    let (_, tree) = window.draw(&state, &[]);
    assert!(says(&tree, &words::first_bad(e.short(), "Add e")));
    assert!(has(&tree, Role::Button, words::SHOW_IN_TIMELINE));
    assert!(has(&tree, Role::Button, words::END_BISECT));
}

#[test]
fn bisect_banner__once_found_good_bad_and_skip_are_gone_and_show_selects_the_commit() {
    let (repository, hashes) = five_commits();
    let d = at(&hashes, 'D');
    bisect(&repository, &["start", d.as_str(), at(&hashes, 'C').as_str()]);
    let state = showing(repository.path().to_path_buf());
    let mut window = Window::new(ThemeName::Dark, WIDE);
    let (_, tree) = window.draw(&state, &[]);
    assert!(says(&tree, &words::found(d.short())));
    for gone in [words::GOOD, words::BAD, words::SKIP] {
        assert!(!has(&tree, Role::Button, gone), "{gone}");
    }
    assert_eq!(
        window.click(&state, Role::Button, words::SHOW),
        [Intent::Graph(GraphIntent::GoTo(d))]
    );
}

#[test]
fn bisect_banner__without_a_bisect_there_is_no_banner() {
    let (repository, _hashes) = five_commits();
    let state = showing(repository.path().to_path_buf());
    let (_, tree) = Window::new(ThemeName::Dark, WIDE).draw(&state, &[]);
    assert!(!has(&tree, Role::Group, words::BANNER));
    assert!(!has(&tree, Role::Button, words::END));
}

#[test]
fn bisect_end__started_on_main_end_runs_git_bisect_reset_and_main_is_checked_out_again() {
    let (repository, hashes) = five_commits();
    bisect(
        &repository,
        &["start", at(&hashes, 'E').as_str(), at(&hashes, 'A').as_str()],
    );
    let mut state = showing(repository.path().to_path_buf());
    let mut window = Window::new(ThemeName::Dark, WIDE);
    let driver = OperationsDriver::new();
    let end = window.click(&state, Role::Button, words::END);
    give_until_ended(&driver, &mut state, end);
    assert_eq!(logged(&state), ["git bisect reset"]);
    assert_eq!(repository.git(&["branch", "--show-current"]).trim(), "main");
    assert_eq!(state.shown_read().unwrap().state.bisect, None);
    let (_, tree) = window.draw(&state, &[]);
    assert!(!has(&tree, Role::Button, words::END));
}

/// Reduces what the operation says until it ended, answering its question with a text and confirming its plan; the
/// lines it wrote to the Command log while it ran, and the title of the plan it showed.
fn test_until_ended(driver: &OperationsDriver, state: &mut State, answer: &str) -> (Vec<engine::LogEntry>, String) {
    let (mut printed, mut title) = (Vec::new(), String::new());
    loop {
        match driver.next(state) {
            Message::FeatureAsks(_) => {
                let typed = Some(Answer::Text(answer.to_owned()));
                driver.intent(state, Intent::Feature(FeatureIntent::Answer(typed)));
            }
            Message::FeatureConfirms(plan) => {
                plan.title.as_str().clone_into(&mut title);
                driver.intent(state, Intent::Feature(FeatureIntent::Confirm(true)));
            }
            Message::FeaturePrinted(lines) => printed.extend(lines),
            Message::FeatureEnded { .. } => return (printed, title),
            _ => {}
        }
    }
}

#[test]
fn bisect_run__run_a_test_asks_the_test_shows_the_plan_and_the_first_bad_commit_is_said_and_selected() {
    let (repository, hashes) = five_commits();
    let (a, c, e) = (at(&hashes, 'A'), at(&hashes, 'C'), at(&hashes, 'E'));
    bisect(&repository, &["start", e.as_str(), a.as_str()]);
    let mut state = showing(repository.path().to_path_buf());
    let mut window = Window::new(ThemeName::Dark, WIDE);
    let driver = OperationsDriver::new();
    let run = window.click(&state, Role::Button, words::RUN_TEST);
    assert_eq!(
        run,
        [Intent::Feature(FeatureIntent::Run(
            FeatureId("bisect.run"),
            Target::Head
        ))]
    );
    for intent in run {
        driver.intent(&mut state, intent);
    }
    // `c.txt` is there from C on: the test fails from C on.
    let (printed, title) = test_until_ended(&driver, &mut state, "test ! -f c.txt");
    assert_eq!(title, "Bisect with `test ! -f c.txt`");
    let step = "git bisect run sh -c \"test ! -f c.txt\"";
    assert!(
        printed.iter().any(|entry| entry.line == step),
        "the step is in the log while it runs: {printed:?}"
    );
    assert!(
        printed.iter().any(|entry| entry.kind == engine::LogKind::Output),
        "{printed:?}"
    );
    assert_eq!(logged(&state), [step]);
    let (shown, tree) = window.draw(&state, &[]);
    super::pointer::apply(&mut state, shown);
    assert!(says(&tree, &words::first_bad(c.short(), "Add c")));
    assert!(has(&tree, Role::Button, words::END_BISECT));
    assert_eq!(
        state.timeline.selected,
        Some(views::graph::Selected::Commit(c)),
        "the first bad commit is selected in the timeline"
    );
}

#[test]
fn bisect_run__stop_while_the_test_runs_says_it_was_stopped_and_the_banner_asks_again() {
    let (repository, hashes) = five_commits();
    bisect(
        &repository,
        &["start", at(&hashes, 'E').as_str(), at(&hashes, 'A').as_str()],
    );
    let tested = head(&repository);
    let mut state = showing(repository.path().to_path_buf());
    let mut window = Window::new(ThemeName::Dark, WIDE);
    let driver = OperationsDriver::new();
    driver.intent(
        &mut state,
        Intent::Feature(FeatureIntent::Run(FeatureId("bisect.run"), Target::Head)),
    );
    // The test runs once git said so in the log.
    loop {
        match driver.next(&mut state) {
            Message::FeatureAsks(_) => {
                let typed = Some(Answer::Text(String::from("sleep 30")));
                driver.intent(&mut state, Intent::Feature(FeatureIntent::Answer(typed)));
            }
            Message::FeatureConfirms(_) => driver.intent(&mut state, Intent::Feature(FeatureIntent::Confirm(true))),
            Message::FeaturePrinted(lines) if lines.iter().any(|line| line.kind == engine::LogKind::Output) => break,
            Message::FeatureEnded { ended, .. } => panic!("the test ended by itself: {ended:?}"),
            _ => {}
        }
    }
    let (_, tree) = window.draw(&state, &[]);
    assert!(says(&tree, words::TESTING));
    for gone in [words::GOOD, words::END, words::RUN_TEST] {
        assert!(!has(&tree, Role::Button, gone), "{gone}");
    }
    let started = std::time::Instant::now();
    let stop = window.click(&state, Role::Button, words::STOP);
    assert_eq!(stop, [Intent::Feature(FeatureIntent::Stop)]);
    give_until_ended(&driver, &mut state, stop);
    assert!(
        started.elapsed() < std::time::Duration::from_secs(10),
        "stopped at once"
    );
    assert_eq!(head(&repository), tested, "the commit being tested stays checked out");
    let (_, tree) = window.draw(&state, &[]);
    assert!(says(&tree, words::TEST_STOPPED));
    assert!(says(&tree, &words::test(tested.short(), 4)));
    assert!(has(&tree, Role::Button, words::GOOD));
    assert!(has(&tree, Role::Button, words::RUN_TEST));
}

#[test]
fn bisect_run__bisect_with_a_test_on_a_commit_starts_the_bisect_and_shows_stop_from_its_first_commit() {
    let (repository, hashes) = five_commits();
    let (a, c, e) = (at(&hashes, 'A'), at(&hashes, 'C'), at(&hashes, 'E'));
    let mut state = showing(repository.path().to_path_buf());
    let driver = OperationsDriver::new();
    driver.intent(
        &mut state,
        Intent::Feature(FeatureIntent::RunWith(
            FeatureId("bisect.run"),
            Target::Commit(e.clone()),
            Answers::new().with(AnswerKey("good"), Answer::Text(a.as_str().to_owned())),
        )),
    );
    let mut is_stop_shown = false;
    loop {
        match driver.next(&mut state) {
            Message::FeatureAsks(_) => {
                let typed = Some(Answer::Text(String::from("test ! -f c.txt")));
                driver.intent(&mut state, Intent::Feature(FeatureIntent::Answer(typed)));
            }
            Message::FeatureConfirms(_) => {
                driver.intent(&mut state, Intent::Feature(FeatureIntent::Confirm(true)));
                // No bisect was read yet, and the banner is there with Stop.
                let (_, tree) = Window::new(ThemeName::Dark, WIDE).draw(&state, &[]);
                is_stop_shown = says(&tree, words::TESTING) && has(&tree, Role::Button, words::STOP);
            }
            Message::FeatureEnded { .. } => break,
            _ => {}
        }
    }
    assert!(is_stop_shown);
    assert_eq!(
        logged(&state),
        [
            String::from("git bisect start"),
            format!("git bisect bad {e}"),
            format!("git bisect good {a}"),
            String::from("git bisect run sh -c \"test ! -f c.txt\""),
        ]
    );
    assert_eq!(state.timeline.selected, Some(views::graph::Selected::Commit(c)));
}

#[test]
fn bisect_banner__it_is_drawn_with_run_a_test_and_while_a_test_runs_in_each_theme() {
    let (repository, hashes) = five_commits();
    bisect(
        &repository,
        &["start", at(&hashes, 'E').as_str(), at(&hashes, 'A').as_str()],
    );
    let mut state = showing(repository.path().to_path_buf());
    for (theme, name) in [
        (ThemeName::Dark, "dark"),
        (ThemeName::Light, "light"),
        (ThemeName::HighContrastDark, "high-contrast-dark"),
        (ThemeName::HighContrastLight, "high-contrast-light"),
    ] {
        state.operations.running = None;
        state.is_operation_running = false;
        let mut window = Window::new(theme, WIDE);
        let (_, tree) = window.draw(&state, &[]);
        let banner = super::pointer::bounds(&tree, Role::Group, words::BANNER);
        let run = super::pointer::bounds(&tree, Role::Button, words::RUN_TEST);
        let good = super::pointer::bounds(&tree, Role::Button, words::GOOD);
        assert!(run.right() <= good.x, "Run a test… is before Good: {run:?} {good:?}");
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a few pixels")]
        let height = banner.bottom().ceil() as u32;
        window.assert_top_snapshot(&format!("bisect-banner-test-{name}"), height);
        state.operations.running = Some(app::store::feature::Running {
            feature: FeatureId("bisect.run"),
            asking: None,
            title: Some(String::from("Bisect with `make test`")),
            then: None,
        });
        state.is_operation_running = true;
        let (_, tree) = window.draw(&state, &[]);
        assert!(has(&tree, Role::Button, words::STOP));
        window.assert_top_snapshot(&format!("bisect-banner-testing-{name}"), height);
    }
}
