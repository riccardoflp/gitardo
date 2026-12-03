//! `review.read-sides-blame` against throwaway repositories stopped on a conflict: the commit that last changed each
//! line between the markers of each side.

use git::read::blame::Whitespace;
use git::read::merge_view::{MergeSidesRequest, read_sides};
use git::read::review::{SidesBlame, SidesBlameRequest, read_operation_commits, read_sides_blame};
use model::review::{BlamePlaces, BlamePlacesInput, ReviewConflict, Versions, blame_places};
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

/// The conflict git marked from the second line of `one.txt`, with the lines of each side between its markers.
fn conflict(current: &[&str], incoming: &[&str]) -> ReviewConflict {
    let owned = |lines: &[&str]| lines.iter().map(|line| (*line).to_owned()).collect();
    ReviewConflict {
        index: 0,
        fingerprint: String::new(),
        line: 2,
        span: 1..current.len() + incoming.len() + 4,
        current: owned(current),
        base: None,
        incoming: owned(incoming),
        rule: None,
        stretch: None,
    }
}

/// Where the lines of a conflict of `one.txt` are in the commits, as the review finds them.
fn places(repository: &Repository, conflict: &ReviewConflict) -> BlamePlaces {
    let git = git(repository);
    let request = MergeSidesRequest {
        file: String::from("one.txt"),
        unsaved: None,
    };
    let sides = read_sides(&git, &request).unwrap();
    let commits = read_operation_commits(&git, sides.operation).unwrap();
    let texts = [&sides.base, &sides.current, &sides.incoming].map(|bytes| String::from_utf8_lossy(bytes));
    let [base, current, incoming] = texts.each_ref().map(|text| text.lines().collect::<Vec<&str>>());
    blame_places(&BlamePlacesInput {
        commits: &commits,
        conflict,
        versions: Versions {
            base: &base,
            current: &current,
            incoming: &incoming,
        },
    })
}

/// The commits of the lines of the two sides of a conflict of `one.txt`.
fn blame(repository: &Repository, conflict: &ReviewConflict, places: &BlamePlaces) -> SidesBlame {
    let request = SidesBlameRequest {
        path: "one.txt",
        conflict,
        places,
        whitespace: Whitespace::Counted,
    };
    read_sides_blame(&git(repository), &request).unwrap()
}

/// The summary of the commit of each line, or none.
fn summaries(lines: &[Option<std::sync::Arc<model::blame::BlameCommit>>]) -> Vec<Option<&str>> {
    lines
        .iter()
        .map(|commit| commit.as_ref().map(|commit| commit.summary.as_str()))
        .collect()
}

#[test]
fn review_read_sides_blame__gives_each_line_of_each_side_of_a_merge_its_commit() {
    let repository = two_branches();
    let _stopped = repository
        .command("git")
        .args(["merge", "--no-ff", "--no-edit", "feature"])
        .output()
        .unwrap();
    let conflict = conflict(&["B", "c"], &["b", "C"]);
    let places = places(&repository, &conflict);
    let blamed = blame(&repository, &conflict, &places);
    assert_eq!(
        summaries(&blamed.current),
        [Some("Fix the parser"), Some("Add the files")]
    );
    assert_eq!(
        summaries(&blamed.incoming),
        [Some("Add the files"), Some("Draw the map")]
    );
    let merged = repository.git(&["rev-parse", "MERGE_HEAD"]);
    assert_eq!(
        blamed.incoming[1].as_ref().map(|commit| commit.id.as_str()),
        Some(merged.trim())
    );
}

#[test]
fn review_read_sides_blame__gives_no_commit_to_the_incoming_side_of_a_stash_applied() {
    let mut repository = two_branches();
    write(&repository, "one.txt", "a\nB2\nc\nd\n");
    let _ = repository.git(&["stash", "push", "--quiet"]);
    let _ = repository.commit("Change it again", &[("one.txt", "a\nB3\nc\nd\n")]);
    let _stopped = repository.command("git").args(["stash", "pop"]).output().unwrap();
    let conflict = conflict(&["B3"], &["B2"]);
    let places = places(&repository, &conflict);
    let blamed = blame(&repository, &conflict, &places);
    assert_eq!(summaries(&blamed.current), [Some("Change it again")]);
    assert_eq!(summaries(&blamed.incoming), [None]);
}

#[test]
fn review_read_sides_blame__gives_no_commit_and_runs_no_blame_for_a_conflict_with_no_place() {
    // A folder that is no repository: nothing of git is needed for sides that have no place.
    let folder = std::env::temp_dir();
    let conflict = conflict(&["B", "c"], &["b"]);
    let request = SidesBlameRequest {
        path: "one.txt",
        conflict: &conflict,
        places: &BlamePlaces::default(),
        whitespace: Whitespace::Counted,
    };
    let blamed = read_sides_blame(&git::Git::new(&folder), &request).unwrap();
    assert_eq!(blamed.current, [None, None]);
    assert_eq!(blamed.incoming, [None]);
}
