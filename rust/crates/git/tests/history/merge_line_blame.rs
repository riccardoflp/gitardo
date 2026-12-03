//! `merge-view.read-line-blame` against throwaway repositories stopped on a conflict: the lines of a version git kept
//! of a file, each with who last changed it in the commit of that version.

use std::sync::Arc;

use git::read::blame::Whitespace;
use git::read::merge_view::{LineBlameRequest, VersionBlame, pair_lines, read_line_blame};
use model::blame::{BlameCommit, BlameLine, BlamedLine};
use model::review::Version;
use model::{CommitId, Timestamp};
use testkit::Repository;

use crate::{git, write};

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

/// Merges `feature`, which stops on a conflict.
fn merge_feature(repository: &Repository) {
    let _stopped = repository
        .command("git")
        .args(["merge", "--no-ff", "--no-edit", "feature"])
        .output()
        .unwrap();
}

/// The lines of the run a line of a version of a file is in.
fn blame(repository: &Repository, file: &str, version: Version, line: usize) -> VersionBlame {
    let request = LineBlameRequest {
        file: file.to_owned(),
        version,
        line,
        whitespace: Whitespace::Counted,
    };
    read_line_blame(&git(repository), &request).unwrap()
}

/// The text of each line with the summary of the commit that last changed it, or none.
fn summaries(blame: &VersionBlame) -> Vec<(&str, Option<&str>)> {
    blame
        .lines
        .iter()
        .map(|line| {
            (
                line.text.as_str(),
                line.commit.as_ref().map(|commit| commit.summary.as_str()),
            )
        })
        .collect()
}

#[test]
fn merge_view_read_line_blame__gives_the_lines_of_each_version_of_a_merge_with_their_commits() {
    let repository = two_branches();
    merge_feature(&repository);
    let added = Some("Add the files");
    let current = blame(&repository, "one.txt", Version::Current, 2);
    assert_eq!(current.first_line, 1);
    assert_eq!(
        summaries(&current),
        [("a", added), ("B", Some("Fix the parser")), ("c", added), ("d", added)]
    );
    let head = repository.git(&["rev-parse", "HEAD"]);
    assert_eq!(
        current.lines[1].commit.as_ref().map(|commit| commit.id.as_str()),
        Some(head.trim())
    );
    let incoming = blame(&repository, "one.txt", Version::Incoming, 2);
    assert_eq!(
        summaries(&incoming),
        [("a", added), ("b", added), ("C", Some("Draw the map")), ("d", added)]
    );
    let base = blame(&repository, "one.txt", Version::Base, 4);
    assert_eq!(
        summaries(&base),
        [("a", added), ("b", added), ("c", added), ("d", added)]
    );
}

#[test]
fn merge_view_read_line_blame__gives_the_run_of_200_lines_a_line_is_in() {
    let mut repository = Repository::new();
    let numbered = |changed: &str| -> String {
        (1..=300)
            .map(|number| {
                if number == 250 {
                    format!("{changed}\n")
                } else {
                    format!("line {number}\n")
                }
            })
            .collect()
    };
    let _ = repository.commit("Add the files", &[("long.txt", &numbered("line 250"))]);
    repository.branch("feature");
    let _ = repository.commit("Fix the parser", &[("long.txt", &numbered("mine"))]);
    repository.checkout("feature");
    let _ = repository.commit("Draw the map", &[("long.txt", &numbered("theirs"))]);
    repository.checkout("main");
    merge_feature(&repository);
    let current = blame(&repository, "long.txt", Version::Current, 250);
    assert_eq!((current.first_line, current.lines.len()), (201, 100));
    assert_eq!(summaries(&current)[0], ("line 201", Some("Add the files")));
    assert_eq!(summaries(&current)[49], ("mine", Some("Fix the parser")));
    assert_eq!(summaries(&current)[99], ("line 300", Some("Add the files")));
    let first = blame(&repository, "long.txt", Version::Incoming, 200);
    assert_eq!((first.first_line, first.lines.len()), (1, 200));
}

#[test]
fn merge_view_read_line_blame__gives_no_blame_for_the_incoming_side_of_a_stash_applied() {
    let mut repository = two_branches();
    write(&repository, "one.txt", "a\nB2\nc\nd\n");
    let _ = repository.git(&["stash", "push", "--quiet"]);
    let _ = repository.commit("Change it again", &[("one.txt", "a\nB3\nc\nd\n")]);
    let _stopped = repository.command("git").args(["stash", "pop"]).output().unwrap();
    let incoming = blame(&repository, "one.txt", Version::Incoming, 2);
    assert_eq!(
        summaries(&incoming),
        [("a", None), ("B2", None), ("c", None), ("d", None)]
    );
    let current = blame(&repository, "one.txt", Version::Current, 2);
    assert_eq!(summaries(&current)[1], ("B3", Some("Change it again")));
    assert_eq!(summaries(&current)[0], ("a", Some("Add the files")));
}

#[test]
fn merge_view_read_line_blame__gives_no_blame_for_a_line_the_commit_has_with_another_text() {
    let commit = Arc::new(BlameCommit {
        id: CommitId::parse(&"a".repeat(40)).unwrap(),
        author: String::from("Ann Lee"),
        author_time: Timestamp(1_700_000_000),
        summary: String::from("Fix the parser"),
        previous: None,
    });
    let blamed = |text: &str| BlamedLine {
        text: text.to_owned(),
        blame: Some(BlameLine::Committed(Arc::clone(&commit))),
    };
    let paired = pair_lines(
        &["  same  ", "shown", "past the blame"],
        &[blamed("same"), blamed("committed")],
    );
    let commits: Vec<bool> = paired.iter().map(|line| line.commit.is_some()).collect();
    assert_eq!(commits, [true, false, false]);
    assert_eq!(paired[1].text, "shown");
}

#[test]
fn merge_view_read_line_blame__gives_no_line_for_a_file_not_in_conflict_or_a_line_past_the_end() {
    let repository = two_branches();
    assert_eq!(
        blame(&repository, "one.txt", Version::Current, 1),
        VersionBlame::default()
    );
    merge_feature(&repository);
    assert_eq!(
        blame(&repository, "one.txt", Version::Current, 5),
        VersionBlame::default()
    );
    assert_eq!(
        blame(&repository, "one.txt", Version::Current, 0),
        VersionBlame::default()
    );
    assert_eq!(blame(&repository, "one.txt", Version::Current, 4).lines.len(), 4);
}
