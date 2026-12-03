//! The hint of a line of a side in the Merge page (`merge-view.line-blame`), drawn from the store on repositories made
//! for each test: who last changed a line of the current side, of the incoming side and of the base; one read for a
//! run of lines of a version; the link to the timeline; no hint on the result; and nothing drawn beside the lines.

use std::time::Duration;

use app::store::{Effect, JobKind, Message, State, reduce};
use app::work::jobs;
use git::CancelToken;
use model::merge_view::Column;
use platform::accesskit::{Role, TreeUpdate};
use render::{Point, Rect, ThemeName};
use testkit::Repository;
use views::Intent;
use views::merge_view::{MergeIntent, MergePageIntent};
use views::page::Page;

use super::inspector::ask;
use super::merge::shown;
use super::pointer::{apply, middle, moved};
use super::review_line_blame::{changed_by_two, merging, rest_at, selected};
use super::support::{self, Window, has, says};

/// The size of the window the Merge page is drawn in.
const SIZE: (u32, u32) = (1480, 760);
/// What the hint says of the line Ann Lee changed on `main`, three hours before the moment of the tests.
const ANN: &str = "Ann Lee, 2 hours ago \u{2022} Fix the parser";
/// What it says of the line Bo Chen changed on `feature/map-view`.
const BO: &str = "Bo Chen, 2 hours ago \u{2022} Draw the map";
/// What it says of a line of the first commit.
const FIRST: &str = "Test Author, 3 hours ago \u{2022} Add the files";

/// A window showing the repository, with the Merge page of `one.txt` opened and read.
fn opened(repository: &Repository) -> State {
    let mut state = super::showing(repository.path().to_path_buf());
    ask(
        &mut state,
        Intent::MergeView(MergeIntent::Open(String::from("one.txt"))),
    );
    state
}

/// Something asked of the page shown, and what it starts.
fn asked(state: &mut State, intent: MergePageIntent) -> Vec<Effect> {
    let id = shown(state).id;
    support::run(state, Message::Intent(Intent::MergeView(MergeIntent::Page(id, intent))))
}

/// Rests on a line of a column, from 0, as the page does once the pointer stayed on it, running the read it starts;
/// gives how many reads of the blame it started.
fn rest(state: &mut State, column: Column, line: usize) -> usize {
    blames_started(&asked(state, MergePageIntent::Hint(Some((column, line)))))
}

/// How many reads of the blame of the lines of a version some effects start.
fn blames_started(effects: &[Effect]) -> usize {
    effects
        .iter()
        .filter(
            |effect| matches!(effect, Effect::Start(job) if matches!(job.kind, JobKind::ReadMergeLinesBlame { .. })),
        )
        .count()
}

/// The page drawn, with the pointer away from every line.
fn drawn(state: &State) -> TreeUpdate {
    Window::new(ThemeName::Dark, SIZE)
        .draw(state, &[moved(Point::new(1.0, 1.0))])
        .1
}

/// Where the lines of the page are drawn, in each column from the left, from the first line down: the places that
/// take the pointer, are as wide as a column and as tall as a line of code.
fn line_cells(window: &Window) -> Vec<Vec<Rect>> {
    let whole = Rect::new(0.0, 0.0, 4000.0, 4000.0);
    let mut cells: Vec<Rect> = window
        .pointer_targets(whole)
        .into_iter()
        .filter(|rect| rect.width > 300.0 && rect.height < 24.0 && rect.height > 10.0)
        .collect();
    cells.sort_by(|first, second| first.x.total_cmp(&second.x).then(first.y.total_cmp(&second.y)));
    cells.dedup();
    let mut columns: Vec<Vec<Rect>> = Vec::new();
    for cell in cells {
        match columns.last_mut() {
            Some(column) if column.first().is_some_and(|first| (first.x - cell.x).abs() < 1.0) => column.push(cell),
            _ => columns.push(vec![cell]),
        }
    }
    columns
}

/// The Merge page of a repository in a window, with where the lines of its columns are.
fn in_window(repository: &Repository) -> (State, Window, Vec<Vec<Rect>>) {
    let state = opened(repository);
    let mut window = Window::new(ThemeName::Dark, SIZE);
    let _ = window.draw(&state, &[moved(Point::new(1.0, 1.0))]);
    let cells = line_cells(&window);
    (state, window, cells)
}

#[test]
fn merge_view_line_blame__resting_on_a_line_of_the_current_side_says_who_last_changed_it_when_and_with_which_commit() {
    let (repository, [_, ann, _]) = merging(0);
    let (mut state, mut window, cells) = in_window(&repository);
    assert_eq!(
        cells.len(),
        3,
        "the current side, the result and the incoming side: {cells:?}"
    );
    // The second line of the current side, `B`.
    let tree = rest_at(&mut window, &mut state, middle(cells[0][1]));
    assert_eq!(shown(&state).hint, Some((Column::Current, 1)));
    assert!(says(&tree, ANN), "the hint says who last changed the line");
    assert!(says(&tree, &format!("Jan 1, 2025, 00:01 UTC \u{b7} {}", ann.short())));
    let link = views::text::blame::show_in_timeline(ann.short());
    assert!(has(&tree, Role::Button, &link));
    window.assert_snapshot("merge-line-blame-current-dark");
}

#[test]
fn merge_view_line_blame__a_line_of_the_incoming_side_and_one_of_the_base_say_their_blame_in_their_commits() {
    let (repository, _) = merging(0);
    let mut state = opened(&repository);
    // The third line of the incoming side, `C`, in the commit merged.
    assert_eq!(rest(&mut state, Column::Incoming, 2), 1);
    assert!(says(&drawn(&state), BO));
    // Its second line, `b`, is as the first commit wrote it.
    assert_eq!(rest(&mut state, Column::Incoming, 1), 0);
    assert!(says(&drawn(&state), FIRST));
    let _effects = asked(&mut state, MergePageIntent::ShowBase(true));
    assert_eq!(rest(&mut state, Column::Base, 1), 1, "the base is in the merge base");
    let tree = drawn(&state);
    assert!(says(&tree, FIRST) && !says(&tree, ANN) && !says(&tree, BO));
}

#[test]
fn merge_view_line_blame__one_read_runs_for_a_run_of_lines_of_a_side_and_none_when_the_page_opens() {
    let (repository, _) = merging(0);
    let mut state = super::showing(repository.path().to_path_buf());
    let open = Intent::MergeView(MergeIntent::Open(String::from("one.txt")));
    let opened = support::run(&mut state, Message::Intent(open));
    assert_eq!(blames_started(&opened), 0, "opening the page blames nothing");
    assert_eq!(rest(&mut state, Column::Current, 0), 1);
    assert!(says(&drawn(&state), FIRST));
    assert_eq!(rest(&mut state, Column::Current, 1), 0, "the same run of the same side");
    assert!(says(&drawn(&state), ANN));
    assert_eq!(rest(&mut state, Column::Incoming, 1), 1, "the other side");
    assert_eq!(rest(&mut state, Column::Current, 3), 0, "kept while the page is open");
    // Another `blame.ignoreWhitespaceAndMoves` blames again.
    state.settings.features.blame.ignores_whitespace = true;
    assert_eq!(rest(&mut state, Column::Current, 0), 1);
}

#[test]
fn merge_view_line_blame__the_link_selects_the_commit_in_the_timeline_and_leaves_the_page_open() {
    let (repository, [_, ann, _]) = merging(0);
    let mut state = opened(&repository);
    let page = Page::Merge(shown(&state).id);
    assert_eq!(rest(&mut state, Column::Current, 1), 1);
    let mut window = Window::new(ThemeName::Dark, SIZE);
    let link = views::text::blame::show_in_timeline(ann.short());
    let intents = window.click(&state, Role::Button, &link);
    assert!(
        intents.iter().any(|intent| matches!(
            intent,
            Intent::MergeView(MergeIntent::Page(_, MergePageIntent::ShowBlamed))
        )),
        "{intents:?}"
    );
    apply(&mut state, intents);
    assert_eq!(state.page_shown(), None, "the timeline is shown");
    assert!(state.pages.open.contains(&page), "the Merge page stays open");
    assert_eq!(selected(&state), Some(ann));
}

#[test]
fn merge_view_line_blame__resting_on_a_line_of_the_result_opens_no_hint_and_asks_nothing() {
    let (repository, _) = merging(0);
    let (mut state, mut window, cells) = in_window(&repository);
    let before = state.jobs.clone();
    let tree = rest_at(&mut window, &mut state, middle(cells[1][1]));
    assert_eq!(shown(&state).hint, None, "no hint opens");
    assert_eq!(state.jobs, before, "and nothing is read");
    assert!(!says(&tree, ANN) && !says(&tree, FIRST));
    assert_eq!(
        rest(&mut state, Column::Result, 1),
        0,
        "asked all the same, it reads nothing"
    );
    assert!(!has(&drawn(&state), Role::Button, "Show"));
}

#[test]
fn merge_view_line_blame__after_a_stash_applied_a_line_of_the_incoming_side_has_no_hint() {
    let (mut repository, _) = changed_by_two(0);
    std::fs::write(repository.path().join("one.txt"), "a\nb\nC2\nd\n").unwrap();
    let _ = repository.git(&["stash", "push", "--quiet"]);
    let _ = repository.commit("Change the second line again", &[("one.txt", "a\nB\nc2\nd\n")]);
    let _status = repository.command("git").args(["stash", "pop"]).output().unwrap();
    let mut state = opened(&repository);
    assert_eq!(rest(&mut state, Column::Incoming, 2), 1, "the lines are read");
    let tree = drawn(&state);
    assert!(
        !says(&tree, FIRST) && !has(&tree, Role::Button, "Show"),
        "and no hint is drawn for the stash"
    );
    assert_eq!(rest(&mut state, Column::Current, 0), 1);
    assert!(says(&drawn(&state), FIRST), "the current side is in HEAD");
}

#[test]
fn merge_view_line_blame__moving_the_pointer_away_before_git_answers_opens_no_hint() {
    let (repository, _) = merging(0);
    let (mut state, mut window, cells) = in_window(&repository);
    let current_b = middle(cells[0][1]);
    let _ = window.draw(&state, &[moved(current_b)]);
    window.now += Duration::from_millis(500);
    let (intents, _) = window.draw(&state, &[moved(current_b)]);
    // The read starts, and does not answer yet.
    let mut waiting = Vec::new();
    for intent in intents {
        waiting.extend(reduce(&mut state, Message::Intent(intent)));
    }
    assert_eq!(blames_started(&waiting), 1);
    let (_, tree) = window.draw(&state, &[moved(current_b)]);
    assert!(!says(&tree, ANN), "nothing to say until git answers");
    let (intents, _) = window.draw(&state, &[moved(Point::new(1.0, 1.0))]);
    let id = shown(&state).id;
    assert_eq!(
        intents,
        [Intent::MergeView(MergeIntent::Page(id, MergePageIntent::Hint(None)))],
        "the pointer left the line"
    );
    apply(&mut state, intents);
    for effect in &waiting {
        if let Effect::Start(job) = effect {
            for message in jobs::messages(job, &CancelToken::new()) {
                let _effects = support::run(&mut state, message);
            }
        }
    }
    let (_, tree) = window.draw(&state, &[moved(Point::new(1.0, 1.0))]);
    assert!(!says(&tree, ANN), "the answer opens nothing");
    // The answer is kept: resting again says it with no other read.
    let tree = rest_at(&mut window, &mut state, current_b);
    assert!(says(&tree, ANN));
    assert!(state.jobs.is_empty(), "no read runs");
}

#[test]
fn merge_view_line_blame__nothing_is_drawn_beside_the_lines_before_or_after_a_hint() {
    let (repository, _) = merging(0);
    let mut state = opened(&repository);
    let away = [moved(Point::new(1.0, 1.0))];
    let mut window = Window::new(ThemeName::Dark, SIZE);
    let _ = window.draw(&state, &away);
    let before = window.frame.to_rgba();
    assert_eq!(rest(&mut state, Column::Current, 1), 1);
    let _ = window.draw(&state, &away);
    assert_ne!(window.frame.to_rgba(), before, "the hint is drawn");
    let _effects = asked(&mut state, MergePageIntent::Hint(None));
    let _ = window.draw(&state, &away);
    assert_eq!(window.frame.to_rgba(), before, "the lines are drawn as they were");
}
