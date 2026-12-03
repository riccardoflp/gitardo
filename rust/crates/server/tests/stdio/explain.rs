//! Explain with AI, as the extension asks it (1.20, M57): `explain.changes` run on a commit and on a branch, whose
//! follow-up opens the tab with what is explained, and `read/explain.ask` given it, which reads the commits, asks the
//! language model of the extension with `host/languageModel` and answers its Markdown with what was sent.

use std::time::Duration;

use protocol::messages::VERSION;
use serde_json::{Value, json};
use testkit::Repository;

use crate::harness::{Engine, folder};

/// An engine whose extension answers the questions to its language models, and the repository opened.
fn opened(repository: &Repository) -> Engine {
    let mut engine = Engine::start();
    let initialized = engine.ask(
        "initialize",
        &json!({
            "protocol": VERSION,
            "client": { "name": "gitardo-vscode", "version": "0.0.0" },
            "settings": {},
            "host": { "languageModel": true, "githubToken": true },
            "logLevel": "info"
        }),
    );
    assert!(initialized.get("result").is_some(), "{initialized}");
    let _ = engine.ask("repository/open", &json!({ "repository": folder(repository) }));
    engine
}

/// `main` with one commit and `feature` two commits above it, `feature` checked out.
fn branched() -> Repository {
    let mut repository = Repository::new();
    let _a = repository.commit("Add a", &[("a.txt", "a\n")]);
    repository.branch("feature");
    repository.checkout("feature");
    let _b = repository.commit("Add the parser\n\nIt reads JSON.", &[("parser.rs", "fn parse() {}\n")]);
    let _c = repository.commit("Say so", &[("notes.md", "JSON\n")]);
    repository
}

/// The full id of a revision.
fn id(repository: &Repository, revision: &str) -> String {
    repository.git(&["rev-parse", revision]).trim().to_owned()
}

/// Runs a feature on a target with some answers, and gives the follow-up `explain` it left.
fn explain_follow_up(engine: &mut Engine, repository: &Repository, feature: &str, target: &Value) -> Value {
    let run = json!({
        "repository": folder(repository),
        "feature": feature,
        "target": target,
        "answers": { "explain.since": { "kind": "choice", "identifier": "refs/heads/main" } }
    });
    let id = engine.send("feature/run", &run);
    let finished = engine.answer_asked(id, |request| panic!("asked {request}"));
    assert_eq!(finished["result"]["kind"], json!("ran"), "{finished}");
    let sent = engine.notifications("feature/followUps", Duration::from_millis(300));
    assert_eq!(sent.len(), 1, "{sent:?}");
    let follow_up = sent[0]["params"]["followUps"][0].clone();
    assert_eq!(follow_up["kind"], json!("explain"), "{sent:?}");
    follow_up
}

#[test]
fn explain_changes_on_a_commit_its_follow_up_names_it_and_the_read_asks_the_hosts_first_model_once() {
    let repository = branched();
    let head = id(&repository, "HEAD~1");
    let before = repository.git(&["reflog", "--all"]);
    let mut engine = opened(&repository);
    let target = json!({ "kind": "commit", "commit": head });
    let follow_up = explain_follow_up(&mut engine, &repository, "explain.changes", &target);
    assert_eq!(
        follow_up["target"],
        json!({
            "title": format!("Commit {}", &head[..7]),
            "asks": "changes",
            "subject": { "kind": "commits", "commits": [head] }
        })
    );
    let read = engine.send(
        "read/explain.ask",
        &json!({ "repository": folder(&repository), "target": follow_up["target"].clone() }),
    );
    let mut asked = Vec::new();
    let answer = engine.answer_asked(read, |request| {
        asked.push(request.clone());
        json!({ "text": "```markdown\nAdds a parser of JSON.\n```", "model": "Fake model" })
    });
    assert_eq!(asked.len(), 1, "{asked:?}");
    let params = &asked[0]["params"];
    assert_eq!(asked[0]["method"], json!("host/languageModel"));
    assert_eq!(params["purpose"], json!("explain"));
    assert_eq!((&params["model"], &params["effort"]), (&Value::Null, &Value::Null));
    assert_eq!(params["read"], json!(read));
    let prompt = params["messages"][0]["text"].as_str().unwrap();
    assert!(
        prompt.starts_with("You explain changes of a Git repository"),
        "{prompt}"
    );
    assert!(prompt.contains("Add the parser\n\nIt reads JSON."), "{prompt}");
    assert!(prompt.contains("+fn parse() {}"), "{prompt}");
    assert!(
        !prompt.contains("Test Author") && !prompt.contains("author@"),
        "{prompt}"
    );
    let sent = &answer["result"]["sent"];
    assert_eq!(
        answer["result"],
        json!({ "kind": "answered", "markdown": "Adds a parser of JSON.", "model": "Fake model", "sent": sent }),
        "{answer}"
    );
    assert_eq!((&sent["commits"], &sent["hasMoreCommits"]), (&json!(1), &json!(false)));
    assert_eq!(sent["diffSent"], sent["diffCharacters"]);
    assert!(sent["diffSent"].as_u64().unwrap() > 0, "{sent}");
    assert_eq!(repository.git(&["reflog", "--all"]), before);
    assert_eq!(repository.git(&["status", "--porcelain"]), "");
}

#[test]
fn explain_release_notes_on_a_branch_since_main_asks_the_notes_of_its_two_commits() {
    let repository = branched();
    let mut engine = opened(&repository);
    let target = json!({ "kind": "branch", "name": "feature" });
    let follow_up = explain_follow_up(&mut engine, &repository, "explain.release-notes", &target);
    let explained = &follow_up["target"];
    assert_eq!(
        (&explained["title"], &explained["asks"]),
        (&json!("feature since main"), &json!("releaseNotes"))
    );
    assert_eq!(
        explained["subject"],
        json!({
            "kind": "range",
            "from": id(&repository, "main"),
            "to": id(&repository, "feature"),
            "mode": "sinceDiverged"
        })
    );
    let read = engine.send(
        "read/explain.ask",
        &json!({ "repository": folder(&repository), "target": explained.clone() }),
    );
    let mut prompts = Vec::new();
    let answer = engine.answer_asked(read, |request| {
        prompts.push(request["params"]["messages"][0]["text"].as_str().unwrap().to_owned());
        json!({ "text": "### Added\n\n- A parser of JSON.", "model": "Fake model" })
    });
    assert!(
        prompts[0].starts_with("You draft the release notes of a project"),
        "{}",
        prompts[0]
    );
    assert!(
        prompts[0].contains("<subject>\nfeature since main\n</subject>"),
        "{}",
        prompts[0]
    );
    assert_eq!(answer["result"]["sent"]["commits"], json!(2), "{answer}");
    assert_eq!(answer["result"]["markdown"], json!("### Added\n\n- A parser of JSON."));
}

#[test]
fn explain_ask_on_a_range_with_no_commit_and_no_change_no_model_is_asked() {
    let repository = branched();
    let mut engine = opened(&repository);
    let (main, feature) = (id(&repository, "main"), id(&repository, "feature"));
    let read = engine.send(
        "read/explain.ask",
        &json!({
            "repository": folder(&repository),
            "target": {
                "title": "main since feature",
                "asks": "changes",
                "subject": { "kind": "range", "from": feature, "to": main, "mode": "sinceDiverged" }
            }
        }),
    );
    let answer = engine.answer_asked(read, |request| panic!("asked {request}"));
    assert_eq!(
        answer["result"],
        json!({ "kind": "failed", "message": "There is nothing to explain: no commit and no change." }),
        "{answer}"
    );
}

#[test]
fn explain_ask_what_the_host_refuses_is_said_in_its_words_and_a_hash_that_is_none_is_refused() {
    let repository = branched();
    let mut engine = opened(&repository);
    let target = |commit: &str| json!({ "title": "Commit", "asks": "changes", "subject": { "kind": "commits", "commits": [commit] } });
    let read = engine.send(
        "read/explain.ask",
        &json!({ "repository": folder(&repository), "target": target(&id(&repository, "HEAD")) }),
    );
    let answer = engine.answer_asked(
        read,
        |_| json!({ "refused": "No language model is available in VS Code." }),
    );
    assert_eq!(
        answer["result"],
        json!({ "kind": "failed", "message": "No language model is available in VS Code." }),
        "{answer}"
    );
    let bad = engine.ask(
        "read/explain.ask",
        &json!({ "repository": folder(&repository), "target": target("HEAD") }),
    );
    assert_eq!(bad["error"]["code"], json!(-32602), "{bad}");
}
