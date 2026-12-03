//! The words of the Insights page (`insights.page`).

use model::insights::{Lines, Numbers, Span, WeekBar, week_date};

use super::worktree_setup::thousands;

/// The name of the page in the trail.
pub const PAGE: &str = "Insights";
/// **Insights…** in the menu of the row of a repository.
pub const MENU_ENTRY: &str = "Insights\u{2026}";
/// **Insights** in Quick search, and in the context menu of a folder or a file of the Files page.
pub const COMMAND: &str = "Insights";
/// The branch counted when none was chosen.
pub const CHECKED_OUT: &str = "What is checked out";
/// What the button of the branch says under the pointer.
pub const BRANCH_TOOLTIP: &str = "Count the history of another branch";
/// **Whole repository** beside the path of a folder or a file.
pub const WHOLE_REPOSITORY: &str = "Whole repository";
/// What **Whole repository** says under the pointer.
pub const WHOLE_REPOSITORY_TOOLTIP: &str = "Count every file of the repository again";
/// **Refresh**.
pub const REFRESH: &str = "Refresh";
/// What **Refresh** says under the pointer.
pub const REFRESH_TOOLTIP: &str = "Read the history and count again";
/// Said before the numbers while git still prints.
pub const READING: &str = "Reading\u{2026}";
/// Said of a span with no commit.
pub const NO_COMMITS: &str = "No commits in this span.";
/// Said when the history of the span has more commits than are counted.
pub const CAPPED: &str = "Only the newest 100,000 commits of this span are counted.";
/// The title of the bars of the weeks.
pub const WEEKS: &str = "Commits by week";
/// The title of the list of the files.
pub const FILES: &str = "Files changed most often";
/// The title of the list of the people.
pub const PEOPLE: &str = "People";
/// Said in place of the lines of a file git takes as binary.
pub const BINARY: &str = "binary";
/// **Show file history** in the menu of a file.
pub const SHOW_FILE_HISTORY: &str = "Show file history";
/// **Insights of this file** in the menu of a file.
pub const OF_THIS_FILE: &str = "Insights of this file";
/// **Open file** in the menu of a file.
pub const OPEN_FILE: &str = "Open file";
/// **Show their commits** in the menu of a person.
pub const SHOW_COMMITS: &str = "Show their commits";
/// **Copy the email** in the menu of a person.
pub const COPY_EMAIL: &str = "Copy the email";

/// What the head says the numbers are of: **Insights of `<repository>`**.
#[must_use]
pub fn of(repository: &str) -> String {
    format!("Insights of {repository}")
}

/// A span, on its button.
#[must_use]
pub fn span(span: Span) -> &'static str {
    match span {
        Span::Days30 => "30 days",
        Span::Days90 => "90 days",
        Span::Year => "Year",
        Span::All => "All",
    }
}

/// What the button of a span says under the pointer.
#[must_use]
pub fn span_tooltip(span: Span) -> &'static str {
    match span {
        Span::Days30 => "Count the commits of the last 30 days",
        Span::Days90 => "Count the commits of the last 90 days",
        Span::Year => "Count the commits of the last 365 days",
        Span::All => "Count the commits of the whole history",
    }
}

/// A count with its noun: **1 commit**, **1,234 commits**.
fn counted(count: usize, one: &str, many: &str) -> String {
    format!("{} {}", thousands(count), if count == 1 { one } else { many })
}

/// A count of lines with a comma between thousands.
fn lines_count(count: u64) -> String {
    thousands(usize::try_from(count).unwrap_or(usize::MAX))
}

/// The lines added and removed: **+1,234 −56**.
#[must_use]
pub fn lines(lines: Lines) -> String {
    format!("+{} \u{2212}{}", lines_count(lines.added), lines_count(lines.removed))
}

/// The commits of a row: **12 commits**.
#[must_use]
pub fn commits(count: u32) -> String {
    counted(usize::try_from(count).unwrap_or(usize::MAX), "commit", "commits")
}

/// The line under the head: **1,234 commits by 12 people · 321 files · +45,678 −23,456**.
#[must_use]
pub fn summary(numbers: &Numbers) -> String {
    format!(
        "{} by {} \u{b7} {} \u{b7} {}",
        counted(numbers.commits, "commit", "commits"),
        counted(numbers.people_count, "person", "people"),
        counted(numbers.files_count, "file", "files"),
        lines(numbers.lines)
    )
}

/// Said above the files when there are more than those listed: **The 100 files changed most often of 2,345**.
#[must_use]
pub fn files_listed(listed: usize, all: usize) -> String {
    format!("The {listed} files changed most often of {}", thousands(all))
}

/// Said above the people when there are more than those listed: **The 100 people with most commits of 2,345**.
#[must_use]
pub fn people_listed(listed: usize, all: usize) -> String {
    format!("The {listed} people with most commits of {}", thousands(all))
}

/// What the pointer on a bar says: **Week of 2026-11-23: 14 commits**, or **3 weeks from 2026-11-02: 40 commits**.
#[must_use]
pub fn week(bar: &WeekBar) -> String {
    let date = week_date(bar.start);
    let commits = commits(bar.commits);
    if bar.weeks == 1 {
        format!("Week of {date}: {commits}")
    } else {
        format!("{} weeks from {date}: {commits}", bar.weeks)
    }
}

#[cfg(test)]
mod tests {
    use model::Timestamp;
    use model::insights::{Lines, Numbers, WeekBar};

    use super::{commits, files_listed, lines, summary, week};

    #[test]
    fn the_numbers_are_said_with_commas_and_their_nouns() {
        let numbers = Numbers {
            commits: 1234,
            lines: Lines {
                added: 45_678,
                removed: 23_456,
            },
            files_count: 321,
            people_count: 1,
            ..Numbers::default()
        };
        assert_eq!(
            summary(&numbers),
            "1,234 commits by 1 person \u{b7} 321 files \u{b7} +45,678 \u{2212}23,456"
        );
        assert_eq!(commits(1), "1 commit");
        assert_eq!(lines(Lines { added: 3, removed: 0 }), "+3 \u{2212}0");
        assert_eq!(files_listed(100, 2345), "The 100 files changed most often of 2,345");
    }

    #[test]
    fn a_bar_says_its_week_or_how_many_weeks_it_is() {
        let monday = Timestamp(1_795_392_000);
        let one = WeekBar {
            start: monday,
            weeks: 1,
            commits: 14,
        };
        assert_eq!(week(&one), "Week of 2026-11-23: 14 commits");
        let three = WeekBar {
            start: monday,
            weeks: 3,
            commits: 1,
        };
        assert_eq!(week(&three), "3 weeks from 2026-11-23: 1 commit");
    }
}
