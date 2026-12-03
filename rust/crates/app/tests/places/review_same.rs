//! The conflicts of the review that are the same: each says how many others are, **Accept** takes one alone, and
//! **Accept all N** gives the resolution of a card to the others and accepts them, with no question to the AI.

use app::store::{Message, State};
use model::review::{ChoiceKind, ProposalSource};
use platform::accesskit::Role;
use render::ThemeName;
use testkit::Repository;
use views::Intent;
use views::review::{ConflictCard, ReviewIntent};

use super::ai::{answer, questions, with_ai};
use super::compare::until_ended;
use super::review::{NEXT_TO_EACH_OTHER, SAME_LINE, cards, drawn, file, key, merged, open, review, reviewed};
use super::support::{OperationsDriver, Window, has, run, says};

/// A file where the rules propose for the same conflict twice.
const TWICE: (&str, &str, &str) = (
    "a\nb\nc\nd\n1\n2\n3\n4\n5\n6\na\nb\nc\nd\n",
    "a\nB\nc\nd\n1\n2\n3\n4\n5\n6\na\nB\nc\nd\n",
    "a\nb\nC\nd\n1\n2\n3\n4\n5\n6\na\nb\nC\nd\n",
);
/// A file where the same conflict with nothing proposed comes twice.
const TWICE_UNPROPOSED: (&str, &str, &str) = (
    "a\nb\nc\n1\n2\n3\n4\n5\n6\na\nb\nc\n",
    "a\nB1\nc\n1\n2\n3\n4\n5\n6\na\nB1\nc\n",
    "a\nB2\nc\n1\n2\n3\n4\n5\n6\na\nB2\nc\n",
);
/// A file of JSON whose one line, a version, was changed in two ways.
const VERSIONS: (&str, &str, &str) = (
    "{\n  \"version\": \"1.2.0\"\n}\n",
    "{\n  \"version\": \"1.2.1\"\n}\n",
    "{\n  \"version\": \"1.3.0\"\n}\n",
);

/// The card of a file at a place among its conflicts.
fn card(state: &State, path: &str, index: usize) -> ConflictCard {
    cards(state)
        .into_iter()
        .find(|card| card.key.path == path && card.key.index == index)
        .unwrap()
}

/// **Accept all N** asked on the conflict of a file; gives the effects.
fn accept_same(state: &mut State, path: &str) -> Vec<app::store::Effect> {
    let key = key(state, path, 0);
    run(state, Message::Intent(Intent::Review(ReviewIntent::AcceptSame(key))))
}

/// Which cards are accepted, in the order of the page.
fn accepted(state: &State) -> Vec<bool> {
    cards(state).iter().map(|card| card.is_accepted).collect()
}

/// Every card unfolded, and its file, so that its buttons are drawn.
fn unfolded(state: &mut State) {
    for card in cards(state) {
        review(state, ReviewIntent::FoldFile(card.key.path.clone(), false));
        review(state, ReviewIntent::Fold(card.key, false));
    }
}

/// The same conflict the rules leave, in `a.txt` and in `b.txt`.
fn unproposed_in_two() -> Repository {
    merged(&[file("a.txt", SAME_LINE), file("b.txt", SAME_LINE)])
}

#[test]
fn review_accept__of_two_conflicts_of_a_file_that_are_the_same_accept_on_one_leaves_the_other() {
    let repository = merged(&[file("one.txt", TWICE)]);
    let mut state = reviewed(&repository);
    let (first, second) = (card(&state, "one.txt", 0), card(&state, "one.txt", 1));
    assert_eq!(first.key.fingerprint, second.key.fingerprint);
    review(&mut state, ReviewIntent::Accept(second.key.clone()));
    assert_eq!(accepted(&state), [false, true]);
    assert!(has(&drawn(&state), Role::Button, "Write 1 resolution"));
    let driver = OperationsDriver::new();
    driver.intent(&mut state, Intent::Review(ReviewIntent::Write));
    until_ended(&driver, &mut state);
    let text = std::fs::read_to_string(repository.path().join("one.txt")).unwrap();
    assert_eq!(text.matches("<<<<<<<").count(), 1, "one conflict is left marked");
    assert!(text.ends_with("a\nB\nC\nd\n"), "the second was written: {text}");
    review(&mut state, ReviewIntent::Accept(first.key));
    review(&mut state, ReviewIntent::TakeBack(second.key));
    assert_eq!(accepted(&state).first(), Some(&true));
}

#[test]
fn review_accept_same__each_card_of_the_same_conflict_in_two_files_says_so_and_names_the_other() {
    let repository = merged(&[
        file("a.txt", NEXT_TO_EACH_OTHER),
        file("b.txt", NEXT_TO_EACH_OTHER),
        file("c.txt", SAME_LINE),
    ]);
    let state = reviewed(&repository);
    let (first, second, alone) = (
        card(&state, "a.txt", 0),
        card(&state, "b.txt", 0),
        card(&state, "c.txt", 0),
    );
    let named = |card: &ConflictCard| -> Vec<(String, usize)> {
        card.same
            .iter()
            .map(|same| (same.key.path.clone(), same.line))
            .collect()
    };
    assert_eq!(named(&first), [(String::from("b.txt"), second.line)]);
    assert_eq!(named(&second), [(String::from("a.txt"), first.line)]);
    assert_eq!(named(&alone), []);
    let tree = drawn(&state);
    assert!(says(&tree, "Same as 1 other"));
    assert!(!says(&tree, "Same as 2 others"));
    assert_eq!(
        views::text::review::same_places("a.txt", &[("a.txt", 40), ("src/b.rs", 12)]),
        "In this file at line 40; in src/b.rs at line 12"
    );
}

#[test]
fn review_accept_same__accept_all_2_on_a_proposal_of_the_rules_accepts_both_conflicts() {
    let repository = merged(&[file("a.txt", NEXT_TO_EACH_OTHER), file("b.txt", NEXT_TO_EACH_OTHER)]);
    let mut state = reviewed(&repository);
    let mut window = Window::new(ThemeName::Dark, (1400, 1000));
    let _ = window.draw(&state, &[]);
    for intent in window.click(&state, Role::Button, "Accept all 2") {
        let _effects = run(&mut state, Message::Intent(intent));
    }
    assert_eq!(accepted(&state), [true, true]);
    assert!(has(&window.draw(&state, &[]).1, Role::Button, "Write 2 resolutions"));
}

#[test]
fn review_accept_same__a_choice_is_made_on_the_other_too_and_dropping_it_there_brings_back_what_was_proposed() {
    let repository = unproposed_in_two();
    let mut state = reviewed(&repository);
    let (first, second) = (key(&state, "a.txt", 0), key(&state, "b.txt", 0));
    review(&mut state, ReviewIntent::Choose(first, ChoiceKind::IncomingOnly));
    assert_eq!(accepted(&state), [true, false]);
    assert!(
        card(&state, "b.txt", 0).proposal.is_none(),
        "nothing before it is asked"
    );
    let _effects = accept_same(&mut state, "a.txt");
    let other = card(&state, "b.txt", 0);
    assert_eq!(
        other.proposal.map(|proposal| proposal.source),
        Some(ProposalSource::Choice(ChoiceKind::IncomingOnly))
    );
    assert_eq!(accepted(&state), [true, true]);
    review(&mut state, ReviewIntent::DropChoice(second));
    assert!(card(&state, "b.txt", 0).proposal.is_none());
    assert_eq!(accepted(&state), [true, false]);
}

#[test]
fn review_accept_same__an_answer_of_the_ai_becomes_the_proposal_of_the_other_with_no_question() {
    let repository = unproposed_in_two();
    let mut state = with_ai(&repository);
    open(&mut state);
    let first = key(&state, "a.txt", 0);
    let ask = Message::Intent(Intent::Review(ReviewIntent::AskAi(Some(first))));
    let asked = questions(&run(&mut state, ask));
    assert_eq!(asked.len(), 1);
    let _effects = run(&mut state, answer(asked[0].id, "both();"));
    assert!(
        card(&state, "b.txt", 0).proposal.is_none(),
        "the other file is not answered for"
    );
    let effects = accept_same(&mut state, "a.txt");
    assert_eq!(questions(&effects).len(), 0);
    let other = card(&state, "b.txt", 0).proposal.unwrap();
    assert!(matches!(other.source, ProposalSource::Ai { .. }));
    assert_eq!(other.lines.first().map(|line| line.line.text.as_str()), Some("both();"));
    assert_eq!(accepted(&state), [true, true]);
}

#[test]
fn review_accept_same__a_warning_nothing_proposed_or_all_accepted_offer_no_accept_all() {
    let repository = merged(&[file("a.json", VERSIONS), file("b.json", VERSIONS)]);
    let mut state = reviewed(&repository);
    assert!(!has(&drawn(&state), Role::Button, "Accept all 2"), "nothing proposed");
    let first = key(&state, "a.json", 0);
    review(&mut state, ReviewIntent::Choose(first, ChoiceKind::BothCurrentFirst));
    assert_ne!(card(&state, "a.json", 0).proposal.unwrap().warnings.len(), 0);
    unfolded(&mut state);
    assert!(!has(&drawn(&state), Role::Button, "Accept all 2"), "a warning");
    let _effects = accept_same(&mut state, "a.json");
    assert!(
        card(&state, "b.json", 0).proposal.is_none(),
        "asked all the same, nothing is given"
    );

    let repository = merged(&[file("a.txt", NEXT_TO_EACH_OTHER), file("b.txt", NEXT_TO_EACH_OTHER)]);
    let mut state = reviewed(&repository);
    assert!(has(&drawn(&state), Role::Button, "Accept all 2"));
    let _effects = accept_same(&mut state, "a.txt");
    unfolded(&mut state);
    let tree = drawn(&state);
    assert!(has(&tree, Role::Button, "Accepted"));
    assert!(!has(&tree, Role::Button, "Accept all 2"), "all accepted");
}

#[test]
fn ai_resolve_conflicts__the_conflicts_of_a_file_that_are_the_same_are_one_question_whose_answer_serves_each() {
    let repository = merged(&[file("one.txt", TWICE_UNPROPOSED), file("two.txt", SAME_LINE)]);
    let mut state = with_ai(&repository);
    let resolve = Message::Intent(Intent::Review(ReviewIntent::ResolveWithAi(None)));
    let asked = questions(&run(&mut state, resolve));
    assert_eq!(cards(&state).len(), 3);
    assert_eq!(asked.len(), 2, "one for the two of one.txt, one for two.txt");
    for question in &asked {
        let _effects = run(&mut state, answer(question.id, "both();"));
    }
    assert!(cards(&state).iter().all(|card| card.proposal.is_some()));
    assert_eq!(accepted(&state), [false, false, false], "an answer accepts nothing");
}
