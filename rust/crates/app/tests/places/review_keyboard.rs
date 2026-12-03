//! The review from the keyboard: `F7` and `Shift+F7` go from conflict to conflict, the one in focus outlined and kept
//! in sight, and `Alt` with a letter does on it what the buttons of its card do; nothing while the box of **Edit** is
//! open.

use app::store::State;
use model::review::{ChoiceKind, ProposalSource};
use platform::accesskit::{Role, TreeUpdate};
use render::ThemeName;
use testkit::Repository;
use ui::{InputEvent, Key, Modifiers, NamedKey};
use views::Intent;
use views::page::Page;
use views::review::{ConflictCard, ConflictKey, Filter, ReviewIntent};

use super::ai::with_ai;
use super::compare::until_ended;
use super::diff::{f7, key as pressed, press};
use super::pointer::{apply, bounds};
use super::review::{NEXT_TO_EACH_OTHER, SAME_LINE, cards, file, key, merged, open, read_again, review, reviewed};
use super::support::{OperationsDriver, Window, has, says, typed};

/// A file of three conflicts: the rules propose for the first two, and nothing is proposed for the last.
const THREE: (&str, &str, &str) = (
    "a\nb\nc\nd\n1\n2\n3\n4\nw\nx\ny\nz\n5\n6\n7\n8\nk\nl\nm\n",
    "a\nB\nc\nd\n1\n2\n3\n4\nw\nX\ny\nz\n5\n6\n7\n8\nk\nL1\nm\n",
    "a\nb\nC\nd\n1\n2\n3\n4\nw\nx\nY\nz\n5\n6\n7\n8\nk\nL2\nm\n",
);

/// The size of the window of the tests, wide enough for the list beside the cards.
const SIZE: (u32, u32) = (1400, 1000);

/// A window of the tests.
fn window() -> Window {
    Window::new(ThemeName::Dark, SIZE)
}

/// `Alt` with a letter, and `Shift` too when asked.
fn alt(letter: char, modifiers: Modifiers) -> InputEvent {
    pressed(Key::Character(letter), Modifiers::ALT.with(modifiers))
}

/// Presses `Alt` with a letter.
fn press_alt(window: &mut Window, state: &mut State, letter: char) -> TreeUpdate {
    press(window, state, &[alt(letter, Modifiers::NONE)])
}

/// The conflict in focus.
fn focus(state: &State) -> Option<ConflictKey> {
    state.reviews.page.as_ref().unwrap().focus.key.clone()
}

/// The place of the conflict in focus among the conflicts of its file.
fn focused(state: &State) -> Option<usize> {
    focus(state).map(|key| key.index)
}

/// The card of the only file at a place among its conflicts.
fn card(state: &State, index: usize) -> ConflictCard {
    cards(state).into_iter().find(|card| card.key.index == index).unwrap()
}

/// The review of one file of three conflicts, in a window drawn once.
fn three() -> (Repository, State, Window) {
    let repository = merged(&[file("one.txt", THREE)]);
    let state = reviewed(&repository);
    let mut window = window();
    let _ = window.draw(&state, &[]);
    (repository, state, window)
}

#[test]
fn review_keyboard__f7_and_shift_f7_go_through_the_conflicts_shown_and_round_past_the_last() {
    let (_repository, mut state, mut window) = three();
    assert_eq!(focused(&state), None);
    assert!(says(&window.draw(&state, &[]).1, "\u{2013} / 3"));
    let tree = press(&mut window, &mut state, &[f7(Modifiers::NONE)]);
    assert_eq!(focused(&state), Some(0));
    assert!(says(&tree, "1 / 3"));
    let _ = press(&mut window, &mut state, &[f7(Modifiers::NONE)]);
    assert_eq!(focused(&state), Some(1));
    let _ = press(&mut window, &mut state, &[f7(Modifiers::SHIFT)]);
    assert_eq!(focused(&state), Some(0));
    let _ = press(&mut window, &mut state, &[f7(Modifiers::SHIFT)]);
    assert_eq!(focused(&state), Some(2), "before the first is the last");
    let tree = press(&mut window, &mut state, &[f7(Modifiers::NONE)]);
    assert_eq!(focused(&state), Some(0), "past the last is the first");
    assert!(has(&tree, Role::Button, "Next conflict (F7)"));
    assert!(has(&tree, Role::Button, "Previous conflict (Shift+F7)"));
}

#[test]
fn review_keyboard__the_conflict_in_focus_is_outlined_and_scrolled_into_sight() {
    let names: Vec<String> = (0..8).map(|index| format!("file{index}.txt")).collect();
    let files: Vec<_> = names.iter().map(|name| file(name, SAME_LINE)).collect();
    let repository = merged(&files);
    let mut state = reviewed(&repository);
    let mut window = Window::new(ThemeName::Dark, (1400, 700));
    // The header of a file over its cards, to the right of the list of the files.
    let header = |tree: &TreeUpdate, name: &str| {
        tree.nodes
            .iter()
            .filter(|(_, node)| node.value() == Some(name))
            .filter_map(|(_, node)| node.bounds())
            .find(|bounds| bounds.x0 > 500.0)
    };
    let tree = window.draw(&state, &[]).1;
    assert!(header(&tree, "file0.txt").is_some());
    assert!(
        header(&tree, "file7.txt").is_none(),
        "the last file is below the end of the page"
    );
    let _ = press(&mut window, &mut state, &[f7(Modifiers::SHIFT)]);
    assert_eq!(focus(&state).map(|key| key.path), Some(String::from("file7.txt")));
    let tree = window.draw(&state, &[]).1;
    assert!(header(&tree, "file0.txt").is_none(), "the page scrolled");
    let last = header(&tree, "file7.txt").unwrap();
    assert!(last.y0 > 0.0 && last.y1 < 700.0, "the card in focus is in sight");

    let (_repository, mut state, mut window) = three();
    let _ = press(&mut window, &mut state, &[f7(Modifiers::NONE), f7(Modifiers::NONE)]);
    let _ = window.draw(&state, &[]);
    window.assert_snapshot("review-keyboard-focus-dark");
}

#[test]
fn review_keyboard__alt_a_accepts_the_conflict_in_focus_which_folds_and_alt_a_again_takes_it_back() {
    let (_repository, mut state, mut window) = three();
    let _ = press_alt(&mut window, &mut state, 'a');
    assert!(
        cards(&state).iter().all(|card| !card.is_accepted),
        "no conflict is in focus"
    );
    let _ = press(&mut window, &mut state, &[f7(Modifiers::NONE)]);
    let tree = press_alt(&mut window, &mut state, 'a');
    let first = card(&state, 0);
    assert!(first.is_accepted && first.shown.is_folded);
    assert_eq!(focused(&state), Some(0), "the focus stays");
    assert!(has(&tree, Role::Button, "Write 1 resolution"));
    let _ = press_alt(&mut window, &mut state, 'a');
    assert!(!card(&state, 0).is_accepted);
}

#[test]
fn review_keyboard__alt_c_and_alt_i_take_a_side_accepted_and_do_nothing_for_the_side_the_proposal_takes() {
    let repository = merged(&[file("one.txt", SAME_LINE)]);
    let mut state = reviewed(&repository);
    let mut window = window();
    let _ = window.draw(&state, &[]);
    let _ = press(&mut window, &mut state, &[f7(Modifiers::NONE)]);
    let source = |state: &State| card(state, 0).proposal.map(|proposal| proposal.source);
    let _ = press_alt(&mut window, &mut state, 'i');
    assert_eq!(source(&state), Some(ProposalSource::Choice(ChoiceKind::IncomingOnly)));
    assert!(card(&state, 0).is_accepted);
    let _ = press_alt(&mut window, &mut state, 'c');
    assert_eq!(source(&state), Some(ProposalSource::Choice(ChoiceKind::CurrentOnly)));
    let only = key(&state, "one.txt", 0);
    review(&mut state, ReviewIntent::TakeBack(only));
    let before = card(&state, 0);
    let (intents, _) = window.draw(&state, &[alt('c', Modifiers::NONE)]);
    assert_eq!(intents, [], "the current side is what is proposed");
    assert_eq!(card(&state, 0), before);
}

#[test]
fn review_keyboard__alt_q_asks_the_ai_about_the_conflict_in_focus_and_not_about_one_the_rules_propose_for() {
    let repository = merged(&[file("one.txt", THREE)]);
    let mut state = with_ai(&repository);
    open(&mut state);
    let mut window = window();
    let _ = window.draw(&state, &[]);
    let _ = press(&mut window, &mut state, &[f7(Modifiers::NONE)]);
    let _ = press_alt(&mut window, &mut state, 'q');
    assert_eq!(state.reviews.questions.asked.len(), 0, "the rules propose for it");
    let _ = press(&mut window, &mut state, &[f7(Modifiers::SHIFT)]);
    assert_eq!(focused(&state), Some(2));
    let _ = press_alt(&mut window, &mut state, 'q');
    let asked: Vec<_> = state.reviews.questions.asked.values().collect();
    assert_eq!(asked.len(), 1);
    assert_eq!(asked[0].conflict.1, card(&state, 2).key.fingerprint);
}

#[test]
fn review_keyboard__alt_l_folds_and_unfolds_the_conflict_in_focus_and_alt_m_opens_its_merge_page() {
    let (_repository, mut state, mut window) = three();
    let _ = press(&mut window, &mut state, &[f7(Modifiers::NONE), f7(Modifiers::NONE)]);
    assert_eq!(focused(&state), Some(1));
    let _ = press_alt(&mut window, &mut state, 'l');
    assert!(card(&state, 1).shown.is_folded);
    assert!(!card(&state, 0).shown.is_folded);
    let _ = press_alt(&mut window, &mut state, 'l');
    assert!(!card(&state, 1).shown.is_folded);
    let line = card(&state, 1).line;
    let (intents, _) = window.draw(&state, &[alt('m', Modifiers::NONE)]);
    let open = views::merge_view::MergeIntent::OpenAt(String::from("one.txt"), line);
    assert_eq!(intents, [Intent::MergeView(open)]);
    apply(&mut state, intents);
    assert!(matches!(state.page_shown(), Some(Page::Merge(_))));
}

#[test]
fn review_keyboard__alt_w_writes_the_resolutions_accepted_and_does_nothing_while_none_is() {
    let (repository, mut state, mut window) = three();
    let (intents, _) = window.draw(&state, &[alt('w', Modifiers::NONE)]);
    assert_eq!(intents, [], "nothing is accepted");
    let _ = press(&mut window, &mut state, &[f7(Modifiers::NONE)]);
    let _ = press_alt(&mut window, &mut state, 'a');
    let (intents, _) = window.draw(&state, &[alt('w', Modifiers::NONE)]);
    assert_eq!(intents, [Intent::Review(ReviewIntent::Write)]);
    let driver = OperationsDriver::new();
    driver.intent(&mut state, Intent::Review(ReviewIntent::Write));
    until_ended(&driver, &mut state);
    let text = std::fs::read_to_string(repository.path().join("one.txt")).unwrap();
    assert!(
        text.starts_with("a\nB\nC\nd\n"),
        "the first conflict was written: {text}"
    );
    assert_eq!(text.matches("<<<<<<<").count(), 2);
}

#[test]
fn review_keyboard__with_the_box_of_edit_open_the_keys_do_nothing_and_a_letter_goes_into_the_box() {
    let repository = merged(&[file("one.txt", NEXT_TO_EACH_OTHER)]);
    let mut state = reviewed(&repository);
    let mut window = window();
    let _ = press(&mut window, &mut state, &[f7(Modifiers::NONE)]);
    assert_eq!(focused(&state), Some(0));
    let intents = window.click(&state, Role::Button, "Edit");
    apply(&mut state, intents);
    let _ = window.draw(&state, &[]);
    let in_the_box = |state: &State| {
        let lines = state.reviews.lines.as_ref().unwrap();
        lines.document.buffer().text().to_owned()
    };
    let before = in_the_box(&state);
    let events = [
        f7(Modifiers::NONE),
        alt('a', Modifiers::NONE),
        alt('w', Modifiers::NONE),
        alt('a', Modifiers::SHIFT),
        typed("a"),
    ];
    let _ = press(&mut window, &mut state, &events);
    assert_eq!(in_the_box(&state), format!("a{before}"));
    assert_eq!(focused(&state), Some(0));
    assert!(!card(&state, 0).is_accepted);
    let escape = pressed(Key::Named(NamedKey::Escape), Modifiers::NONE);
    let _ = press(&mut window, &mut state, &[escape]);
    let _ = press_alt(&mut window, &mut state, 'a');
    assert!(card(&state, 0).is_accepted, "the keys act again once the box is closed");
}

#[test]
fn review_keyboard__f7_goes_through_what_the_filter_shows_and_a_conflict_written_leaves_the_focus() {
    let (_repository, mut state, mut window) = three();
    let first = key(&state, "one.txt", 0);
    review(&mut state, ReviewIntent::Accept(first));
    review(&mut state, ReviewIntent::Filter(Filter::NotAccepted));
    let tree = press(&mut window, &mut state, &[f7(Modifiers::NONE)]);
    assert_eq!(focused(&state), Some(1));
    assert!(says(&tree, "1 / 2"));
    let _ = press(&mut window, &mut state, &[f7(Modifiers::NONE), f7(Modifiers::NONE)]);
    assert_eq!(focused(&state), Some(1), "round the two conflicts shown");
    review(&mut state, ReviewIntent::Filter(Filter::FromTheAi));
    assert_eq!(focused(&state), None, "the filter no longer shows it");

    review(&mut state, ReviewIntent::Filter(Filter::All));
    let _ = press(&mut window, &mut state, &[f7(Modifiers::NONE)]);
    assert_eq!(focused(&state), Some(0));
    let driver = OperationsDriver::new();
    driver.intent(&mut state, Intent::Review(ReviewIntent::Write));
    until_ended(&driver, &mut state);
    read_again(&mut state);
    assert_eq!(cards(&state).len(), 2);
    assert_eq!(focus(&state), None, "its conflict was written");
}

#[test]
fn review_keyboard__accept_clicked_on_a_card_puts_the_focus_on_it() {
    let (_repository, mut state, mut window) = three();
    let tree = window.draw(&state, &[]).1;
    let _first = bounds(&tree, Role::Button, "Accept");
    let intents = window.click(&state, Role::Button, "Accept");
    apply(&mut state, intents);
    assert_eq!(focused(&state), Some(0));
    assert!(card(&state, 0).is_accepted);
}
