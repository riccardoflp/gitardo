//! The read of the Insights tab that version 1.24 adds for milestone M61 (`insights.read-numbers`), asked as the
//! extension asks it: the numbers of a repository, of a folder and of a branch, those so far in a notification before
//! the answer, a span counted back from the engine's clock, and a read cancelled.

use std::time::Duration;

use serde_json::{Value, json};
use testkit::Repository;

use crate::harness::folder;
use crate::reads::{opened, result};

/// A repository with `src/a.rs` changed by three commits, one of them of Ada, who also added `docs/b.md`, and a
/// branch `feature` with one commit more.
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

/// The paths of the files of some numbers.
fn paths(numbers: &Value) -> Vec<&str> {
    numbers["files"]
        .as_array()
        .unwrap()
        .iter()
        .map(|file| file["path"].as_str().unwrap())
        .collect()
}

#[test]
fn the_numbers_of_a_history_the_engine_answers_the_numbers_of_a_repository_of_a_folder_and_of_a_branch() {
    let repository = repository();
    let mut engine = opened(&repository);
    let method = "read/insights.read-numbers";
    let all = result(&mut engine, &repository, method, json!({ "span": "all" }));
    assert_eq!(all["commits"], json!(3), "{all}");
    assert_eq!(all["lines"], json!({ "added": 6, "removed": 2 }));
    assert_eq!((&all["filesCount"], &all["peopleCount"]), (&json!(2), &json!(2)));
    assert_eq!(
        all["files"],
        json!([
            { "path": "src/a.rs", "commits": 3, "lines": { "added": 5, "removed": 2 } },
            { "path": "docs/b.md", "commits": 1, "lines": { "added": 1, "removed": 0 } }
        ])
    );
    assert_eq!(all["people"][0]["name"], json!("Test Author"));
    assert_eq!(
        all["people"][1],
        json!({ "name": "Ada", "email": "ada@example.com", "commits": 1, "lines": { "added": 1, "removed": 1 } })
    );
    assert_eq!(all["isCapped"], json!(false));
    let weeks = all["weeks"].as_array().unwrap();
    assert_eq!(
        weeks.first().unwrap()["commits"],
        json!(3),
        "the bars start at the oldest commit"
    );
    assert!(
        weeks
            .iter()
            .all(|bar| bar["weeks"].as_u64().is_some_and(|weeks| weeks >= 1))
    );

    let folder_only = result(
        &mut engine,
        &repository,
        method,
        json!({ "span": "all", "path": "docs" }),
    );
    assert_eq!(
        (&folder_only["commits"], paths(&folder_only)),
        (&json!(1), vec!["docs/b.md"])
    );
    let branch = json!({ "span": "all", "revision": "refs/heads/feature" });
    let branch = result(&mut engine, &repository, method, branch);
    assert_eq!(branch["commits"], json!(4));
    assert_eq!(paths(&branch), ["src/a.rs", "docs/b.md", "src/c.rs"]);
    // The commits of the tests are of January 2025: none is of the last 30 days of the engine's clock.
    let month = result(&mut engine, &repository, method, json!({ "span": "days30" }));
    assert_eq!(month["commits"], json!(0));
    let weeks = month["weeks"].as_array().map_or(0, Vec::len);
    assert!(weeks == 5 || weeks == 6, "30 days touch five weeks, or six: {weeks}");
}

#[test]
fn the_numbers_of_a_history_the_numbers_so_far_come_in_a_notification_before_the_answer() {
    let repository = repository();
    let mut engine = opened(&repository);
    let read = engine.send(
        "read/insights.read-numbers",
        &json!({ "repository": folder(&repository), "span": "all" }),
    );
    let answer = engine.answer(read);
    assert_eq!(answer["result"]["commits"], json!(3), "{answer}");
    let so_far = engine.notifications("read/insights.numbers", Duration::from_millis(100));
    assert!(
        !so_far.is_empty(),
        "the commits whose record was whole were counted first"
    );
    for said in &so_far {
        assert_eq!(said["params"]["read"], json!(read));
        assert!(
            said["params"]["numbers"]["commits"]
                .as_u64()
                .is_some_and(|commits| commits < 3)
        );
    }
}

#[test]
fn the_numbers_of_a_history_cancelled_it_answers_cancelled_or_its_numbers_and_the_engine_reads_on() {
    let repository = repository();
    let mut engine = opened(&repository);
    let read = engine.send(
        "read/insights.read-numbers",
        &json!({ "repository": folder(&repository), "span": "all" }),
    );
    engine.notify("$/cancel", &json!({ "id": read }));
    let answer = engine.answer(read);
    // The read of three commits may end before the cancel is read: either way it is answered once.
    assert!(
        answer["error"]["code"] == json!(7) || answer["result"]["commits"] == json!(3),
        "{answer}"
    );
    let again = result(
        &mut engine,
        &repository,
        "read/insights.read-numbers",
        json!({ "span": "all" }),
    );
    assert_eq!(again["commits"], json!(3));
    let unknown = engine.ask(
        "read/insights.read-numbers",
        &json!({ "repository": folder(&repository), "span": "decade" }),
    );
    assert_eq!(unknown["error"]["code"], json!(-32602), "{unknown}");
}
