//! `read/review.line-blame` (version 1.16, milestone M53): the lines of one version of a conflict, each with who last
//! changed it, asked as the extension asks it during a merge and after a stash applied.

use serde_json::{Value, json};
use testkit::Repository;
use text::conflicts::{fingerprint, parse_markers, split_lines};

use crate::reads::{opened, result};

/// `one.txt`, `a b c d` one a line, whose second line `main` changed with **Fix the parser** and whose third
/// `feature` changed with **Draw the map**; `main` is checked out.
fn two_branches() -> Repository {
    let mut repository = Repository::new();
    let _ = repository.commit("Add the files", &[("one.txt", "a\nb\nc\nd\n")]);
    repository.branch("feature");
    let _ = repository.commit("Fix the parser", &[("one.txt", "a\nB\nc\nd\n")]);
    repository.checkout("feature");
    let _ = repository.commit("Draw the map", &[("one.txt", "a\nb\nC\nd\n")]);
    repository.checkout("main");
    repository
}

/// The fingerprint of the first conflict of `one.txt` as it is on disk.
fn first_conflict(repository: &Repository) -> String {
    let text = std::fs::read_to_string(repository.path().join("one.txt")).unwrap();
    let lines: Vec<&str> = split_lines(&text).iter().map(|line| line.text).collect();
    let marked = parse_markers(&text).unwrap();
    let conflict = marked.first().expect("the file has a conflict");
    fingerprint(&lines[conflict.span.clone()]).0
}

/// The lines of a version of a conflict of `one.txt`, as the engine answers them.
fn lines_of(repository: &Repository, conflict: &str, version: &str) -> Value {
    let mut engine = opened(repository);
    result(
        &mut engine,
        repository,
        "read/review.line-blame",
        json!({ "path": "one.txt", "conflict": conflict, "version": version }),
    )
}

/// The text of each line of an answer with the summary of the commit that last changed it, or none.
fn summaries(answer: &Value) -> Vec<(String, Option<String>)> {
    answer["lines"]
        .as_array()
        .unwrap()
        .iter()
        .map(|line| {
            (
                line["text"].as_str().unwrap().to_owned(),
                line["blame"]["summary"].as_str().map(str::to_owned),
            )
        })
        .collect()
}

/// A line and the summary of its commit.
fn line(text: &str, summary: Option<&str>) -> (String, Option<String>) {
    (text.to_owned(), summary.map(str::to_owned))
}

#[test]
fn the_lines_of_each_version_of_a_conflict_of_a_merge_with_who_last_changed_them() {
    let repository = two_branches();
    let _status = repository
        .command("git")
        .args(["merge", "--no-ff", "--no-edit", "feature"])
        .output()
        .unwrap();
    let conflict = first_conflict(&repository);
    let current = lines_of(&repository, &conflict, "current");
    assert_eq!(
        summaries(&current),
        [line("B", Some("Fix the parser")), line("c", Some("Add the files"))],
        "{current}"
    );
    assert_eq!(current["above"], json!(0));
    let first = &current["lines"][0]["blame"];
    assert_eq!(first["commit"], json!(repository.git(&["rev-parse", "HEAD"]).trim()));
    assert_eq!(first["author"], json!("Test Author"));
    assert!(first["authorTime"].as_i64().is_some_and(|time| time > 0), "{first}");
    let incoming = lines_of(&repository, &conflict, "incoming");
    assert_eq!(
        summaries(&incoming),
        [line("b", Some("Add the files")), line("C", Some("Draw the map"))],
        "{incoming}"
    );
    let base = lines_of(&repository, &conflict, "base");
    assert_eq!(
        summaries(&base),
        [line("b", Some("Add the files")), line("c", Some("Add the files"))],
        "{base}"
    );
    let unknown = lines_of(&repository, "0000000000000000", "current");
    assert_eq!(unknown, json!({ "above": 0, "lines": [] }));
}

#[test]
fn after_a_stash_applied_only_the_lines_of_the_current_side_have_who_last_changed_them() {
    let mut repository = two_branches();
    std::fs::write(repository.path().join("one.txt"), "a\nB2\nc\nd\n").unwrap();
    let _ = repository.git(&["stash", "push", "--quiet"]);
    let _ = repository.commit("Change it again", &[("one.txt", "a\nB3\nc\nd\n")]);
    let _status = repository.command("git").args(["stash", "pop"]).output().unwrap();
    let conflict = first_conflict(&repository);
    let current = lines_of(&repository, &conflict, "current");
    assert_eq!(summaries(&current), [line("B3", Some("Change it again"))], "{current}");
    let incoming = lines_of(&repository, &conflict, "incoming");
    assert_eq!(summaries(&incoming), [line("B2", None)], "{incoming}");
    let base = lines_of(&repository, &conflict, "base");
    assert!(summaries(&base).iter().all(|(_, summary)| summary.is_none()), "{base}");
}
