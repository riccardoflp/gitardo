//! `explain.read-material` against throwaway repositories: the messages and the diffs of some commits, and of the
//! commits of a range.

use git::Git;
use git::read::explain::{MaterialRequest, read_material};
use model::CommitId;
use model::compare::CompareMode;
use model::explain::{CommitRange, Material, Subject};
use testkit::Repository;

/// The commit a revision stands for.
fn id(repository: &Repository, revision: &str) -> CommitId {
    CommitId::parse(repository.git(&["rev-parse", revision]).trim()).unwrap()
}

/// What is read of some commits.
fn of_commits(repository: &Repository, commits: Vec<CommitId>) -> Material {
    let request = MaterialRequest {
        subject: Subject::Commits(commits),
    };
    read_material(&Git::new(repository.path()), &request).unwrap()
}

/// What is read of a range from `main` to `feature`.
fn of_range(repository: &Repository, mode: CompareMode, path: Option<&str>) -> Material {
    let request = MaterialRequest {
        subject: Subject::Range(CommitRange {
            from: id(repository, "main"),
            to: id(repository, "feature"),
            mode,
            path: path.map(str::to_owned),
        }),
    };
    read_material(&Git::new(repository.path()), &request).unwrap()
}

/// The first lines of the messages read.
fn subjects(material: &Material) -> Vec<&str> {
    material
        .commits
        .iter()
        .map(|commit| commit.message.lines().next().unwrap_or_default())
        .collect()
}

/// `main` with a commit of its own after `feature` left it with two, one of them in `src`.
fn diverged() -> Repository {
    let mut repository = Repository::new();
    let _ = repository.commit("First", &[("a.txt", "1\n")]);
    repository.branch("feature");
    let _ = repository.commit("Only on main", &[("main.txt", "main\n")]);
    repository.checkout("feature");
    let _ = repository.commit("Add the parser", &[("src/parser.rs", "parser\n")]);
    let _ = repository.commit("Say so", &[("notes.txt", "notes\n")]);
    repository
}

#[test]
fn explain_read_material__a_commit_gives_its_hash_its_whole_message_and_its_diff_after_its_counts() {
    let mut repository = Repository::new();
    let _ = repository.commit("First", &[("a.txt", "1\n")]);
    let hash = repository.commit("Change a\n\nBecause one was not enough.", &[("a.txt", "1\n2\n")]);
    let material = of_commits(&repository, vec![id(&repository, "HEAD")]);
    let commit = material.commits.first().unwrap();
    assert_eq!(commit.id.as_str(), hash);
    assert_eq!(commit.message, "Change a\n\nBecause one was not enough.");
    let diff = &material.diffs.first().unwrap().text;
    assert!(
        diff.starts_with("1\t0\ta.txt\n\ndiff --git a/a.txt b/a.txt\n"),
        "{diff}"
    );
    assert!(diff.ends_with("+2\n"), "{diff}");
    assert!(!material.has_more_commits);
}

#[test]
fn explain_read_material__two_commits_come_in_the_order_asked_each_with_its_own_diff() {
    let mut repository = Repository::new();
    let _ = repository.commit("First", &[("a.txt", "1\n")]);
    let _ = repository.commit("Second", &[("b.txt", "2\n")]);
    let _ = repository.commit("Third", &[("c.txt", "3\n")]);
    let material = of_commits(&repository, vec![id(&repository, "HEAD"), id(&repository, "HEAD~2")]);
    assert_eq!(subjects(&material), ["Third", "First"]);
    let diffs: Vec<&str> = material.diffs.iter().map(|diff| diff.text.as_str()).collect();
    assert!(diffs.first().unwrap().contains("c.txt") && !diffs.first().unwrap().contains("a.txt"));
    assert!(diffs.get(1).unwrap().contains("a.txt") && !diffs.get(1).unwrap().contains("c.txt"));
    assert_eq!(material.diffs.get(1).unwrap().commit, Some(id(&repository, "HEAD~2")));
}

#[test]
fn explain_read_material__a_merge_is_diffed_against_its_first_parent_once() {
    let mut repository = diverged();
    repository.checkout("main");
    repository.merge("feature");
    let material = of_commits(&repository, vec![id(&repository, "HEAD")]);
    assert_eq!(material.commits.len(), 1);
    assert_eq!(material.diffs.len(), 1);
    let diff = &material.diffs.first().unwrap().text;
    assert_eq!(diff.matches("diff --git a/src/parser.rs").count(), 1, "{diff}");
    assert!(
        !diff.contains("main.txt"),
        "what the first parent had is no change: {diff}"
    );
}

#[test]
fn explain_read_material__a_range_has_the_commits_of_the_second_and_its_diff_since_they_diverged_or_whole() {
    let repository = diverged();
    let since = of_range(&repository, CompareMode::SinceDiverged, None);
    assert_eq!(subjects(&since), ["Say so", "Add the parser"]);
    let diff = &since.diffs.first().unwrap().text;
    assert!(diff.contains("src/parser.rs") && diff.contains("notes.txt"), "{diff}");
    assert!(!diff.contains("main.txt"), "{diff}");
    assert_eq!(since.diffs.first().unwrap().commit, None);
    let everything = of_range(&repository, CompareMode::Everything, None);
    assert!(everything.diffs.first().unwrap().text.contains("main.txt"));
    assert_eq!(subjects(&everything), ["Say so", "Add the parser"]);
}

#[test]
fn explain_read_material__narrowed_to_a_path_what_is_outside_it_is_left_out() {
    let repository = diverged();
    let material = of_range(&repository, CompareMode::SinceDiverged, Some("src"));
    assert_eq!(subjects(&material), ["Add the parser"]);
    let diff = &material.diffs.first().unwrap().text;
    assert!(diff.contains("src/parser.rs") && !diff.contains("notes.txt"), "{diff}");
}

#[test]
fn explain_read_material__of_101_commits_of_a_range_100_are_kept_and_more_are_said() {
    let mut repository = Repository::new();
    let _ = repository.commit("First", &[("a.txt", "1\n")]);
    repository.branch("feature");
    repository.checkout("feature");
    for index in 0..101 {
        let _ = repository.commit(&format!("Commit {index}"), &[]);
    }
    let material = of_range(&repository, CompareMode::SinceDiverged, None);
    assert_eq!(material.commits.len(), 100);
    assert!(material.has_more_commits);
    assert_eq!(subjects(&material).first(), Some(&"Commit 100"));
    assert_eq!(material.diffs.first().unwrap().text, "");
}

#[test]
fn explain_read_material__no_color_and_no_external_diff_even_when_the_user_set_them_up() {
    let mut repository = diverged();
    let _ = repository.git(&["config", "color.diff", "always"]);
    let _ = repository.git(&["config", "color.ui", "always"]);
    let _ = repository.git(&["config", "diff.external", "no-such-program"]);
    let _ = repository.git(&["config", "diff.mnemonicPrefix", "true"]);
    let _ = repository.commit("Third", &[("notes.txt", "more\n")]);
    let range = of_range(&repository, CompareMode::SinceDiverged, None);
    let commit = of_commits(&repository, vec![id(&repository, "HEAD")]);
    for diff in [&range.diffs, &commit.diffs].into_iter().flatten() {
        assert!(diff.text.contains("+more"), "{}", diff.text);
        assert!(!diff.text.contains('\u{1b}'), "{}", diff.text);
        assert!(
            diff.text.contains("diff --git a/notes.txt b/notes.txt"),
            "{}",
            diff.text
        );
    }
    assert!(!range.commits.iter().any(|commit| commit.message.contains('\u{1b}')));
}
