//! The numbers of a history (`insights.read-numbers`) against throwaway repositories: the commits, the files and the
//! people counted, a rename, a binary file, a merge, `.mailmap`, a span, a folder, the cap, a read cancelled and a
//! repository with no commit.

use git::read::insights::{NumbersRequest, read_numbers};
use git::{CancelToken, GitError};
use model::Timestamp;
use model::insights::{Lines, Numbers};
use testkit::{FIRST_COMMIT_TIME, Repository};

use crate::git;

/// A day, in seconds.
const DAY: i64 = 86_400;

/// A moment after every commit of a test.
fn now() -> Timestamp {
    Timestamp(i64::try_from(FIRST_COMMIT_TIME).unwrap() + DAY)
}

/// The numbers of the whole history of what is checked out.
fn numbers(repository: &Repository) -> Numbers {
    numbers_of(repository, &NumbersRequest::up_to(now()))
}

/// The numbers a request gives.
fn numbers_of(repository: &Repository, request: &NumbersRequest) -> Numbers {
    read_numbers(&git(repository), request, &mut |_| {}).unwrap()
}

/// Commits what is staged and the files given as someone, a minute after the commit before.
fn commit_as(repository: &mut Repository, author: &str, files: &[(&str, &str)]) {
    for (name, content) in files {
        crate::write(repository, name, content);
    }
    let _ = repository.git(&["add", "--all"]);
    let _ = repository.git(&["commit", "--quiet", "-m", "A change", "--author", author]);
    let _ = repository.commit("Pass a minute", &[]);
}

/// A file listed: its path, its commits, and its lines added and removed.
type Listed<'a> = (&'a str, u32, Option<(u64, u64)>);

/// The files listed, each with its commits and its lines.
fn files(numbers: &Numbers) -> Vec<Listed<'_>> {
    numbers
        .files
        .iter()
        .map(|file| {
            (
                file.path.as_str(),
                file.commits,
                file.lines.map(|lines| (lines.added, lines.removed)),
            )
        })
        .collect()
}

#[test]
fn insights_read_numbers__three_commits_of_two_authors_over_two_files() {
    let mut repository = Repository::new();
    let _ = repository.commit("Add a", &[("a.rs", "1\n2\n3\n")]);
    let _ = repository.commit("Change a, add b", &[("a.rs", "1\n2\nthree\n4\n"), ("b.rs", "1\n")]);
    crate::write(&repository, "a.rs", "1\n2\nthree\n");
    let _ = repository.git(&["commit", "--quiet", "-am", "Cut a", "--author", "Ada <ada@example.com>"]);
    let numbers = numbers(&repository);
    assert_eq!((numbers.commits, numbers.people_count, numbers.files_count), (3, 2, 2));
    assert_eq!(files(&numbers), [("a.rs", 3, Some((5, 2))), ("b.rs", 1, Some((1, 0)))]);
    assert_eq!(numbers.lines, Lines { added: 6, removed: 2 });
    let people: Vec<(&str, &str, u32)> = numbers
        .people
        .iter()
        .map(|person| (person.name.as_str(), person.email.as_str(), person.commits))
        .collect();
    assert_eq!(
        people,
        [("Test Author", "author@example.com", 2), ("Ada", "ada@example.com", 1)]
    );
    assert!(!numbers.is_capped);
    assert_eq!(numbers.weeks.iter().map(|bar| bar.commits).sum::<u32>(), 3);
}

#[test]
fn insights_read_numbers__a_rename_counts_the_commits_before_under_the_name_after() {
    let mut repository = Repository::new();
    let _ = repository.commit("Add a", &[("a.txt", "one\ntwo\nthree\nfour\n")]);
    let _ = repository.git(&["mv", "--", "a.txt", "b.txt"]);
    let _ = repository.commit("Rename a to b", &[("b.txt", "one\ntwo\nthree\nFOUR\n")]);
    assert_eq!(files(&numbers(&repository)), [("b.txt", 2, Some((5, 1)))]);
}

#[test]
fn insights_read_numbers__a_binary_file_is_a_file_changed_with_no_lines() {
    let mut repository = Repository::new();
    let _ = repository.commit("Add the logo", &[("logo.bin", "a\0b\0c")]);
    let numbers = numbers(&repository);
    assert_eq!(files(&numbers), [("logo.bin", 1, None)]);
    assert_eq!(numbers.lines, Lines::default());
}

#[test]
fn insights_read_numbers__a_merge_is_one_commit_and_its_lines_are_counted_once() {
    let mut repository = Repository::new();
    let _ = repository.commit("Add a", &[("a.rs", "1\n")]);
    repository.branch("feature");
    repository.checkout("feature");
    let _ = repository.commit("Add b", &[("b.rs", "1\n2\n")]);
    let _ = repository.commit("Add c", &[("c.rs", "1\n")]);
    repository.checkout("main");
    repository.merge("feature");
    let numbers = numbers(&repository);
    assert_eq!(numbers.commits, 4);
    assert_eq!(numbers.lines, Lines { added: 4, removed: 0 });
    assert_eq!(
        files(&numbers),
        [
            ("b.rs", 1, Some((2, 0))),
            ("a.rs", 1, Some((1, 0))),
            ("c.rs", 1, Some((1, 0)))
        ]
    );
}

#[test]
fn insights_read_numbers__mailmap_puts_the_commits_of_two_addresses_under_one_name() {
    let mut repository = Repository::new();
    commit_as(&mut repository, "ada <ada@old.example>", &[("a.rs", "1\n")]);
    commit_as(&mut repository, "Ada <ada@example.com>", &[("a.rs", "2\n")]);
    let before = numbers(&repository);
    assert!(before.people.iter().any(|person| person.name == "ada"));
    let _ = repository.commit(
        "Name Ada once",
        &[(".mailmap", "Ada <ada@example.com> ada <ada@old.example>\n")],
    );
    let after = numbers(&repository);
    let ada: Vec<(&str, u32)> = after
        .people
        .iter()
        .filter(|person| person.name.eq_ignore_ascii_case("ada"))
        .map(|person| (person.email.as_str(), person.commits))
        .collect();
    assert_eq!(ada, [("ada@example.com", 2)]);
}

#[test]
fn insights_read_numbers__a_span_leaves_out_older_commits_and_a_folder_counts_only_its_files() {
    let mut repository = Repository::new();
    let _ = repository.commit("Add the files", &[("src/a.rs", "1\n"), ("docs/b.md", "1\n")]);
    let old = i64::try_from(FIRST_COMMIT_TIME).unwrap() + 60;
    let _ = repository.commit("Change the docs", &[("docs/b.md", "2\n")]);
    crate::write(&repository, "src/a.rs", "2\n");
    let late = old + 40 * DAY;
    let output = repository
        .command("git")
        .env("GIT_COMMITTER_DATE", format!("{late} +0000"))
        .args(["commit", "--quiet", "-am", "Change a, forty days later"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let now = Timestamp(late + DAY);
    let spanned = NumbersRequest {
        since: Some(Timestamp(now.0 - 30 * DAY)),
        ..NumbersRequest::up_to(now)
    };
    let numbers = numbers_of(&repository, &spanned);
    assert_eq!(numbers.commits, 1);
    assert_eq!(files(&numbers), [("src/a.rs", 1, Some((1, 1)))]);
    assert!(numbers.weeks.len() >= 5, "{:?}", numbers.weeks);
    let folder = NumbersRequest {
        path: Some(String::from("docs")),
        ..NumbersRequest::up_to(now)
    };
    let numbers = numbers_of(&repository, &folder);
    assert_eq!(numbers.commits, 2);
    assert_eq!(files(&numbers), [("docs/b.md", 2, Some((2, 1)))]);
}

#[test]
fn insights_read_numbers__a_path_with_spaces_and_accents_comes_back_as_git_has_it() {
    let mut repository = Repository::new();
    let _ = repository.commit("Add the parser", &[("src/the parsé [1].rs", "1\n")]);
    assert_eq!(
        files(&numbers(&repository)),
        [("src/the parsé [1].rs", 1, Some((1, 0)))]
    );
    let file = NumbersRequest {
        path: Some(String::from("src/the parsé [1].rs")),
        ..NumbersRequest::up_to(now())
    };
    assert_eq!(numbers_of(&repository, &file).commits, 1);
}

#[test]
fn insights_read_numbers__asked_for_at_most_2_of_3_commits_it_counts_the_newest_and_says_it_is_capped() {
    let mut repository = Repository::new();
    let _ = repository.commit("Add a", &[("a.rs", "1\n")]);
    let _ = repository.commit("Add b", &[("b.rs", "1\n")]);
    let _ = repository.commit("Add c", &[("c.rs", "1\n")]);
    let request = NumbersRequest {
        limit: 2,
        ..NumbersRequest::up_to(now())
    };
    let numbers = numbers_of(&repository, &request);
    assert!(numbers.is_capped);
    assert_eq!(numbers.commits, 2);
    assert_eq!(files(&numbers), [("b.rs", 1, Some((1, 0))), ("c.rs", 1, Some((1, 0)))]);
    let all = NumbersRequest {
        limit: 3,
        ..NumbersRequest::up_to(now())
    };
    assert!(!numbers_of(&repository, &all).is_capped);
}

#[test]
fn insights_read_numbers__gives_the_numbers_as_they_come_and_none_once_cancelled() {
    let repository = Repository::new();
    crate::make_history(&repository, 3000, |number| format!("Commit {number}"));
    let _ = repository.git(&["reset", "--quiet", "--hard", "refs/heads/main"]);
    let mut given = Vec::new();
    let last = read_numbers(&git(&repository), &NumbersRequest::up_to(now()), &mut |numbers| {
        given.push(numbers.commits);
    })
    .unwrap();
    assert_eq!(last.commits, 3000);
    assert!(given.len() >= 2, "{given:?}");
    assert!(given.is_sorted() && given.iter().all(|commits| *commits <= 3000));
    let cancel = CancelToken::new();
    let git = git(&repository).with_cancel(cancel.clone());
    let mut given = 0;
    let ended = read_numbers(&git, &NumbersRequest::up_to(now()), &mut |_| {
        given += 1;
        cancel.cancel();
    });
    assert!(matches!(ended, Err(GitError::Cancelled { .. })), "{ended:?}");
    assert_eq!(given, 1);
}

#[test]
fn insights_read_numbers__with_no_commit_it_gives_zero_and_a_branch_is_counted_by_its_name() {
    let mut repository = Repository::new();
    let numbers = numbers(&repository);
    assert_eq!((numbers.commits, numbers.files_count), (0, 0));
    assert_eq!(numbers.weeks.len(), 1);
    let _ = repository.commit("Add a", &[("a.rs", "1\n")]);
    repository.branch("feature");
    repository.checkout("feature");
    let _ = repository.commit("Add b", &[("b.rs", "1\n")]);
    repository.checkout("main");
    let branch = NumbersRequest {
        revision: Some(String::from("refs/heads/feature")),
        ..NumbersRequest::up_to(now())
    };
    assert_eq!(numbers_of(&repository, &branch).commits, 2);
    assert_eq!(numbers_of(&repository, &NumbersRequest::up_to(now())).commits, 1);
}
