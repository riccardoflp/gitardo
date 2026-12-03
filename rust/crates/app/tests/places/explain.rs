//! The page of an explanation (`explain.page`): opened by **Explain with AI** on a commit, on commits selected and on
//! a branch, what was sent, the answer as it comes with **Stop**, **Copy**, the other question, a failure tried again,
//! and its snapshots; against a test server on 127.0.0.1 that answers as an OpenAI-compatible provider would, or with
//! the answers given to the store.

use std::fmt::Write as _;

use app::store::{Effect, Message, State};
use app::work::ai::{AiFailed, AiReply, AiWork, AskId};
use http::test_server::{Answer, TestServer, answer};
use model::CommitId;
use model::ai::AiProvider;
use model::contract::{Answer as Answered, AnswerKey, Answers, FeatureId, Target};
use model::explain::{ExplainKind, Explanation, Sent, Subject};
use platform::accesskit::Role;
use render::ThemeName;
use testkit::Repository;
use views::Intent;
use views::feature::FeatureIntent;
use views::page::Page;
use views::text::explain as words;

use super::support::{AiDriver, OperationsDriver, Window, has, run, says, says_in};

/// The size of the window.
const SIZE: (u32, u32) = (1100, 720);

/// `main` with three commits, and `feature` two commits above its first, `feature` checked out.
fn repository() -> Repository {
    let mut repository = Repository::new();
    let _a = repository.commit("Add a", &[("a.txt", "a\n")]);
    repository.branch("feature");
    let _b = repository.commit("Add b", &[("b.txt", "b\n")]);
    let _c = repository.commit("Add c", &[("c.txt", "c\n")]);
    repository.checkout("feature");
    let _d = repository.commit("Add the parser", &[("parser.rs", "fn parse() {}\n")]);
    let _e = repository.commit("Say what it reads\n\nIt reads JSON.", &[("notes.md", "JSON\n")]);
    repository
}

/// The commit a revision stands for.
fn id(repository: &Repository, revision: &str) -> CommitId {
    CommitId::parse(repository.git(&["rev-parse", revision]).trim()).unwrap()
}

/// A window showing a repository, with an AI provider set up at a port.
fn window_with(repository: &Repository, port: u16) -> State {
    let mut state = super::showing(repository.path().to_path_buf());
    let ai = &mut state.settings.features.ai;
    ai.provider = Some(AiProvider::OpenAiCompatible);
    ai.endpoint = format!("http://127.0.0.1:{port}");
    ai.model = String::from("test-model");
    state
}

/// A provider that streams its answer in pieces.
fn streamed(pieces: &[&str]) -> Answer {
    let mut stream = String::new();
    for piece in pieces {
        let text = json::to_compact_text(&json::Value::String((*piece).to_owned()));
        let _ = write!(
            stream,
            "data: {{\"choices\":[{{\"delta\":{{\"content\":{text}}}}}]}}\n\n"
        );
    }
    stream.push_str("data: [DONE]\n\n");
    Answer::Bytes(answer(
        "200 OK",
        &[("Content-Type", "text/event-stream")],
        stream.as_bytes(),
    ))
}

/// Runs an operation as an entry of a menu does, with some of its questions answered, until it ended, and gives the
/// effects of its end: the question the page asks of the AI provider is among them.
fn asked(state: &mut State, feature: &'static str, target: Target, answers: Answers) -> Vec<Effect> {
    let operations = OperationsDriver::new();
    operations.intent(
        state,
        Intent::Feature(FeatureIntent::RunWith(FeatureId(feature), target, answers)),
    );
    loop {
        let message = operations.raw_next();
        let has_ended = matches!(message, Message::FeatureEnded { .. });
        let effects = run(state, message);
        operations.take(state, &effects);
        if has_ended {
            return effects;
        }
    }
}

/// **Explain with AI** on a commit, and the question the page asks.
fn explain_commit(state: &mut State, commit: CommitId) -> (Vec<Effect>, AskId) {
    let effects = asked(state, "explain.changes", Target::Commit(commit), Answers::new());
    let Some(ask) = ask_of(&effects) else {
        panic!("the page asks the AI provider")
    };
    (effects, ask)
}

/// The question some effects ask of the AI provider.
fn ask_of(effects: &[Effect]) -> Option<AskId> {
    effects.iter().find_map(|effect| match effect {
        Effect::Ask(question) => Some(question.id),
        _ => None,
    })
}

/// The whole answer of a question, as the engine gives it.
fn answered(state: &mut State, ask: AskId, markdown: &str) {
    let result = Ok(AiReply::Explain(Explanation {
        model: String::from("test-model"),
        markdown: markdown.to_owned(),
    }));
    let _ = run(state, Message::AiAnswered { ask, result });
}

/// What was sent with the question of one small commit.
fn small() -> Sent {
    Sent {
        commits: 1,
        has_more_commits: false,
        diff_characters: 2_310,
        diff_sent: 2_310,
    }
}

/// Draws the window twice, so that what it shows is laid out, and gives its tree.
fn settled(window: &mut Window, state: &State) -> platform::accesskit::TreeUpdate {
    let _ = window.draw(state, &[]);
    window.draw(state, &[]).1
}

/// The text of the one message a server was sent.
fn sent_to(server: &TestServer) -> String {
    let received = server.received();
    let body = json::parse(std::str::from_utf8(&received.first().unwrap().body).unwrap()).unwrap();
    let messages = body.get("messages").and_then(json::Value::as_array).unwrap();
    let content = messages.first().unwrap().get("content");
    content.and_then(json::Value::as_str).unwrap().to_owned()
}

#[test]
fn explain_page__opened_on_a_commit_it_shows_its_title_reading_what_was_sent_then_the_answer_with_stop_then_copy() {
    let repository = repository();
    let mut state = window_with(&repository, 1);
    let mut window = Window::new(ThemeName::Dark, SIZE);
    let commit = id(&repository, "HEAD");
    let (_, ask) = explain_commit(&mut state, commit.clone());
    assert_eq!(state.page_shown(), Some(Page::Explain));
    assert_eq!(state.operations.said, None, "the status bar does not say it is done");
    let tree = settled(&mut window, &state);
    assert!(has(&tree, Role::Heading, &format!("Commit {}", commit.short())));
    assert!(says(&tree, words::WHAT_IT_DOES));
    assert!(says(&tree, words::READING));
    assert!(has(&tree, Role::Button, words::STOP));
    let _ = run(&mut state, Message::AiSent { ask, sent: small() });
    let tree = settled(&mut window, &state);
    assert!(says(
        &tree,
        "Sent to the AI provider: the message of 1 commit and its diff, 2,310 characters."
    ));
    assert!(says(&tree, words::WAITING));
    let text = String::from("Adds a note on what the parser reads.");
    let _ = run(&mut state, Message::AiPiece { ask, text });
    let tree = settled(&mut window, &state);
    assert!(says_in(&tree, "Adds a note on what the parser reads."));
    assert!(!says(&tree, words::WAITING));
    assert!(has(&tree, Role::Button, words::STOP));
    assert!(!has(&tree, Role::Button, words::COPY));
    answered(
        &mut state,
        ask,
        "Adds a note on what the parser reads.\n\n- It reads JSON.",
    );
    let tree = settled(&mut window, &state);
    assert!(says_in(&tree, "It reads JSON."));
    assert!(has(&tree, Role::Button, words::COPY));
    assert!(has(&tree, Role::Button, words::ASK_AGAIN));
    assert!(!has(&tree, Role::Button, words::STOP));
    assert!(says(&tree, &words::written_by("test-model")));
    assert!(
        !has(&tree, Role::Button, words::DRAFT_RELEASE_NOTES),
        "one commit has no release notes"
    );
}

#[test]
fn explain_page__no_request_is_sent_before_explain_with_ai_is_asked() {
    let repository = repository();
    let server = TestServer::plain(vec![streamed(&["Adds a note."])]);
    let mut state = window_with(&repository, server.port());
    let mut window = Window::new(ThemeName::Dark, SIZE);
    let _ = settled(&mut window, &state);
    assert_eq!(server.received().len(), 0);
    let (effects, _) = explain_commit(&mut state, id(&repository, "HEAD"));
    let driver = AiDriver::new(engine::MemorySecrets::default());
    driver.take(&effects);
    let _answered = driver.until_answered(&mut state);
    assert_eq!(server.received().len(), 1);
    let request = sent_to(&server);
    assert!(request.contains("Say what it reads\n\nIt reads JSON."), "{request}");
    assert!(request.contains("+JSON"), "{request}");
    let page = state.explain.as_ref().expect("the page is open");
    assert_eq!(page.text, "Adds a note.");
    assert_eq!(page.model.as_deref(), Some("test-model"));
}

#[test]
fn explain_page__what_was_sent_says_the_commits_and_the_characters_and_that_a_diff_was_cut() {
    let mut repository = repository();
    let long: String = (0..6_000).fold(String::new(), |mut lines, index| {
        let _ = writeln!(lines, "line {index:05}");
        lines
    });
    let _big = repository.commit("Add a long file", &[("long.txt", &long)]);
    let server = TestServer::plain(vec![streamed(&["Adds a long file."])]);
    let mut state = window_with(&repository, server.port());
    let (effects, _) = explain_commit(&mut state, id(&repository, "HEAD"));
    let driver = AiDriver::new(engine::MemorySecrets::default());
    driver.take(&effects);
    let _answered = driver.until_answered(&mut state);
    let sent = state.explain.as_ref().and_then(|page| page.sent).expect("it is said");
    assert_eq!((sent.commits, sent.diff_sent), (1, 40_000));
    assert!(sent.diff_characters > 60_000, "{sent:?}");
    assert!(sent_to(&server).contains("\n[cut: "));
    let mut window = Window::new(ThemeName::Dark, SIZE);
    let tree = settled(&mut window, &state);
    assert!(says(&tree, &words::sent(&sent)));
    assert!(says_in(&tree, "the message of 1 commit and the first 40,000 of the "));
}

#[test]
fn explain_page__stop_keeps_what_came_of_the_answer_and_sends_nothing_more() {
    let repository = repository();
    let mut state = window_with(&repository, 1);
    let mut window = Window::new(ThemeName::Dark, SIZE);
    let (_, ask) = explain_commit(&mut state, id(&repository, "HEAD"));
    let _ = run(&mut state, Message::AiSent { ask, sent: small() });
    let text = String::from("Adds a note on what");
    let _ = run(&mut state, Message::AiPiece { ask, text });
    let _ = settled(&mut window, &state);
    let stopped = window.click(&state, Role::Button, words::STOP);
    let effects: Vec<Effect> = stopped
        .into_iter()
        .flat_map(|intent| run(&mut state, Message::Intent(intent)))
        .collect();
    assert_eq!(effects, [Effect::StopAsking(vec![ask])]);
    answered(&mut state, ask, "An answer that comes after the stop is not shown.");
    let tree = settled(&mut window, &state);
    assert!(says_in(&tree, "Adds a note on what"));
    assert!(!says_in(&tree, "after the stop"));
    assert!(!has(&tree, Role::Button, words::STOP));
    assert!(has(&tree, Role::Button, words::COPY));
}

#[test]
fn explain_page__copy_puts_the_markdown_of_the_answer_on_the_clipboard() {
    let repository = repository();
    let mut state = window_with(&repository, 1);
    let mut window = Window::new(ThemeName::Dark, SIZE);
    let (_, ask) = explain_commit(&mut state, id(&repository, "HEAD"));
    let markdown = "Adds a **note**.\n\n- It reads `JSON`.";
    answered(&mut state, ask, markdown);
    let _ = settled(&mut window, &state);
    let copied = window.click(&state, Role::Button, words::COPY);
    let effects: Vec<Effect> = copied
        .into_iter()
        .flat_map(|intent| run(&mut state, Message::Intent(intent)))
        .collect();
    assert_eq!(effects, [Effect::CopyText(markdown.to_owned())]);
}

#[test]
fn explain_page__draft_release_notes_asks_the_notes_of_the_same_commits() {
    let repository = repository();
    let mut state = window_with(&repository, 1);
    let mut window = Window::new(ThemeName::Dark, SIZE);
    let selected = vec![
        id(&repository, "HEAD"),
        id(&repository, "HEAD~1"),
        id(&repository, "main"),
    ];
    let effects = asked(
        &mut state,
        "explain.changes",
        Target::Commits(selected.clone()),
        Answers::new(),
    );
    let ask = ask_of(&effects).expect("asked");
    answered(&mut state, ask, "They add a parser.");
    let tree = settled(&mut window, &state);
    assert!(has(&tree, Role::Heading, "3 commits"));
    let clicked = window.click(&state, Role::Button, words::DRAFT_RELEASE_NOTES);
    let effects: Vec<Effect> = clicked
        .into_iter()
        .flat_map(|intent| run(&mut state, Message::Intent(intent)))
        .collect();
    let job = effects
        .iter()
        .find_map(|effect| match effect {
            Effect::Ask(question) => match &question.work {
                AiWork::Explain(job) => Some(job.clone()),
                _ => None,
            },
            _ => None,
        })
        .expect("the notes are asked");
    assert_eq!(job.target.kind, ExplainKind::ReleaseNotes);
    assert_eq!(job.target.subject, Subject::Commits(selected));
    let tree = settled(&mut window, &state);
    assert!(says(&tree, words::NOTES_DRAFT));
    let again = ask_of(&effects).expect("asked");
    answered(&mut state, again, "### Added\n\n- A parser.");
    let tree = settled(&mut window, &state);
    assert!(has(&tree, Role::Button, words::EXPLAIN_THEM));
}

#[test]
fn explain_page__a_failure_of_the_provider_shows_with_try_again_which_asks_again() {
    let repository = repository();
    let mut state = window_with(&repository, 1);
    let mut window = Window::new(ThemeName::Dark, SIZE);
    let (_, ask) = explain_commit(&mut state, id(&repository, "HEAD"));
    let result = Err(AiFailed::saying(String::from(
        "The AI provider answered 401 Unauthorized.",
    )));
    let _ = run(&mut state, Message::AiAnswered { ask, result });
    let tree = settled(&mut window, &state);
    assert!(says_in(&tree, "401 Unauthorized"));
    assert!(!has(&tree, Role::Button, words::COPY));
    let clicked = window.click(&state, Role::Button, words::TRY_AGAIN);
    let effects: Vec<Effect> = clicked
        .into_iter()
        .flat_map(|intent| run(&mut state, Message::Intent(intent)))
        .collect();
    assert!(effects.iter().any(|effect| matches!(effect, Effect::Ask(_))));
    let tree = settled(&mut window, &state);
    assert!(!says_in(&tree, "401 Unauthorized"));
    assert!(has(&tree, Role::Button, words::STOP));
}

#[test]
fn explain_page__a_range_with_no_commit_and_no_change_says_so_and_sends_nothing() {
    let repository = repository();
    let _behind = repository.git(&["branch", "behind", "main~1"]);
    let server = TestServer::plain(vec![streamed(&["Never asked."])]);
    let mut state = window_with(&repository, server.port());
    let since = Answers::new().with(
        AnswerKey("explain.since"),
        Answered::Choice(String::from("refs/heads/main")),
    );
    let effects = asked(
        &mut state,
        "explain.changes",
        Target::Branch(String::from("behind")),
        since,
    );
    let driver = AiDriver::new(engine::MemorySecrets::default());
    driver.take(&effects);
    let _answered = driver.until_answered(&mut state);
    assert_eq!(server.received().len(), 0);
    let page = state.explain.as_ref().expect("the page is open");
    assert_eq!(page.target.title, "behind since main");
    assert_eq!(page.failed.as_deref(), Some(model::explain::NOTHING_TO_EXPLAIN));
    assert_eq!(page.sent, None);
    let mut window = Window::new(ThemeName::Dark, SIZE);
    let tree = settled(&mut window, &state);
    assert!(says_in(&tree, model::explain::NOTHING_TO_EXPLAIN));
}

#[test]
fn explain_page__asking_for_another_explanation_while_one_comes_closes_the_first_and_shows_the_second() {
    let repository = repository();
    let mut state = window_with(&repository, 1);
    let (first, second) = (id(&repository, "HEAD"), id(&repository, "HEAD~1"));
    let (_, ask) = explain_commit(&mut state, first);
    let (effects, again) = explain_commit(&mut state, second.clone());
    assert!(effects.contains(&Effect::StopAsking(vec![ask])), "{effects:?}");
    assert_ne!(ask, again);
    let text = String::from("An answer of the first.");
    let _ = run(&mut state, Message::AiPiece { ask, text });
    let page = state.explain.as_ref().expect("the page is open");
    assert_eq!(page.target.title, format!("Commit {}", second.short()));
    assert_eq!(page.text, "", "what the first says is not shown");
    assert_eq!(
        state.pages.open.iter().filter(|page| **page == Page::Explain).count(),
        1
    );
    let closed = run(&mut state, Message::Intent(Intent::ClosePage));
    assert!(closed.contains(&Effect::StopAsking(vec![again])));
    assert_eq!(state.explain, None);
}

#[test]
fn explain_page__nothing_in_the_repository_changes_and_nothing_is_written_to_the_log_of_operations() {
    let repository = repository();
    let what_git_has = |repository: &Repository| {
        [
            repository.git(&["for-each-ref"]),
            repository.git(&["reflog", "--all"]),
            repository.git(&["status", "--porcelain", "--ignored"]),
            repository.git(&["stash", "list"]),
        ]
    };
    let before = what_git_has(&repository);
    let server = TestServer::plain(vec![streamed(&["They add a parser."]), streamed(&["### Added"])]);
    let mut state = window_with(&repository, server.port());
    let logged = state.log.entries().count();
    let driver = AiDriver::new(engine::MemorySecrets::default());
    let since = || {
        Answers::new().with(
            AnswerKey("explain.since"),
            Answered::Choice(String::from("refs/heads/main")),
        )
    };
    for feature in ["explain.changes", "explain.release-notes"] {
        let effects = asked(&mut state, feature, Target::Branch(String::from("feature")), since());
        driver.take(&effects);
        let _answered = driver.until_answered(&mut state);
    }
    assert_eq!(server.received().len(), 2);
    assert_eq!(what_git_has(&repository), before);
    assert_eq!(state.log.entries().count(), logged, "no step ran, so no line is logged");
    let page = state.explain.as_ref().expect("the page is open");
    assert_eq!(page.target.title, "feature since main");
    assert_eq!(page.sent.map(|sent| sent.commits), Some(2));
}

#[test]
fn explain_page__is_drawn_reading_with_an_answer_and_with_a_failure_in_the_dark_and_the_light_theme() {
    let repository = repository();
    let commits = vec![
        id(&repository, "HEAD"),
        id(&repository, "HEAD~1"),
        id(&repository, "main"),
    ];
    let markdown = "They add a parser of JSON and say what it reads.\n\n- **The parser**: `parser.rs` parses the \
                    input, so that the notes can name what is read.\n- **The notes**: `notes.md` says it reads \
                    JSON.\n\nNothing says why `c.txt` was added.";
    for theme in [ThemeName::Dark, ThemeName::Light] {
        let suffix = if theme == ThemeName::Dark { "dark" } else { "light" };
        let mut state = window_with(&repository, 1);
        let effects = asked(
            &mut state,
            "explain.changes",
            Target::Commits(commits.clone()),
            Answers::new(),
        );
        let ask = ask_of(&effects).expect("asked");
        let mut window = Window::new(theme, SIZE);
        let _ = settled(&mut window, &state);
        window.assert_snapshot(&format!("explain-page-reading-{suffix}"));
        let sent = Sent {
            commits: 3,
            has_more_commits: false,
            diff_characters: 152_311,
            diff_sent: 40_000,
        };
        let _ = run(&mut state, Message::AiSent { ask, sent });
        answered(&mut state, ask, markdown);
        let mut window = Window::new(theme, SIZE);
        let _ = settled(&mut window, &state);
        window.assert_snapshot(&format!("explain-page-answer-{suffix}"));
        let mut state = window_with(&repository, 1);
        let (_, ask) = explain_commit(&mut state, id(&repository, "HEAD"));
        let result = Err(AiFailed::saying(String::from(
            "The AI provider refused the request: 401 Unauthorized.",
        )));
        let _ = run(&mut state, Message::AiAnswered { ask, result });
        let mut window = Window::new(theme, SIZE);
        let _ = settled(&mut window, &state);
        window.assert_snapshot(&format!("explain-page-error-{suffix}"));
    }
}
