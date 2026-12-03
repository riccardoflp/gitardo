//! The Insights page (`insights.page`) on repositories made for each test: the files, the people and the totals, a
//! span, the read cancelled by another span and by closing the page, the clicks on a file and on a person, the page
//! of a folder, a branch chosen, the entries that open it, and its snapshots.

use std::collections::VecDeque;

use app::store::{Effect, Message, State};
use model::Timestamp;
use model::file_history::HistoryOf;
use model::insights::Span;
use model::search::SearchMode;
use platform::accesskit::Role;
use render::ThemeName;
use testkit::{FIRST_COMMIT_TIME, Repository};
use views::Intent;
use views::insights::{InsightsIntent, InsightsPath};
use views::page::Page;
use views::text::insights as words;

use super::large_files::menu_of;
use super::markdown::drawn;
use super::showing;
use super::support::{OperationsDriver, Window, give_held, has, run, run_holding, says};

/// The size of the window of the page.
const SIZE: (u32, u32) = (1200, 900);
/// A day, in seconds.
const DAY: i64 = 86_400;

/// The moment of the first commit of a test: a Wednesday.
fn first() -> i64 {
    i64::try_from(FIRST_COMMIT_TIME).unwrap()
}

/// A repository with `src/a.rs` changed by two commits of the author of the tests and one of Ada, who also added
/// `docs/b.md`, and a branch `feature` with one commit more.
fn repository() -> Repository {
    let mut repository = Repository::new();
    let _ = repository.commit("Add a", &[("src/a.rs", "1\n2\n3\n")]);
    let _ = repository.commit("Change a", &[("src/a.rs", "1\n2\nthree\n4\n")]);
    std::fs::create_dir_all(repository.path().join("docs")).unwrap();
    std::fs::write(repository.path().join("docs/b.md"), "1\n").unwrap();
    std::fs::write(repository.path().join("src/a.rs"), "1\n2\nthree\n").unwrap();
    let _ = repository.git(&["add", "--all"]);
    let _ = repository.git(&["commit", "--quiet", "-m", "Cut a", "--author", "Ada <ada@example.com>"]);
    repository.branch("feature");
    repository.checkout("feature");
    let _ = repository.commit("Add c", &[("src/c.rs", "1\n")]);
    repository.checkout("main");
    repository
}

/// A window showing a folder, its Insights page counting back from a moment, opened and drawn once.
fn page(folder: &std::path::Path, now: i64, theme: ThemeName) -> (State, Window) {
    let mut state = showing(folder.to_path_buf());
    state.insights.now = Some(Timestamp(now));
    let _ = run(&mut state, Message::Intent(Intent::Insights(InsightsIntent::Open)));
    let mut window = Window::new(theme, SIZE);
    let _ = window.draw(&state, &[]);
    (state, window)
}

/// Asks something of the page and runs the read it starts.
fn ask(state: &mut State, intent: InsightsIntent) {
    let _ = run(state, Message::Intent(Intent::Insights(intent)));
}

/// The paths of the files the page lists.
fn files(state: &State) -> Vec<&str> {
    let numbers = state.insights.numbers.as_ref().unwrap();
    numbers.files.iter().map(|file| file.path.as_str()).collect()
}

#[test]
fn insights_page__lists_the_files_and_the_people_with_their_commits_and_lines_and_says_the_totals() {
    let repository = repository();
    let (state, mut window) = page(repository.path(), first() + DAY, ThemeName::Dark);
    let tree = drawn(&mut window, &state);
    assert!(says(&tree, "Insights of repository"));
    assert!(says(&tree, "3 commits by 2 people \u{b7} 2 files \u{b7} +6 \u{2212}2"));
    assert!(has(&tree, Role::ListBoxOption, "src/a.rs"));
    assert!(has(&tree, Role::ListBoxOption, "docs/b.md"));
    assert!(says(&tree, "+5 \u{2212}2"));
    assert!(has(&tree, Role::ListBoxOption, "Test Author"));
    assert!(has(&tree, Role::ListBoxOption, "Ada"));
    assert!(says(&tree, "2 commits"));
    assert!(says(&tree, words::WEEKS) && says(&tree, words::FILES) && says(&tree, words::PEOPLE));
    assert!(says(&tree, "Week of 2024-12-30: 3 commits"));
    assert!(state.insights.job.is_none());
}

#[test]
fn insights_page__30_days_counts_one_of_two_commits_40_days_apart_and_the_bars_are_5() {
    let mut repository = Repository::new();
    let _ = repository.commit("Add a", &[("a.rs", "1\n")]);
    std::fs::write(repository.path().join("a.rs"), "2\n").unwrap();
    let late = first() + 40 * DAY;
    let output = repository
        .command("git")
        .env("GIT_COMMITTER_DATE", format!("{late} +0000"))
        .args(["commit", "--quiet", "-am", "Change a, forty days later"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    // Two days after a Monday: the 30 days before start on a Monday, five weeks back.
    let (mut state, mut window) = page(repository.path(), late + 2 * DAY, ThemeName::Dark);
    assert_eq!(state.insights.span, Span::Days90);
    assert_eq!(state.insights.numbers.as_ref().unwrap().commits, 2);
    for intent in window.click(&state, Role::Button, "30 days") {
        let _ = run(&mut state, Message::Intent(intent));
    }
    assert_eq!(state.insights.span, Span::Days30);
    let numbers = state.insights.numbers.as_ref().unwrap();
    assert_eq!((numbers.commits, numbers.weeks.len()), (1, 5));
    let tree = drawn(&mut window, &state);
    assert!(says(&tree, "1 commit by 1 person \u{b7} 1 file \u{b7} +1 \u{2212}1"));
}

#[test]
fn insights_page__another_span_cancels_the_read_running_and_closing_the_page_too() {
    let repository = repository();
    let mut state = showing(repository.path().to_path_buf());
    state.insights.now = Some(Timestamp(first() + DAY));
    let mut held = VecDeque::new();
    let open = Message::Intent(Intent::Insights(InsightsIntent::Open));
    let _ = run_holding(&mut state, open, &mut held);
    let reading = state
        .insights
        .job
        .expect("the read still runs: its last numbers are held");
    assert!(
        state
            .insights
            .numbers
            .as_ref()
            .is_some_and(|numbers| numbers.commits < 3)
    );
    let mut held_after = VecDeque::new();
    let span = Message::Intent(Intent::Insights(InsightsIntent::Span(Span::All)));
    let effects = run_holding(&mut state, span, &mut held_after);
    assert!(effects.contains(&Effect::Cancel(reading)), "{effects:?}");
    let again = state.insights.job.expect("another read runs");
    assert_ne!(again, reading);
    let so_far = state.insights.numbers.clone();
    give_held(&mut state, &mut held);
    assert_eq!(
        state.insights.numbers, so_far,
        "what the read cancelled says is left aside"
    );
    assert_eq!(state.insights.job, Some(again));
    let effects = run_holding(&mut state, Message::Intent(Intent::ClosePage), &mut VecDeque::new());
    assert!(effects.contains(&Effect::Cancel(again)), "{effects:?}");
    give_held(&mut state, &mut held_after);
    assert_eq!(state.insights.numbers, None);
    assert_eq!(state.insights.job, None);
    assert_eq!(
        state.insights.span,
        Span::All,
        "the span is the one chosen when it opens again"
    );
}

#[test]
fn insights_page__a_click_on_a_file_shows_its_history_and_a_click_on_a_person_their_commits_as_a_list() {
    let repository = repository();
    let (mut state, mut window) = page(repository.path(), first() + DAY, ThemeName::Dark);
    let driver = OperationsDriver::new();
    let intents = window.click(&state, Role::ListBoxOption, "src/a.rs");
    assert_eq!(intents.len(), 1, "{intents:?}");
    for intent in intents {
        driver.intent(&mut state, intent);
    }
    while state.search.history.is_none() {
        let _ = driver.next(&mut state);
    }
    assert!(matches!(&state.search.history, Some(HistoryOf::File { path, .. }) if path == "src/a.rs"));
    assert_eq!(state.page_shown(), None, "the timeline is shown");

    let (mut state, mut window) = page(repository.path(), first() + DAY, ThemeName::Dark);
    let intents = window.click(&state, Role::ListBoxOption, "Ada");
    assert_eq!(
        intents,
        [Intent::Insights(InsightsIntent::ShowAuthor(String::from("Ada")))]
    );
    for intent in intents {
        let _ = run(&mut state, Message::Intent(intent));
    }
    let list = state
        .search
        .list
        .as_ref()
        .expect("the timeline is narrowed to a search");
    assert_eq!((list.mode, list.text.as_str()), (SearchMode::Author, "Ada"));
    assert_eq!(state.page_shown(), None);
    let commits: Vec<&str> = state
        .timeline
        .rows
        .iter()
        .filter_map(model::graph::Row::commit)
        .map(|commit| commit.subject.as_str())
        .collect();
    assert_eq!(commits, ["Cut a"]);
    let items = {
        let (state, mut window) = page(repository.path(), first() + DAY, ThemeName::Dark);
        menu_of(&mut window, &state, "src/a.rs")
    };
    assert_eq!(items, [words::SHOW_FILE_HISTORY, words::OF_THIS_FILE, words::OPEN_FILE]);
}

#[test]
fn insights_page__insights_on_a_folder_of_the_files_page_counts_only_it_and_whole_repository_goes_back() {
    let repository = repository();
    let mut state = showing(repository.path().to_path_buf());
    state.insights.now = Some(Timestamp(first() + DAY));
    let _ = run(
        &mut state,
        Message::Intent(Intent::Files(views::files::FilesPageIntent::Open)),
    );
    let mut window = Window::new(ThemeName::Dark, SIZE);
    let items = menu_of(&mut window, &state, "src");
    assert!(items.contains(&String::from(words::COMMAND)), "{items:?}");
    let intents = window.click(&state, Role::MenuItem, words::COMMAND);
    let folder = InsightsPath {
        path: String::from("src"),
        is_folder: true,
    };
    assert_eq!(intents, [Intent::Insights(InsightsIntent::OpenPath(folder))]);
    for intent in intents {
        let _ = run(&mut state, Message::Intent(intent));
    }
    assert_eq!(state.page_shown(), Some(Page::Insights));
    assert_eq!(files(&state), ["src/a.rs"]);
    let mut window = Window::new(ThemeName::Dark, SIZE);
    let tree = drawn(&mut window, &state);
    assert!(says(&tree, "src") && !has(&tree, Role::ListBoxOption, "docs/b.md"));
    for intent in window.click(&state, Role::Button, words::WHOLE_REPOSITORY) {
        let _ = run(&mut state, Message::Intent(intent));
    }
    assert_eq!(files(&state), ["src/a.rs", "docs/b.md"]);
    ask(
        &mut state,
        InsightsIntent::OpenPath(InsightsPath {
            path: String::from("src/a.rs"),
            is_folder: false,
        }),
    );
    let tree = drawn(&mut window, &state);
    assert!(
        !says(&tree, words::FILES),
        "a page of one file leaves the list of files out"
    );
    assert!(has(&tree, Role::ListBoxOption, "Ada"));
}

#[test]
fn insights_page__a_branch_chosen_in_the_head_counts_the_history_of_that_branch() {
    let repository = repository();
    let (mut state, mut window) = page(repository.path(), first() + DAY, ThemeName::Dark);
    let _ = window.click(&state, Role::Button, words::CHECKED_OUT);
    let tree = drawn(&mut window, &state);
    assert!(has(&tree, Role::MenuItem, "feature") && has(&tree, Role::MenuItem, "main"));
    let intents = window.click(&state, Role::MenuItem, "feature");
    let branch = Some(String::from("refs/heads/feature"));
    assert_eq!(intents, [Intent::Insights(InsightsIntent::Branch(branch))]);
    for intent in intents {
        let _ = run(&mut state, Message::Intent(intent));
    }
    assert_eq!(state.insights.numbers.as_ref().unwrap().commits, 4);
    assert_eq!(files(&state), ["src/a.rs", "docs/b.md", "src/c.rs"]);
    let tree = drawn(&mut window, &state);
    assert!(has(&tree, Role::Button, "feature"));
}

#[test]
fn insights_page__insights_in_the_menu_of_the_row_of_a_repository_opens_it_and_quick_search_has_it() {
    let repository = repository();
    let mut state = showing(repository.path().to_path_buf());
    let mut window = Window::new(ThemeName::Dark, SIZE);
    let items = menu_of(&mut window, &state, "repository");
    assert!(items.contains(&String::from(words::MENU_ENTRY)), "{items:?}");
    for intent in window.click(&state, Role::MenuItem, words::MENU_ENTRY) {
        let _ = run(&mut state, Message::Intent(intent));
    }
    assert_eq!(state.page_shown(), Some(Page::Insights));
    let tree = drawn(&mut window, &state);
    assert!(
        says(&tree, words::NO_COMMITS),
        "the commits of the tests are older than 90 days"
    );
    assert!(views::search::QuickCommand::Insights.is_built());
    assert_eq!(
        views::text::search::command_name(views::search::QuickCommand::Insights),
        "Insights"
    );
}

#[test]
fn insights_page__the_page_matches_its_snapshots_in_each_theme_with_numbers_and_with_no_commit() {
    let repository = repository();
    for (now, kind) in [(first() + 20 * DAY, "numbers"), (first() + 400 * DAY, "none")] {
        for (theme, name) in [(ThemeName::Dark, "dark"), (ThemeName::Light, "light")] {
            let (state, mut window) = page(repository.path(), now, theme);
            let _ = window.draw(&state, &[]);
            window.assert_snapshot(&format!("insights-page-{kind}-{name}"));
        }
    }
}
