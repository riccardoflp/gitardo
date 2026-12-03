//! `feature/run` of `bisect.run` (version 1.23): the lines git and the test write come in `log/line` as they are
//! written, before the answer of the request, and `$/cancel` of the request ends the test and leaves the bisect.

use std::time::{Duration, Instant};

use serde_json::{Value, json};
use testkit::Repository;

use crate::harness::{Engine, folder};

/// `main` with the commits `A` to `E`, each adding a file of its letter, and a bisect with `A` good and `E` bad.
fn bisecting() -> (Repository, Vec<String>) {
    let mut repository = Repository::new();
    let hashes: Vec<String> = ["a", "b", "c", "d", "e"]
        .iter()
        .map(|name| {
            repository
                .commit(&format!("Add {name}"), &[(&format!("{name}.txt"), "line\n")])
                .trim()
                .to_owned()
        })
        .collect();
    let _ = repository.git(&["bisect", "start", &hashes[4], &hashes[0]]);
    (repository, hashes)
}

/// The engine started and initialized, the repository opened, and a `bisect.run` with a command sent: its id.
fn running(repository: &Repository, command: &str) -> (Engine, i64) {
    let mut engine = Engine::start();
    let _ = engine.initialize();
    let _state = engine.ask("repository/open", &json!({ "repository": folder(repository) }));
    let id = engine.send(
        "feature/run",
        &json!({
            "repository": folder(repository),
            "feature": "bisect.run",
            "target": { "kind": "head" },
            "answers": { "command": { "kind": "text", "text": command } }
        }),
    );
    // The plan is shown first whatever the settings say, with the exact command.
    let confirm = engine.request_of("feature/confirm");
    let steps = confirm["params"]["plan"]["steps"].to_string();
    assert!(steps.contains("bisect") && steps.contains("run"), "{confirm}");
    engine.write(&json!({ "jsonrpc": "2.0", "id": confirm["id"], "result": { "run": true } }));
    (engine, id)
}

/// Waits for the line of the log that `wanted` takes, and gives the lines read up to it.
fn lines_until(engine: &mut Engine, wanted: impl Fn(&Value) -> bool) -> Vec<Value> {
    let mut lines = Vec::new();
    loop {
        let entry = engine.notification_of("log/line")["params"]["entry"].clone();
        let is_wanted = wanted(&entry);
        lines.push(entry);
        if is_wanted {
            return lines;
        }
    }
}

#[test]
#[allow(non_snake_case, reason = "tests are named <feature>__<what they check>")]
fn log_record__the_lines_of_a_bisect_run_come_before_the_answer_of_its_request() {
    let (repository, hashes) = bisecting();
    // The test goes on only once the file is there, which is written when its first line came in `log/line`.
    let waits = "echo testing one; n=0; while [ ! -f go ]; do n=$((n+1)); if [ $n -gt 400 ]; then exit 129; fi; \
                 sleep 0.05; done; test ! -f c.txt";
    let (mut engine, id) = running(&repository, waits);
    let lines = lines_until(&mut engine, |entry| entry["line"] == json!("testing one"));
    assert_eq!(lines[0]["kind"], json!("step"), "{lines:?}");
    assert!(
        lines[0]["line"].as_str().unwrap().starts_with("git bisect run sh -c "),
        "{lines:?}"
    );
    assert_eq!(lines.last().unwrap()["kind"], json!("output"));
    std::fs::write(repository.path().join("go"), "go").unwrap();
    let finished = engine.answer(id);
    assert_eq!(finished["result"]["kind"], json!("ran"), "{finished}");
    assert_eq!(repository.git(&["rev-parse", "refs/bisect/bad"]).trim(), hashes[2]);
    let state = engine.notification_of("repository/state");
    assert_eq!(state["params"]["state"]["bisect"]["remaining"], json!(1), "{state}");
}

#[test]
#[allow(non_snake_case, reason = "tests are named <feature>__<what they check>")]
fn bisect_run__cancelling_the_request_ends_the_test_and_leaves_the_bisect_under_way() {
    let (repository, hashes) = bisecting();
    let tested = repository.git(&["rev-parse", "HEAD"]).trim().to_owned();
    let (mut engine, id) = running(&repository, "echo started; sleep 30");
    let _lines = lines_until(&mut engine, |entry| entry["line"] == json!("started"));
    let asked = Instant::now();
    engine.notify("$/cancel", &json!({ "id": id }));
    let answer = engine.answer(id);
    assert!(
        asked.elapsed() < Duration::from_secs(5),
        "it took {:?}",
        asked.elapsed()
    );
    assert_eq!(answer["error"]["code"], json!(7), "{answer}");
    assert!(repository.path().join(".git/BISECT_START").exists());
    assert_eq!(repository.git(&["rev-parse", "HEAD"]).trim(), tested);
    assert_eq!(repository.git(&["rev-parse", "refs/bisect/bad"]).trim(), hashes[4]);
    // The state read after it still has the bisect, to answer by hand or to run a test again.
    let state = engine.notification_of("repository/state");
    assert_eq!(state["params"]["state"]["bisect"]["remaining"], json!(4), "{state}");
}
