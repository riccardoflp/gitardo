//! What the AI is told of the commits of the lines of a conflict (`ai.history-notice`, `ai.ask-conflict` with
//! `conflicts.aiHistory`): what is said before the first question that carries them, **Send** and **Cancel**, and the
//! question as it is sent, on repositories made for each test. No provider is reached: the questions are read as the
//! thread that sends them writes them.

use app::store::{Effect, Message, State};
use app::work::ai::{AiQuestion, AiWork, HistoryJob, conflict_request};
use model::review::BlamePlaces;
use platform::accesskit::Role;
use render::ThemeName;
use testkit::Repository;
use views::Intent;
use views::review::ReviewIntent;

use super::ai::{answer, questions, with_ai};
use super::review::{key, open};
use super::review_line_blame::{changed_by_two, merging};
use super::support::{Window, has, run, says};

/// The title of what is said before the first time.
const NOTICE: &str = "Send the AI the commits of these lines?";

/// The review of a repository stopped on the conflict of `one.txt`, with the AI switched on and
/// `conflicts.aiHistory` as given.
fn reviewed(repository: &Repository, tells_history: bool) -> State {
    let mut state = with_ai(repository);
    state.settings.features.conflicts_ai_history = tells_history;
    open(&mut state);
    state
}

/// **Ask the AI** on the card of the conflict of `one.txt`, and what it starts.
fn ask(state: &mut State) -> Vec<Effect> {
    let asked = ReviewIntent::AskAi(Some(key(state, "one.txt", 0)));
    run(state, Message::Intent(Intent::Review(asked)))
}

/// The window drawn.
fn drawn(state: &State) -> platform::accesskit::TreeUpdate {
    Window::new(ThemeName::Dark, (1400, 1000)).draw(state, &[]).1
}

/// Clicks a button of the question, and gives what the store starts.
fn click(state: &mut State, button: &str) -> Vec<Effect> {
    let intents = Window::new(ThemeName::Dark, (1400, 1000)).click(state, Role::Button, button);
    intents
        .into_iter()
        .flat_map(|intent| run(state, Message::Intent(intent)))
        .collect()
}

/// The question about the conflict as it is sent.
fn sent(question: &AiQuestion) -> String {
    conflict_request(&question.work).unwrap().question
}

#[test]
fn ai_history_notice__with_the_setting_on_and_never_agreed_to_asking_shows_the_question_and_sends_nothing() {
    let (repository, _) = merging(0);
    let mut state = reviewed(&repository, true);
    let effects = ask(&mut state);
    assert!(questions(&effects).is_empty(), "nothing is sent while it waits");
    let mut window = Window::new(ThemeName::Dark, (1400, 1000));
    let (_, tree) = window.draw(&state, &[]);
    assert!(says(&tree, NOTICE));
    assert!(has(&tree, Role::Button, "Send") && has(&tree, Role::Button, "Cancel"));
    assert!(state.reviews.questions.asked.is_empty(), "nothing is asked");
    window.assert_snapshot("ai-history-notice-dark");
}

#[test]
fn ai_history_notice__send_sends_the_question_and_asking_again_shows_no_question() {
    let (repository, _) = merging(0);
    let mut state = reviewed(&repository, true);
    let _waiting = ask(&mut state);
    let effects = click(&mut state, "Send");
    let asked = questions(&effects);
    assert_eq!(asked.len(), 1, "the question that waited is sent");
    assert!(matches!(asked[0].work, AiWork::ConflictWithHistory(..)));
    assert!(
        effects
            .iter()
            .any(|effect| matches!(effect, Effect::WritePersisted(persisted) if persisted.ai_history.is_agreed())),
        "agreed to, for the user"
    );
    assert!(!says(&drawn(&state), NOTICE));
    let _effects = run(&mut state, answer(asked[0].id, "B"));
    let again = ask(&mut state);
    assert_eq!(questions(&again).len(), 1, "asked at once");
    assert!(!says(&drawn(&state), NOTICE));
}

#[test]
fn ai_history_notice__cancel_sends_nothing_and_asking_again_shows_the_question_again() {
    let (repository, _) = merging(0);
    let mut state = reviewed(&repository, true);
    let _waiting = ask(&mut state);
    let effects = click(&mut state, "Cancel");
    assert!(effects.is_empty(), "{effects:?}");
    assert!(!state.persisted.ai_history.is_agreed());
    assert!(!says(&drawn(&state), NOTICE));
    assert!(state.reviews.questions.asked.is_empty(), "nothing was asked");
    let again = ask(&mut state);
    assert!(questions(&again).is_empty(), "nothing is sent");
    assert!(says(&drawn(&state), NOTICE));
}

#[test]
fn ai_history_notice__with_the_setting_off_asking_shows_no_question() {
    let (repository, _) = merging(0);
    let mut state = reviewed(&repository, false);
    let effects = ask(&mut state);
    let asked = questions(&effects);
    assert_eq!(asked.len(), 1);
    assert!(matches!(asked[0].work, AiWork::Conflict(_)));
    assert!(!says(&drawn(&state), NOTICE));
}

#[test]
fn ai_ask_conflict__with_the_history_on_the_question_of_a_merge_says_the_commit_of_each_side_and_with_it_off_none() {
    let (repository, _) = merging(0);
    let mut state = reviewed(&repository, true);
    state.persisted.ai_history = app::persisted::agreed::Agreement::Agreed;
    let asked = questions(&ask(&mut state));
    let question = sent(&asked[0]);
    let history = question.split("</after>\n").nth(1).unwrap_or_default();
    assert!(
        history.ends_with(
            "<history>\ncurrent, line 1: 2025-01-01, Fix the parser\ncurrent, line 2: 2025-01-01, Add the \
             files\nincoming, line 1: 2025-01-01, Add the files\nincoming, line 2: 2025-01-01, Draw the \
             map\n</history>\n"
        ),
        "{question}"
    );
    assert!(
        !question.contains("Ann Lee") && !question.contains("Bo Chen") && !question.contains("@example.com"),
        "no author is named: {question}"
    );
    let mut state = reviewed(&repository, false);
    let question = sent(&questions(&ask(&mut state))[0]);
    assert!(
        question.ends_with("</after>\n") && !question.contains("<history>"),
        "{question}"
    );
}

#[test]
fn ai_ask_conflict__with_the_history_on_a_side_in_no_commit_is_said_nothing_of_and_no_place_is_no_part() {
    let (mut repository, _) = changed_by_two(0);
    std::fs::write(repository.path().join("one.txt"), "a\nb\nC2\nd\n").unwrap();
    let _ = repository.git(&["stash", "push", "--quiet"]);
    let _ = repository.commit("Change the second line again", &[("one.txt", "a\nB\nc2\nd\n")]);
    let _status = repository.command("git").args(["stash", "pop"]).output().unwrap();
    let mut state = reviewed(&repository, true);
    state.persisted.ai_history = app::persisted::agreed::Agreement::Agreed;
    let asked = questions(&ask(&mut state));
    let question = sent(&asked[0]);
    assert!(question.contains("<history>\ncurrent, line"), "{question}");
    assert!(
        !question.contains("incoming, line"),
        "the stash is in no commit: {question}"
    );
    // The same conflict with no place in a commit on either side.
    let AiWork::ConflictWithHistory(request, job) = &asked[0].work else {
        panic!("the question reads its commits");
    };
    let nowhere = AiWork::ConflictWithHistory(
        request.clone(),
        Box::new(HistoryJob {
            places: BlamePlaces::default(),
            ..(**job).clone()
        }),
    );
    assert_eq!(conflict_request(&nowhere).as_ref(), Some(request));
    assert!(!request.question.contains("<history>"));
}
