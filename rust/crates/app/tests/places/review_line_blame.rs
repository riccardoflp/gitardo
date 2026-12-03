//! The hint of a line of a conflict in the review (`review.line-blame`), drawn from the store on repositories made for
//! each test: who last changed a line of a side, a line proposed, a line of the base and a line a side took out; one
//! `git blame` for a conflict and a version; the link to the timeline; and nothing drawn beside the lines.

use std::time::Duration;

use app::store::{Effect, JobKind, Message, State, reduce};
use app::work::jobs;
use git::CancelToken;
use model::CommitId;
use model::review::{ChoiceKind, Which};
use platform::accesskit::{Role, TreeUpdate};
use render::{Point, Rect, ThemeName};
use testkit::Repository;
use views::Intent;
use views::graph::Selected;
use views::page::Page;
use views::review::{ConflictKey, HintLine, HintTarget, Layout, ReviewIntent};

use super::pointer::{apply, moved, rect};
use super::review::{cards, key, reviewed};
use super::support::{self, Window, has, says};

/// The size of the window the review is drawn in.
const SIZE: (u32, u32) = (1480, 1000);
/// What the hint says of the line Ann Lee changed on `main`, three hours before the moment of the tests.
const ANN: &str = "Ann Lee, 2 hours ago \u{2022} Fix the parser";
/// What it says of the line Bo Chen changed on `feature/map-view`.
const BO: &str = "Bo Chen, 2 hours ago \u{2022} Draw the map";
/// What it says of a line of the first commit.
const FIRST: &str = "Test Author, 3 hours ago \u{2022} Add the files";

/// Commits a file as someone, and gives the commit.
fn commit_as(repository: &mut Repository, author: &str, message: &str, file: (&str, &str)) -> CommitId {
    let _ = repository.commit(message, &[file]);
    let _ = repository.git(&[
        "commit",
        "--quiet",
        "--amend",
        "--no-edit",
        &format!("--author={author}"),
    ]);
    CommitId::parse(repository.git(&["rev-parse", "HEAD"]).trim()).unwrap()
}

/// `one.txt`, `a b c d` one a line, whose second line Ann Lee changed on `main` with **Fix the parser** and whose
/// third Bo Chen changed on `feature/map-view` with **Draw the map**, with some commits with no file after the first;
/// and the first commit, Ann Lee's and Bo Chen's.
pub(super) fn changed_by_two(empty_commits: usize) -> (Repository, [CommitId; 3]) {
    let mut repository = Repository::new();
    let first = repository.commit("Add the files", &[("one.txt", "a\nb\nc\nd\n")]);
    for number in 0..empty_commits {
        let _ = repository.git(&["commit", "--quiet", "--allow-empty", "-m", &format!("Commit {number}")]);
    }
    repository.branch("feature/map-view");
    let ann = commit_as(
        &mut repository,
        "Ann Lee <ann@example.com>",
        "Fix the parser",
        ("one.txt", "a\nB\nc\nd\n"),
    );
    repository.checkout("feature/map-view");
    let bo = commit_as(
        &mut repository,
        "Bo Chen <bo@example.com>",
        "Draw the map",
        ("one.txt", "a\nb\nC\nd\n"),
    );
    repository.checkout("main");
    (repository, [CommitId::parse(&first).unwrap(), ann, bo])
}

/// The repository of [`changed_by_two`] with the merge of `feature/map-view` into `main` stopped on the conflict.
pub(super) fn merging(empty_commits: usize) -> (Repository, [CommitId; 3]) {
    let (repository, commits) = changed_by_two(empty_commits);
    let _status = repository
        .command("git")
        .args(["merge", "--no-ff", "--no-edit", "feature/map-view"])
        .output()
        .unwrap();
    (repository, commits)
}

/// The line of the only conflict of the page.
fn target(state: &State, line: HintLine) -> HintTarget {
    HintTarget {
        key: only_key(state),
        line,
    }
}

/// The key of the only conflict of the page.
fn only_key(state: &State) -> ConflictKey {
    key(state, "one.txt", 0)
}

/// Rests on a line as the page does once the pointer stayed on it, running the read it starts; gives how many
/// `git blame` it started.
fn rest(state: &mut State, line: HintLine) -> usize {
    let hint = ReviewIntent::Hint(Some(target(state, line)));
    blames_started(&support::run(state, Message::Intent(Intent::Review(hint))))
}

/// How many reads of the blame of the lines of a conflict some effects start.
fn blames_started(effects: &[Effect]) -> usize {
    effects
        .iter()
        .filter(|effect| matches!(effect, Effect::Start(job) if matches!(job.kind, JobKind::ReadLinesBlame { .. })))
        .count()
}

/// The page drawn, with the pointer away from every line.
fn drawn(state: &State) -> TreeUpdate {
    Window::new(ThemeName::Dark, SIZE)
        .draw(state, &[moved(Point::new(1.0, 1.0))])
        .1
}

/// Where the screen reader is told a line of the columns is, each place that says it, from the left.
fn lines_saying(tree: &TreeUpdate, text: &str) -> Vec<Rect> {
    let mut found: Vec<Rect> = tree
        .nodes
        .iter()
        .filter(|(_, node)| node.role() == Role::Label && (node.label() == Some(text) || node.value() == Some(text)))
        .filter_map(|(_, node)| node.bounds())
        .map(rect)
        .filter(|found| found.width > 100.0)
        .collect();
    found.sort_by(|first, second| first.x.total_cmp(&second.x));
    found
}

/// The middle of a rectangle.
fn middle(rect: Rect) -> Point {
    Point::new(rect.x + rect.width * 0.5, rect.y + rect.height * 0.5)
}

/// Moves the pointer to a point, lets it rest there half a second, and gives the store what the page asks; then
/// draws the page again, and gives what it says.
pub(super) fn rest_at(window: &mut Window, state: &mut State, point: Point) -> TreeUpdate {
    let _ = window.draw(state, &[moved(point)]);
    window.now += Duration::from_millis(500);
    let (intents, _) = window.draw(state, &[moved(point)]);
    apply(state, intents);
    window.draw(state, &[moved(point)]).1
}

/// The review of a repository in Columns, in a window, with where its lines are.
fn in_columns(repository: &Repository) -> (State, Window, TreeUpdate) {
    let mut state = reviewed(repository);
    let _effects = support::run(
        &mut state,
        Message::Intent(Intent::Review(ReviewIntent::Layout(Layout::Columns))),
    );
    let mut window = Window::new(ThemeName::Dark, SIZE);
    let (_, tree) = window.draw(&state, &[moved(Point::new(1.0, 1.0))]);
    (state, window, tree)
}

/// The commit selected in the timeline.
pub(super) fn selected(state: &State) -> Option<CommitId> {
    match &state.timeline.selected {
        Some(Selected::Commit(commit)) => Some(commit.clone()),
        _ => None,
    }
}

#[test]
fn review_line_blame__resting_on_a_line_of_the_current_side_says_who_last_changed_it_when_and_with_which_commit() {
    let (repository, [_, ann, _]) = merging(0);
    let (mut state, mut window, tree) = in_columns(&repository);
    let current_b = *lines_saying(&tree, "B").first().unwrap();
    let tree = rest_at(&mut window, &mut state, middle(current_b));
    assert!(says(&tree, ANN), "the hint says who last changed the line");
    assert!(says(&tree, &format!("Jan 1, 2025, 00:01 UTC \u{b7} {}", ann.short())));
    let link = views::text::blame::show_in_timeline(ann.short());
    assert!(has(&tree, Role::Button, &link));
    assert!(
        !says(&tree, "From main"),
        "a line of a side says nothing before its blame"
    );
    window.assert_snapshot("review-line-blame-side-dark");
}

#[test]
fn review_line_blame__a_line_proposed_from_the_incoming_side_says_so_and_under_it_its_blame_in_the_commit_merged() {
    let (repository, [_, _, bo]) = merging(0);
    let (mut state, mut window, tree) = in_columns(&repository);
    let [proposed_c, _incoming_c] = lines_saying(&tree, "C")[..] else {
        panic!("C is proposed and on the incoming side");
    };
    let tree = rest_at(&mut window, &mut state, middle(proposed_c));
    assert!(says(&tree, "From feature/map-view"));
    assert!(says(&tree, BO));
    assert!(has(
        &tree,
        Role::Button,
        &views::text::blame::show_in_timeline(bo.short())
    ));
    window.assert_snapshot("review-line-blame-proposed-dark");
    // In Cards too, where the line proposed had only its tooltip.
    let mut state = reviewed(&repository);
    assert_eq!(rest(&mut state, HintLine::Proposed(1)), 1);
    let tree = drawn(&state);
    assert!(says(&tree, "From feature/map-view") && says(&tree, BO));
}

#[test]
fn review_line_blame__a_line_neither_side_has_says_it_is_new_and_has_no_blame() {
    let (repository, _) = merging(0);
    let (mut state, mut window, _) = in_columns(&repository);
    let known = (String::from("one.txt"), only_key(&state).fingerprint);
    let folder = state.reviews.page.as_ref().unwrap().folder.clone();
    let written = vec![String::from("B"), String::from("written();")];
    state.reviews.written.push((folder.clone(), known.clone(), written));
    state.reviews.choices.push((folder, known, ChoiceKind::Written));
    let unfold = ReviewIntent::Fold(only_key(&state), false);
    let _effects = support::run(&mut state, Message::Intent(Intent::Review(unfold)));
    let card = cards(&state).remove(0);
    assert_eq!(card.spots.of(HintLine::Proposed(1)), None, "a new line is in no commit");
    assert!(card.spots.of(HintLine::Proposed(0)).is_some());
    assert_eq!(
        views::review::first_words(
            &card,
            &state
                .reviews
                .page
                .as_ref()
                .unwrap()
                .readout
                .as_ref()
                .unwrap()
                .read
                .sides,
            HintLine::Proposed(1)
        )
        .as_deref(),
        Some("New: neither side has this line")
    );
    let (_, tree) = window.draw(&state, &[moved(Point::new(1.0, 1.0))]);
    let new_line = *lines_saying(&tree, "written();").first().unwrap();
    let before = state.clone();
    let tree = rest_at(&mut window, &mut state, middle(new_line));
    assert_eq!(state.reviews.page.as_ref().unwrap().hint, None, "no hint opens");
    assert_eq!(state.jobs, before.jobs, "and no blame is read");
    assert!(!says(&tree, ANN) && !says(&tree, BO) && !says(&tree, FIRST));
    // The tooltip of the line, as before, once the pointer stayed long enough for one.
    window.now += Duration::from_secs(1);
    let _ = window.draw(&state, &[moved(middle(new_line))]);
    window.assert_snapshot("review-line-blame-new-dark");
}

#[test]
fn review_line_blame__a_line_of_the_base_and_a_line_a_side_took_out_say_their_blame_in_the_merge_base() {
    let (repository, _) = merging(0);
    let mut state = reviewed(&repository);
    for shown in [
        ReviewIntent::ToggleSides(only_key(&state)),
        ReviewIntent::ToggleBase(only_key(&state)),
    ] {
        let _effects = support::run(&mut state, Message::Intent(Intent::Review(shown)));
    }
    // What `main` changed: `b` taken out, `B` written, `c` alike.
    assert_eq!(rest(&mut state, HintLine::Row(Which::Current, 0)), 1);
    let tree = drawn(&state);
    assert!(says(&tree, "Taken out by main"), "the line taken out says by whom");
    assert!(says(&tree, FIRST), "and who had written it");
    assert_eq!(
        rest(&mut state, HintLine::Base(1)),
        0,
        "the base of the conflict is blamed once"
    );
    let tree = drawn(&state);
    assert!(says(&tree, FIRST));
    assert!(!says(&tree, "Taken out by main"));
    assert_eq!(rest(&mut state, HintLine::Row(Which::Current, 1)), 1);
    assert!(
        says(&drawn(&state), ANN),
        "the line the side wrote is blamed in the side"
    );
}

#[test]
fn review_line_blame__one_git_blame_runs_for_a_conflict_and_a_version_and_none_when_the_review_opens() {
    let (repository, _) = merging(0);
    let mut state = super::showing(repository.path().to_path_buf());
    state.settings.features.conflicts_auto_resolve = true;
    let open = views::search::SearchIntent::ChooseQuick(views::search::QuickChoice::Command(
        views::search::QuickCommand::ReviewConflicts,
    ));
    let opened = support::run(&mut state, Message::Intent(Intent::Search(open)));
    assert_eq!(blames_started(&opened), 0, "opening the review blames nothing");
    let columns = ReviewIntent::Layout(Layout::Columns);
    let _effects = support::run(&mut state, Message::Intent(Intent::Review(columns)));
    assert_eq!(rest(&mut state, HintLine::Column(Which::Current, 0)), 1);
    assert_eq!(
        rest(&mut state, HintLine::Column(Which::Current, 1)),
        0,
        "the same side of the same conflict"
    );
    assert!(says(&drawn(&state), FIRST));
    assert_eq!(
        rest(&mut state, HintLine::Proposed(0)),
        0,
        "a line proposed from that side"
    );
    assert_eq!(
        rest(&mut state, HintLine::Column(Which::Incoming, 1)),
        1,
        "the other side"
    );
    assert_eq!(rest(&mut state, HintLine::Proposed(1)), 0);
    assert_eq!(
        rest(&mut state, HintLine::Column(Which::Current, 0)),
        0,
        "kept while the page is open"
    );
    // Another `blame.ignoreWhitespaceAndMoves` blames again.
    state.settings.features.blame.ignores_whitespace = true;
    assert_eq!(rest(&mut state, HintLine::Column(Which::Current, 0)), 1);
}

#[test]
fn review_line_blame__the_link_selects_the_commit_in_the_timeline_loading_it_when_it_is_further_back() {
    let (repository, [first, ..]) = merging(150);
    let mut state = super::window();
    state.settings.page_size = model::graph::PageSize::from_setting(Some(100.0));
    state.settings.features.conflicts_auto_resolve = true;
    let mut held = std::collections::VecDeque::new();
    let _ = support::run_holding(
        &mut state,
        Message::Started {
            folders: vec![repository.path().to_path_buf()],
        },
        &mut held,
    );
    assert!(!state.timeline.layout.shown_of.contains_key(&first), "not loaded yet");
    super::review::open(&mut state);
    let columns = ReviewIntent::Layout(Layout::Columns);
    let _effects = support::run_holding(&mut state, Message::Intent(Intent::Review(columns)), &mut held);
    // The second line of the current side, `c`, is as the first commit wrote it.
    assert_eq!(rest(&mut state, HintLine::Column(Which::Current, 1)), 1);
    let mut window = Window::new(ThemeName::Dark, SIZE);
    let link = views::text::blame::show_in_timeline(first.short());
    let intents = window.click(&state, Role::Button, &link);
    assert!(
        intents.contains(&Intent::Review(ReviewIntent::ShowCommit(first.clone()))),
        "{intents:?}"
    );
    apply(&mut state, intents);
    support::give_held(&mut state, &mut held);
    assert_eq!(state.page_shown(), None, "the timeline is shown");
    assert!(state.pages.open.contains(&Page::Review), "the review stays open");
    assert!(state.timeline.layout.shown_of.contains_key(&first), "loaded");
    assert_eq!(selected(&state), Some(first));
}

#[test]
fn review_line_blame__after_a_stash_applied_the_incoming_side_has_no_hint_and_a_line_proposed_from_it_only_its_origin()
{
    let (mut repository, _) = changed_by_two(0);
    std::fs::write(repository.path().join("one.txt"), "a\nb\nC2\nd\n").unwrap();
    let _ = repository.git(&["stash", "push", "--quiet"]);
    let _ = repository.commit("Change the second line again", &[("one.txt", "a\nB\nc2\nd\n")]);
    let _status = repository.command("git").args(["stash", "pop"]).output().unwrap();
    let mut state = reviewed(&repository);
    let incoming = ReviewIntent::Choose(only_key(&state), ChoiceKind::IncomingOnly);
    let _effects = support::run(&mut state, Message::Intent(Intent::Review(incoming)));
    let card = cards(&state).remove(0);
    assert!(card.spots.incoming.iter().all(Option::is_none), "{:?}", card.spots);
    assert!(card.spots.proposed.iter().all(Option::is_none), "{:?}", card.spots);
    assert!(
        card.spots.current.iter().any(Option::is_some),
        "the current side is in HEAD"
    );
    let sides = &state
        .reviews
        .page
        .as_ref()
        .unwrap()
        .readout
        .as_ref()
        .unwrap()
        .read
        .sides;
    let said = views::review::first_words(&card, sides, HintLine::Proposed(0));
    assert!(
        said.is_some_and(|said| said.starts_with("From ")),
        "the line proposed says where it comes from"
    );
    assert_eq!(
        rest(&mut state, HintLine::Column(Which::Incoming, 0)),
        0,
        "nothing is read for the stash"
    );
    let tree = drawn(&state);
    assert!(
        !says(&tree, FIRST) && !has(&tree, Role::Button, "Show"),
        "and no hint is drawn"
    );
}

#[test]
fn review_line_blame__moving_the_pointer_away_before_git_answers_opens_no_hint() {
    let (repository, _) = merging(0);
    let (mut state, mut window, tree) = in_columns(&repository);
    let current_b = *lines_saying(&tree, "B").first().unwrap();
    let _ = window.draw(&state, &[moved(middle(current_b))]);
    window.now += Duration::from_millis(500);
    let (intents, _) = window.draw(&state, &[moved(middle(current_b))]);
    // The read starts, and does not answer yet.
    let mut waiting = Vec::new();
    for intent in intents {
        waiting.extend(reduce(&mut state, Message::Intent(intent)));
    }
    assert_eq!(blames_started(&waiting), 1);
    let (_, tree) = window.draw(&state, &[moved(middle(current_b))]);
    assert!(!says(&tree, ANN), "nothing to say until git answers");
    let (intents, _) = window.draw(&state, &[moved(Point::new(1.0, 1.0))]);
    assert_eq!(
        intents,
        [Intent::Review(ReviewIntent::Hint(None))],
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
    let tree = rest_at(&mut window, &mut state, middle(current_b));
    assert!(says(&tree, ANN));
    assert!(state.jobs.is_empty(), "no read runs");
}

#[test]
fn review_line_blame__nothing_is_drawn_beside_the_lines_in_cards_and_in_columns_before_or_after_a_hint() {
    let (repository, _) = merging(0);
    for layout in [Layout::Cards, Layout::Columns] {
        let mut state = reviewed(&repository);
        let _effects = support::run(
            &mut state,
            Message::Intent(Intent::Review(ReviewIntent::Layout(layout))),
        );
        let away = [moved(Point::new(1.0, 1.0))];
        let mut window = Window::new(ThemeName::Dark, SIZE);
        let _ = window.draw(&state, &away);
        let before = window.frame.to_rgba();
        assert_eq!(rest(&mut state, HintLine::Proposed(0)), 1);
        let _ = window.draw(&state, &away);
        assert_ne!(window.frame.to_rgba(), before, "the hint is drawn");
        let close = ReviewIntent::Hint(None);
        let _effects = support::run(&mut state, Message::Intent(Intent::Review(close)));
        let _ = window.draw(&state, &away);
        assert_eq!(
            window.frame.to_rgba(),
            before,
            "{layout:?}: the lines are drawn as they were"
        );
    }
}
