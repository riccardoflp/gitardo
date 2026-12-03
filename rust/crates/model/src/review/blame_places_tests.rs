#![allow(non_snake_case, reason = "tests are named <feature>__<what they check>")]

use super::{
    BlamePlaces, BlamePlacesInput, LineSpot, OperationCommits, Paired, ShownSide, Version, Versions, blame_places,
    column_spots, proposed_spot, row_spots,
};
use crate::CommitId;
use crate::review::file::{ConflictStretch, ReviewConflict, Which};
use crate::review::lines::Origin;
use crate::review::side_diff::SideRow;
use crate::state::Operation;

/// Lines, owned.
fn owned(lines: &[&str]) -> Vec<String> {
    lines.iter().map(|line| (*line).to_owned()).collect()
}

/// A conflict at lines 12 to 16 of its file, `mine 1` and `mine 2` against `theirs`, between a line both sides keep
/// above and one below; with the stretch of the rules, which starts at line 40 of the current version, at line 31 of
/// the incoming one and at line 21 of the base, or without it.
fn conflict(has_stretch: bool) -> ReviewConflict {
    ReviewConflict {
        index: 0,
        fingerprint: String::from("0123456789abcdef"),
        line: 12,
        span: 11..16,
        current: owned(&["mine 1", "mine 2"]),
        base: None,
        incoming: owned(&["theirs"]),
        rule: None,
        stretch: has_stretch.then(|| ConflictStretch {
            file_lines: 10..17,
            base_start: 20,
            current_start: Some(39),
            incoming_start: Some(30),
            base: owned(&["keep", "old", "below"]),
            current: owned(&["keep", "mine 1", "mine 2", "below"]),
            incoming: owned(&["keep", "theirs", "below"]),
        }),
    }
}

/// A hash of one digit repeated.
fn hash(digit: char) -> CommitId {
    CommitId::parse(&digit.to_string().repeat(40)).unwrap()
}

/// The commits of an operation whose commit brought in has one parent, and of a merge with one merge base.
fn commits(operation: Option<Operation>) -> OperationCommits {
    OperationCommits {
        operation,
        merge_bases: vec![hash('b')],
        brought_in_parents: 1,
    }
}

/// The places of a conflict, the versions git kept having nothing to look into.
fn places(commits: &OperationCommits, conflict: &ReviewConflict) -> BlamePlaces {
    blame_places(&BlamePlacesInput {
        commits,
        conflict,
        versions: Versions {
            base: &[],
            current: &[],
            incoming: &[],
        },
    })
}

/// The commit of each version: the current side, the incoming side and the base.
fn revisions(commits: &OperationCommits) -> [Option<String>; 3] {
    let found = places(commits, &conflict(true));
    [found.current, found.incoming, found.base].map(|place| place.map(|place| place.revision))
}

/// A spot.
fn spot(version: Version, index: usize) -> LineSpot {
    LineSpot { version, index }
}

#[test]
fn review_blame_places__the_second_line_of_the_current_side_is_one_line_after_where_the_stretch_starts() {
    let found = places(&commits(Some(Operation::Merge)), &conflict(true));
    assert_eq!(found.line(spot(Version::Current, 0)), Some(("HEAD", 40)));
    assert_eq!(found.line(spot(Version::Current, 1)), Some(("HEAD", 41)));
    assert_eq!(
        found.line(spot(Version::Current, 4)),
        None,
        "the stretch has four lines"
    );
    assert_eq!(found.current.as_ref().map(super::BlamePlace::last_line), Some(43));
}

#[test]
fn review_blame_places__a_line_proposed_is_where_it_comes_from_and_a_new_line_nowhere() {
    let conflict = conflict(true);
    let found = places(&commits(Some(Operation::Merge)), &conflict);
    // The proposal of the rules takes the place of the whole stretch, from line 10 of the file.
    let line = |text, origin, from_current, to_incoming| {
        let paired = Paired {
            text,
            origin,
            from_current,
            to_incoming,
        };
        proposed_spot(&conflict, &paired, 10).and_then(|spot| found.line(spot))
    };
    assert_eq!(
        line("theirs", Origin::Incoming, None, Some(1)),
        Some(("MERGE_HEAD", 32))
    );
    assert_eq!(line("keep", Origin::Both, Some(0), Some(0)), Some(("HEAD", 40)));
    assert_eq!(line("mine 2", Origin::Current, Some(2), None), Some(("HEAD", 42)));
    let base = hash('b');
    assert_eq!(line("  old", Origin::Base, None, None), Some((base.as_str(), 22)));
    assert_eq!(line("written()", Origin::New, None, None), None);
    assert_eq!(line("", Origin::Blank, None, None), None);
    // A line of a side that is not paired in order is the one line of that side with its text.
    assert_eq!(line("mine 1", Origin::Current, None, None), Some(("HEAD", 41)));
    assert_eq!(line("keep", Origin::Incoming, None, None), Some(("MERGE_HEAD", 31)));
    // A proposal of the AI takes the place of the markers alone, from line 11: its first line of the current side
    // is the first between the markers.
    let between = Paired {
        text: "mine 1",
        origin: Origin::Current,
        from_current: Some(0),
        to_incoming: None,
    };
    let spot = proposed_spot(&conflict, &between, 11).unwrap();
    assert_eq!(found.line(spot), Some(("HEAD", 41)));
}

#[test]
fn review_blame_places__a_line_a_side_took_out_is_in_the_merge_base_when_there_is_one_alone() {
    let rows = [
        SideRow::Same {
            number: 11,
            text: String::from("keep"),
        },
        SideRow::Removed {
            text: String::from("old"),
            words: Vec::new(),
        },
        SideRow::Added {
            text: String::from("mine 1"),
            words: Vec::new(),
        },
        SideRow::Added {
            text: String::from("mine 2"),
            words: Vec::new(),
        },
        SideRow::Same {
            number: 14,
            text: String::from("below"),
        },
    ];
    let spots = row_spots(Which::Current, &rows);
    assert_eq!(
        spots,
        [
            spot(Version::Current, 0),
            spot(Version::Base, 1),
            spot(Version::Current, 1),
            spot(Version::Current, 2),
            spot(Version::Current, 3),
        ]
    );
    let found = places(&commits(Some(Operation::Merge)), &conflict(true));
    let base = hash('b');
    assert_eq!(found.line(spots[1]), Some((base.as_str(), 22)));
    let two_bases = OperationCommits {
        merge_bases: vec![hash('b'), hash('c')],
        ..commits(Some(Operation::Merge))
    };
    let found = places(&two_bases, &conflict(true));
    assert_eq!(found.line(spots[1]), None);
    assert_eq!(
        found.line(spots[2]),
        Some(("HEAD", 41)),
        "the sides are blamed all the same"
    );
}

#[test]
fn review_blame_places__in_a_revert_the_incoming_side_is_before_the_commit_reverted_and_the_base_is_it() {
    assert_eq!(
        revisions(&commits(Some(Operation::Revert))),
        [Some("HEAD"), Some("REVERT_HEAD^"), Some("REVERT_HEAD")].map(|name| name.map(str::to_owned))
    );
}

#[test]
fn review_blame_places__each_operation_names_the_commit_of_each_version() {
    let named = |names: [Option<&str>; 3]| names.map(|name| name.map(str::to_owned));
    let base = hash('b');
    let cases = [
        (
            Operation::Merge,
            [Some("HEAD"), Some("MERGE_HEAD"), Some(base.as_str())],
        ),
        (
            Operation::Rebase,
            [Some("HEAD"), Some("REBASE_HEAD"), Some("REBASE_HEAD^")],
        ),
        (
            Operation::CherryPick,
            [Some("HEAD"), Some("CHERRY_PICK_HEAD"), Some("CHERRY_PICK_HEAD^")],
        ),
        (Operation::Patch, [Some("HEAD"), None, None]),
    ];
    for (operation, expected) in cases {
        assert_eq!(revisions(&commits(Some(operation))), named(expected), "{operation:?}");
    }
    // A commit picked or reverted that is a merge has no one parent to name.
    let merge = |operation| OperationCommits {
        brought_in_parents: 2,
        ..commits(Some(operation))
    };
    assert_eq!(
        revisions(&merge(Operation::CherryPick)),
        named([Some("HEAD"), Some("CHERRY_PICK_HEAD"), None])
    );
    assert_eq!(
        revisions(&merge(Operation::Revert)),
        named([Some("HEAD"), None, Some("REVERT_HEAD")])
    );
}

#[test]
fn review_blame_places__after_a_stash_applied_only_the_current_side_has_a_place() {
    let found = places(&commits(None), &conflict(true));
    assert_eq!(found.line(spot(Version::Current, 1)), Some(("HEAD", 41)));
    assert_eq!(found.incoming, None);
    assert_eq!(found.base, None);
    assert_eq!(found.line(spot(Version::Incoming, 1)), None);
}

#[test]
fn review_blame_places__without_a_stretch_lines_that_are_in_the_version_twice_have_no_place() {
    let mut conflict = conflict(false);
    conflict.base = Some(owned(&["old"]));
    let commits = commits(Some(Operation::Merge));
    let found = |current: &[&str], incoming: &[&str], base: &[&str]| {
        blame_places(&BlamePlacesInput {
            commits: &commits,
            conflict: &conflict,
            versions: Versions {
                base,
                current,
                incoming,
            },
        })
    };
    let once = found(
        &["a", "mine 1", "mine 2", "z"],
        &["a", "b", "theirs"],
        &["old", "a", "old"],
    );
    assert_eq!(once.line(spot(Version::Current, 0)), Some(("HEAD", 2)));
    assert_eq!(once.line(spot(Version::Current, 1)), Some(("HEAD", 3)));
    assert_eq!(once.line(spot(Version::Incoming, 0)), Some(("MERGE_HEAD", 3)));
    assert_eq!(once.base, None, "the base git wrote is in its version twice");
    let twice = found(
        &["mine 1", "mine 2", "x", "mine 1", "mine 2"],
        &["none of it"],
        &["old"],
    );
    assert_eq!(twice.current, None);
    assert_eq!(twice.incoming, None, "the lines are not in the version");
    let base = hash('b');
    assert_eq!(twice.line(spot(Version::Base, 0)), Some((base.as_str(), 1)));
}

#[test]
fn review_blame_places__a_stretch_a_version_does_not_have_leaves_the_lines_between_the_markers_to_be_looked_for() {
    let mut conflict = conflict(true);
    if let Some(stretch) = conflict.stretch.as_mut() {
        stretch.current_start = None;
    }
    let found = blame_places(&BlamePlacesInput {
        commits: &commits(Some(Operation::Merge)),
        conflict: &conflict,
        versions: Versions {
            base: &[],
            current: &["renamed", "mine 1", "mine 2"],
            incoming: &[],
        },
    });
    // Of the four lines of the stretch, the second and the third are between the markers.
    assert_eq!(found.line(spot(Version::Current, 0)), None);
    assert_eq!(found.line(spot(Version::Current, 1)), Some(("HEAD", 2)));
    assert_eq!(found.line(spot(Version::Current, 2)), Some(("HEAD", 3)));
    assert_eq!(found.line(spot(Version::Current, 3)), None);
}

#[test]
fn review_blame_places__a_line_of_a_column_outside_the_lines_of_the_side_has_no_place() {
    let shown = ShownSide {
        first_file_line: 11,
        count: 4,
    };
    // With the stretch, the column starts at its second line, and the stretch has four.
    assert_eq!(
        column_spots(&conflict(true), Which::Current, shown),
        [
            Some(spot(Version::Current, 1)),
            Some(spot(Version::Current, 2)),
            Some(spot(Version::Current, 3)),
            None
        ]
    );
    // Without it, only the lines between the markers are lines of the side.
    let before_the_markers = ShownSide {
        first_file_line: 10,
        count: 4,
    };
    assert_eq!(
        column_spots(&conflict(false), Which::Incoming, before_the_markers),
        [None, Some(spot(Version::Incoming, 0)), None, None]
    );
}
