//! `feature/run` of `fixup.absorb` and `fixup.autosquash` as the extension runs them (milestone M59): the question of
//! the absorb asked of the host, its plan run without a second confirmation, what it offers next, Undo, and the squash
//! of the fixups.

#![allow(non_snake_case, reason = "tests are named <feature>__<what they check>")]

use std::time::Duration;

use serde_json::{Value, json};
use testkit::{Remote, Repository};

use crate::harness::{Engine, folder};

/// *Add the readme*, pushed, then *Add a* and *Add b*, not pushed, with a line of each changed and staged.
fn two_staged() -> Repository {
    let mut repository = Repository::new();
    let _ = repository.commit("Add the readme", &[("README.md", "Gitardo\n")]);
    let _remote = Remote::new(&repository);
    let _ = repository.commit("Add a", &[("a.txt", "one\ntwo\n")]);
    let _ = repository.commit("Add b", &[("b.txt", "one\ntwo\n")]);
    for (name, content) in [("a.txt", "1\ntwo\n"), ("b.txt", "one\n2\n")] {
        std::fs::write(repository.path().join(name), content).unwrap();
        let _ = repository.git(&["add", name]);
    }
    repository
}

/// The engine started, initialized and the repository opened.
fn opened(repository: &Repository) -> Engine {
    let mut engine = Engine::start();
    let _ = engine.initialize();
    let _state = engine.ask("repository/open", &json!({ "repository": folder(repository) }));
    engine
}

/// Runs a feature at `HEAD`, accepting its question and its plan, and gives how it ended with what it asked, the
/// questions and the plans, in order.
fn run(engine: &mut Engine, repository: &Repository, feature: &str) -> (Value, Vec<Value>) {
    // The engine reads the repository again before each operation, as the extension's watchers have it do.
    let _read = engine.ask("read/repo.read-state", &json!({ "repository": folder(repository) }));
    let id = engine.send(
        "feature/run",
        &json!({ "repository": folder(repository), "feature": feature, "target": { "kind": "head" } }),
    );
    let mut asked = Vec::new();
    let answer = engine.answer_asked(id, |request| {
        asked.push(request.clone());
        match request["method"].as_str() {
            Some("feature/ask") => json!({ "answer": { "kind": "confirmed" } }),
            Some("feature/confirm") => json!({ "run": true }),
            _ => panic!("{feature} asks only its question and its plan: {request}"),
        }
    });
    (answer, asked)
}

/// The subjects of the commits, newest first.
fn subjects(repository: &Repository) -> Vec<String> {
    repository
        .git(&["log", "--format=%s"])
        .lines()
        .map(str::to_owned)
        .collect()
}

#[test]
fn fixup_absorb__under_the_extension_asks_its_question_of_the_host_runs_and_offers_the_squash() {
    let repository = two_staged();
    let mut engine = opened(&repository);
    let (answer, asked) = run(&mut engine, &repository, "fixup.absorb");
    assert_eq!(answer["result"]["kind"], json!("ran"), "{answer}");
    assert_eq!(asked.len(), 1, "the question is the confirmation: {asked:?}");
    let question = &asked[0]["params"]["question"];
    assert_eq!(question["key"], json!("absorb"));
    assert_eq!(question["kind"]["kind"], json!("confirm"), "{question}");
    assert_eq!(question["kind"]["accept"], json!("Absorb"));
    assert_eq!(question["title"], json!("Absorb 2 of 2 staged changes into 2 commits?"));
    let detail = question["detail"].as_str().unwrap();
    assert!(detail.contains("Add a: a.txt line 1\n"), "{detail}");
    assert!(
        detail.contains("Runs:\ngit reset --quiet\ngit apply --cached"),
        "{detail}"
    );
    assert_eq!(subjects(&repository)[..2], ["fixup! Add b", "fixup! Add a"]);
    assert_eq!(repository.git(&["status", "--porcelain"]), "");
    let follow_ups = engine.notifications("feature/followUps", Duration::from_millis(300));
    let sent = &follow_ups[0]["params"]["followUps"];
    assert_eq!(
        sent[0],
        json!({ "kind": "say", "text": "Absorbed 2 changes into 2 fixup commits." })
    );
    assert_eq!(
        sent[1],
        json!({ "kind": "offer", "feature": "fixup.autosquash", "label": "Squash the fixups in" })
    );
}

#[test]
fn fixup_absorb__under_the_extension_undo_stages_everything_again() {
    let repository = two_staged();
    let before = repository.git(&["rev-parse", "HEAD"]);
    let staged = repository.git(&["diff", "--cached"]);
    let mut engine = opened(&repository);
    let _absorbed = run(&mut engine, &repository, "fixup.absorb");
    let (answer, asked) = run(&mut engine, &repository, "undo.last");
    assert_eq!(answer["result"]["kind"], json!("ran"), "{answer}");
    let plan = &asked[0]["params"]["plan"];
    assert_eq!(
        plan["steps"][0]["line"],
        json!(format!("git reset --soft {}", before.trim())),
        "{plan}"
    );
    assert_eq!(repository.git(&["rev-parse", "HEAD"]), before);
    assert_eq!(repository.git(&["diff", "--cached"]), staged);
}

#[test]
fn fixup_autosquash__under_the_extension_asks_first_and_leaves_no_fixup_commit() {
    let repository = two_staged();
    let mut engine = opened(&repository);
    let _absorbed = run(&mut engine, &repository, "fixup.absorb");
    let (answer, asked) = run(&mut engine, &repository, "fixup.autosquash");
    assert_eq!(answer["result"]["kind"], json!("ran"), "{answer}");
    assert_eq!(asked[0]["method"], json!("feature/confirm"), "{asked:?}");
    assert_eq!(
        asked[0]["params"]["plan"]["title"],
        json!("Squash 2 fixups into their commits")
    );
    assert_eq!(subjects(&repository), ["Add b", "Add a", "Add the readme"]);
    assert_eq!(repository.git(&["show", "HEAD~1:a.txt"]), "1\ntwo\n");
    assert_eq!(repository.git(&["show", "HEAD:b.txt"]), "one\n2\n");
}
