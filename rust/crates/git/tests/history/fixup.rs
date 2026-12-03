//! `fixup.read-unpushed-line` and `fixup.read-staged-lines` against throwaway repositories.

use git::read::fixup::{StagedLinesRequest, UnpushedLineRequest, read_staged_lines, read_unpushed_line};
use model::CommitId;
use model::fixup::{LineChanges, StagedContent, StagedLines, WholeFile};
use testkit::{Remote, Repository};

use crate::{git, write};

/// The subjects of the commits not pushed, newest first.
fn line(repository: &Repository) -> Vec<String> {
    read_unpushed_line(&git(repository), &UnpushedLineRequest)
        .unwrap()
        .into_iter()
        .map(|commit| commit.subject)
        .collect()
}

/// What is staged in a repository.
fn staged(repository: &Repository) -> StagedLines {
    read_staged_lines(&git(repository), &StagedLinesRequest).unwrap()
}

/// The changes of the lines of a staged file.
fn lines_of<'a>(staged: &'a StagedLines, path: &str) -> &'a LineChanges {
    match &staged.files.iter().find(|file| file.path == path).unwrap().content {
        StagedContent::Lines(lines) => lines,
        StagedContent::Whole(whole) => panic!("{path} is staged whole: {whole:?}"),
    }
}

/// Why a staged file has no changes of lines.
fn whole(staged: &StagedLines, path: &str) -> WholeFile {
    match &staged.files.iter().find(|file| file.path == path).unwrap().content {
        StagedContent::Whole(whole) => *whole,
        StagedContent::Lines(_) => panic!("{path} has changes of lines"),
    }
}

/// A commit by its hash.
fn id(hash: &str) -> CommitId {
    CommitId::parse(hash).unwrap()
}

/// A repository with one commit pushed and two commits after it.
fn two_ahead() -> Repository {
    let mut repository = Repository::new();
    let _ = repository.commit("Add the parser", &[("parser.rs", "1\n")]);
    let _remote = Remote::new(&repository);
    let _ = repository.commit("Add a", &[("a.txt", "one\ntwo\nthree\n")]);
    let _ = repository.commit("Add b", &[("b.txt", "one\n")]);
    repository
}

#[test]
fn fixup_read_unpushed_line__gives_the_commits_after_the_remote_branch_newest_first() {
    assert_eq!(line(&two_ahead()), ["Add b", "Add a"]);
}

#[test]
fn fixup_read_unpushed_line__a_branch_of_another_remote_ends_the_line() {
    let repository = two_ahead();
    let other = repository.path().parent().unwrap().join("other.git");
    let _ = repository.git(&["init", "--quiet", "--bare", other.to_str().unwrap()]);
    let _ = repository.git(&["remote", "add", "backup", other.to_str().unwrap()]);
    let _ = repository.git(&["push", "--quiet", "backup", "HEAD~1:refs/heads/kept"]);
    assert_eq!(line(&repository), ["Add b"]);
}

#[test]
fn fixup_read_unpushed_line__a_merge_ends_the_line_and_is_not_in_it() {
    let mut repository = Repository::new();
    let _ = repository.commit("Add the parser", &[("parser.rs", "1\n")]);
    repository.branch("feature");
    repository.checkout("feature");
    let _ = repository.commit("Add the lexer", &[("lexer.rs", "1\n")]);
    repository.checkout("main");
    let _ = repository.commit("Fix the parser", &[("parser.rs", "2\n")]);
    repository.merge("feature");
    let _ = repository.commit("Add a", &[("a.txt", "one\n")]);
    let _ = repository.commit("Add b", &[("b.txt", "one\n")]);
    assert_eq!(line(&repository), ["Add b", "Add a"]);
}

#[test]
fn fixup_read_unpushed_line__with_no_remote_gives_every_commit() {
    let mut repository = Repository::new();
    let _ = repository.commit("Add the parser", &[("parser.rs", "1\n")]);
    let _ = repository.commit("Fix the parser", &[("parser.rs", "2\n")]);
    assert_eq!(line(&repository), ["Fix the parser", "Add the parser"]);
}

#[test]
fn fixup_read_unpushed_line__before_the_first_commit_gives_nothing() {
    let repository = Repository::new();
    assert_eq!(line(&repository), Vec::<String>::new());
    assert_eq!(staged(&repository), StagedLines::default());
}

#[test]
fn fixup_read_staged_lines__gives_each_change_with_the_commits_of_its_lines() {
    let mut repository = two_ahead();
    let add_a = repository.git(&["rev-parse", "HEAD~1"]).trim().to_owned();
    let fix = repository.commit("Fix a", &[("a.txt", "one\ntwo\n3\n")]);
    write(&repository, "a.txt", "one\n2\n3\nfour\n");
    let _ = repository.git(&["add", "a.txt"]);
    let staged = staged(&repository);
    assert_eq!(staged.head, Some(id(&fix)));
    assert_eq!(staged.line.len(), 3);
    let lines = lines_of(&staged, "a.txt");
    assert_eq!(lines.head, b"diff --git a/a.txt b/a.txt\n--- a/a.txt\n+++ b/a.txt\n");
    let [changed, added] = lines.changes.as_slice() else {
        panic!("two changes: {:?}", lines.changes)
    };
    assert_eq!(changed.lines, b"-two\n+2\n");
    assert_eq!(changed.blame.removed, [id(&add_a)]);
    assert_eq!(changed.blame.before, Some(id(&add_a)));
    assert_eq!(changed.blame.after, Some(id(&fix)));
    assert_eq!((added.place.old_start, added.place.old_count), (3, 0));
    assert_eq!(added.blame.removed, Vec::<CommitId>::new());
    assert_eq!(added.blame.before, Some(id(&fix)));
    assert_eq!(added.blame.after, None);
}

#[test]
fn fixup_read_staged_lines__a_new_a_deleted_and_a_binary_file_are_whole() {
    let mut repository = two_ahead();
    let _ = repository.commit("Add a logo", &[("logo.png", "\0one\n")]);
    write(&repository, "new.txt", "new\n");
    write(&repository, "logo.png", "\0two\n");
    let _ = repository.git(&["rm", "--quiet", "b.txt"]);
    let _ = repository.git(&["add", "new.txt", "logo.png"]);
    let staged = staged(&repository);
    assert_eq!(whole(&staged, "new.txt"), WholeFile::Added);
    assert_eq!(whole(&staged, "b.txt"), WholeFile::Deleted);
    assert_eq!(whole(&staged, "logo.png"), WholeFile::Binary);
}

#[test]
fn fixup_read_staged_lines__a_file_whose_mode_changed_is_whole() {
    let repository = two_ahead();
    write(&repository, "a.txt", "one\n2\nthree\n");
    let _ = repository.git(&["add", "a.txt"]);
    let _ = repository.git(&["update-index", "--chmod=+x", "a.txt"]);
    assert_eq!(whole(&staged(&repository), "a.txt"), WholeFile::Other);
}

#[test]
fn fixup_read_staged_lines__keeps_the_mark_of_no_line_break_at_the_end() {
    let mut repository = two_ahead();
    let _ = repository.commit("Add c", &[("c.txt", "one\ntwo")]);
    write(&repository, "c.txt", "one\n2");
    let _ = repository.git(&["add", "c.txt"]);
    let staged = staged(&repository);
    let change = &lines_of(&staged, "c.txt").changes[0];
    assert_eq!(
        String::from_utf8_lossy(&change.lines),
        "-two\n\\ No newline at end of file\n+2\n\\ No newline at end of file\n"
    );
}

#[test]
fn fixup_read_staged_lines__the_tree_is_the_tree_of_the_index() {
    let repository = two_ahead();
    write(&repository, "a.txt", "one\n2\nthree\n");
    write(&repository, "new.txt", "new\n");
    let _ = repository.git(&["add", "a.txt", "new.txt"]);
    let staged = staged(&repository);
    assert_eq!(repository.git(&["diff", "--cached", "--name-only", &staged.tree]), "");
    assert_eq!(staged.tree.len(), 40);
}

#[test]
fn fixup_read_staged_lines__reads_a_file_named_with_a_space_and_an_accent() {
    let mut repository = two_ahead();
    let added = repository.commit("Add the notes", &[("my notés [1].txt", "one\ntwo\n")]);
    write(&repository, "my notés [1].txt", "one\n2\n");
    let _ = repository.git(&["add", "--", ":(literal)my notés [1].txt"]);
    let staged = staged(&repository);
    let change = &lines_of(&staged, "my notés [1].txt").changes[0];
    assert_eq!(change.blame.removed, [id(&added)]);
}

#[test]
fn fixup_read_staged_lines__an_empty_file_has_changes_with_no_commit() {
    let mut repository = two_ahead();
    let _ = repository.commit("Add an empty file", &[("empty.txt", "")]);
    write(&repository, "empty.txt", "first\n");
    let _ = repository.git(&["add", "empty.txt"]);
    let staged = staged(&repository);
    let change = &lines_of(&staged, "empty.txt").changes[0];
    assert_eq!((change.blame.before.clone(), change.blame.after.clone()), (None, None));
}
