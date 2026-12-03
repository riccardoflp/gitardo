//! The numbers counted from plain commits, and the weeks as bars.

#![allow(non_snake_case, reason = "tests are named <feature>__<what they check>")]

use std::collections::BTreeMap;

use super::{
    CommitChanges, Counted, FileChange, Lines, Numbers, NumbersShape, Span, WeekRange, count, week_bars, week_date,
    week_start,
};
use crate::Timestamp;

/// The seconds of a day.
const DAY: i64 = 86_400;
/// Monday 23 November 2026 at 00:00 UTC.
const MONDAY: i64 = 1_795_392_000;

/// A change of some lines of a file.
fn change(path: &str, added: u64, removed: u64) -> FileChange {
    FileChange {
        path: path.to_owned(),
        earlier: None,
        lines: Some(Lines { added, removed }),
    }
}

/// A commit of someone at a moment.
fn commit(name: &str, time: i64, files: Vec<FileChange>) -> CommitChanges {
    CommitChanges {
        time: Timestamp(time),
        name: name.to_owned(),
        email: format!("{}@example.com", name.to_lowercase()),
        files,
    }
}

/// The numbers of some commits, newest first, over the whole history up to the Wednesday of the week of [`MONDAY`].
fn numbers(commits: &[CommitChanges]) -> Numbers {
    let mut counted = Counted::default();
    count(&mut counted, commits);
    counted.numbers(&shape())
}

/// The whole history, up to the Wednesday of the week of [`MONDAY`].
fn shape() -> NumbersShape {
    NumbersShape {
        range: WeekRange {
            since: None,
            now: Timestamp(MONDAY + 2 * DAY),
        },
        is_capped: false,
    }
}

/// The paths of the files listed, with their commits.
fn files(numbers: &Numbers) -> Vec<(&str, u32)> {
    numbers
        .files
        .iter()
        .map(|file| (file.path.as_str(), file.commits))
        .collect()
}

#[test]
fn insights_count__files_by_the_commits_that_changed_them_and_people_by_their_commits() {
    let numbers = numbers(&[
        commit("Bob", MONDAY + 3, vec![change("a.rs", 1, 1), change("b.rs", 4, 0)]),
        commit("Ada", MONDAY + 2, vec![change("a.rs", 2, 0)]),
        commit("Ada", MONDAY + 1, vec![change("a.rs", 3, 1)]),
    ]);
    assert_eq!((numbers.commits, numbers.files_count, numbers.people_count), (3, 2, 2));
    assert_eq!(numbers.lines, Lines { added: 10, removed: 2 });
    assert_eq!(files(&numbers), [("a.rs", 3), ("b.rs", 1)]);
    let lines: Vec<Option<Lines>> = numbers.files.iter().map(|file| file.lines).collect();
    assert_eq!(
        lines,
        [
            Some(Lines { added: 6, removed: 2 }),
            Some(Lines { added: 4, removed: 0 })
        ]
    );
    let people: Vec<(&str, u32, Lines)> = numbers
        .people
        .iter()
        .map(|person| (person.name.as_str(), person.commits, person.lines))
        .collect();
    assert_eq!(
        people,
        [
            ("Ada", 2, Lines { added: 5, removed: 1 }),
            ("Bob", 1, Lines { added: 5, removed: 1 })
        ]
    );
}

#[test]
fn insights_count__files_with_the_same_commits_are_listed_by_lines_changed_then_by_path() {
    let numbers = numbers(&[commit(
        "Ada",
        MONDAY,
        vec![
            change("b.rs", 1, 0),
            change("c.rs", 5, 2),
            change("a.rs", 1, 0),
            change("d.rs", 7, 0),
        ],
    )]);
    assert_eq!(files(&numbers), [("c.rs", 1), ("d.rs", 1), ("a.rs", 1), ("b.rs", 1)]);
}

#[test]
fn insights_count__a_rename_puts_the_older_changes_of_the_old_name_under_the_new_one() {
    let renamed = FileChange {
        path: String::from("new.rs"),
        earlier: Some(String::from("old.rs")),
        lines: Some(Lines { added: 1, removed: 1 }),
    };
    let moved_before = FileChange {
        path: String::from("old.rs"),
        earlier: Some(String::from("first.rs")),
        lines: Some(Lines { added: 0, removed: 0 }),
    };
    let numbers = numbers(&[
        commit("Ada", MONDAY + 5, vec![change("new.rs", 2, 0)]),
        commit("Ada", MONDAY + 4, vec![renamed]),
        commit("Ada", MONDAY + 3, vec![change("old.rs", 3, 0)]),
        commit("Ada", MONDAY + 2, vec![moved_before]),
        commit("Ada", MONDAY + 1, vec![change("first.rs", 4, 0)]),
    ]);
    assert_eq!(files(&numbers), [("new.rs", 5)]);
    assert_eq!(
        numbers.files.first().unwrap().lines,
        Some(Lines { added: 10, removed: 1 })
    );
}

#[test]
fn insights_count__a_newer_file_of_the_old_name_stays_where_it_is() {
    let renamed = FileChange {
        path: String::from("new.rs"),
        earlier: Some(String::from("old.rs")),
        lines: Some(Lines::default()),
    };
    let numbers = numbers(&[
        commit("Ada", MONDAY + 3, vec![change("old.rs", 9, 0)]),
        commit("Ada", MONDAY + 2, vec![renamed]),
        commit("Ada", MONDAY + 1, vec![change("old.rs", 1, 0)]),
    ]);
    assert_eq!(files(&numbers), [("new.rs", 2), ("old.rs", 1)]);
}

#[test]
fn insights_count__a_file_binary_in_every_commit_has_no_lines_and_one_once_text_has_those() {
    let binary = |path: &str| FileChange {
        path: path.to_owned(),
        earlier: None,
        lines: None,
    };
    let numbers = numbers(&[
        commit("Ada", MONDAY + 2, vec![binary("logo.png"), binary("data.bin")]),
        commit("Ada", MONDAY + 1, vec![binary("logo.png"), change("data.bin", 3, 0)]),
    ]);
    let lines: Vec<(&str, Option<Lines>)> = numbers
        .files
        .iter()
        .map(|file| (file.path.as_str(), file.lines))
        .collect();
    assert_eq!(
        lines,
        [("data.bin", Some(Lines { added: 3, removed: 0 })), ("logo.png", None)]
    );
    assert_eq!(numbers.lines, Lines { added: 3, removed: 0 });
}

#[test]
fn insights_count__two_emails_under_one_name_are_one_person_with_the_email_of_the_newest_commit() {
    let mut newest = commit("Ada", MONDAY + 2, Vec::new());
    newest.email = String::from("ada@new.example");
    let mut oldest = commit("Ada", MONDAY + 1, Vec::new());
    oldest.email = String::from("ada@old.example");
    let numbers = numbers(&[newest, oldest]);
    assert_eq!(numbers.people_count, 1);
    let ada = numbers.people.first().unwrap();
    assert_eq!((ada.email.as_str(), ada.commits), ("ada@new.example", 2));
}

#[test]
fn insights_count__with_150_files_the_numbers_list_100_and_say_150() {
    let changes: Vec<FileChange> = (0..150)
        .map(|number| change(&format!("file-{number:03}.rs"), number, 0))
        .collect();
    let numbers = numbers(&[commit("Ada", MONDAY, changes)]);
    assert_eq!((numbers.files.len(), numbers.files_count), (100, 150));
    assert_eq!(numbers.files.first().unwrap().path, "file-149.rs");
    assert_eq!(numbers.files.last().unwrap().path, "file-050.rs");
}

#[test]
fn insights_count__counting_in_two_halves_gives_the_same_numbers_as_counting_at_once() {
    let renamed = FileChange {
        path: String::from("b.rs"),
        earlier: Some(String::from("a.rs")),
        lines: Some(Lines { added: 1, removed: 0 }),
    };
    let commits = [
        commit("Bob", MONDAY + 8 * DAY, vec![change("b.rs", 1, 1)]),
        commit("Ada", MONDAY + 3, vec![renamed]),
        commit("Ada", MONDAY + 2, vec![change("a.rs", 2, 0)]),
        commit("Bob", MONDAY - DAY, Vec::new()),
    ];
    let (first, second) = commits.split_at(2);
    let mut counted = Counted::default();
    count(&mut counted, first);
    count(&mut counted, second);
    assert_eq!(counted.commits(), 4);
    assert_eq!(counted.numbers(&shape()), numbers(&commits));
}

/// The bars of some weeks, as their start, their weeks and their commits.
fn bars(weeks: &[(i64, u32)], since: Option<i64>, now: i64) -> Vec<(i64, u32, u32)> {
    let weeks: BTreeMap<i64, u32> = weeks.iter().copied().collect();
    let range = WeekRange {
        since: since.map(Timestamp),
        now: Timestamp(now),
    };
    week_bars(&weeks, &range)
        .into_iter()
        .map(|bar| (bar.start.0, bar.weeks, bar.commits))
        .collect()
}

#[test]
fn insights_week_bars__a_sunday_and_the_monday_after_are_in_two_bars() {
    let sunday = MONDAY - 1;
    assert_eq!(week_start(Timestamp(sunday)), Timestamp(MONDAY - 7 * DAY));
    assert_eq!(week_start(Timestamp(MONDAY)), Timestamp(MONDAY));
    assert_eq!(week_start(Timestamp(MONDAY + 6 * DAY + 5)), Timestamp(MONDAY));
    assert_eq!(week_date(Timestamp(MONDAY)), "2026-11-23");
    let numbers = numbers(&[commit("Ada", MONDAY, Vec::new()), commit("Ada", sunday, Vec::new())]);
    let weeks: Vec<(i64, u32)> = numbers.weeks.iter().map(|bar| (bar.start.0, bar.commits)).collect();
    assert_eq!(weeks, [(MONDAY - 7 * DAY, 1), (MONDAY, 1)]);
}

#[test]
fn insights_week_bars__a_span_of_30_days_ending_on_a_wednesday_gives_5_bars_with_zeros() {
    let now = Timestamp(MONDAY + 2 * DAY + 3600);
    let since = Span::Days30.since(now).unwrap();
    let got = bars(&[(MONDAY - 14 * DAY, 3)], Some(since.0), now.0);
    let starts = [28, 21, 14, 7, 0].map(|days| MONDAY - days * DAY);
    assert_eq!(
        got,
        [
            (starts[0], 1, 0),
            (starts[1], 1, 0),
            (starts[2], 1, 3),
            (starts[3], 1, 0),
            (starts[4], 1, 0)
        ]
    );
}

#[test]
fn insights_week_bars__300_weeks_give_100_bars_of_3_weeks_with_the_sum_of_their_weeks() {
    let first = MONDAY - 299 * 7 * DAY;
    let weeks: Vec<(i64, u32)> = (0..300).map(|week| (first + week * 7 * DAY, 1)).collect();
    let got = bars(&weeks, None, MONDAY);
    assert_eq!(got.len(), 100);
    assert!(got.iter().all(|bar| bar.1 == 3 && bar.2 == 3));
    assert_eq!(got.first().unwrap().0, first);
    assert_eq!(got.last().unwrap().0, MONDAY - 2 * 7 * DAY);
}

#[test]
fn insights_week_bars__105_weeks_give_53_bars_the_newest_of_1_week() {
    let first = MONDAY - 104 * 7 * DAY;
    let got = bars(&[(first, 2), (MONDAY, 5)], None, MONDAY + DAY);
    assert_eq!(got.len(), 53);
    assert_eq!(got.first().unwrap(), &(first, 2, 2));
    assert_eq!(got.last().unwrap(), &(MONDAY, 1, 5));
}

#[test]
fn insights_week_bars__with_no_commit_and_the_whole_history_there_is_one_bar_at_zero() {
    assert_eq!(bars(&[], None, MONDAY + DAY), [(MONDAY, 1, 0)]);
}

#[test]
fn insights_week_bars__a_commit_after_now_is_in_the_newest_bar_and_one_before_the_span_in_the_oldest() {
    let got = bars(
        &[(MONDAY + 7 * DAY, 1), (MONDAY - 70 * DAY, 2)],
        Some(MONDAY - 7 * DAY),
        MONDAY,
    );
    assert_eq!(got, [(MONDAY - 7 * DAY, 1, 2), (MONDAY, 1, 1)]);
}

#[test]
fn the_spans_start_30_90_and_365_days_back_and_the_whole_history_nowhere() {
    let now = Timestamp(MONDAY);
    assert_eq!(Span::Days30.since(now), Some(Timestamp(MONDAY - 30 * DAY)));
    assert_eq!(Span::Days90.since(now), Some(Timestamp(MONDAY - 90 * DAY)));
    assert_eq!(Span::Year.since(now), Some(Timestamp(MONDAY - 365 * DAY)));
    assert_eq!(Span::All.since(now), None);
    assert_eq!(Span::default(), Span::Days90);
}
