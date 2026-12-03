//! The numbers of a history over a span of time (D103): what each commit changed, as `git log --numstat` says it,
//! added up into the files changed most often, the people with their commits and lines, and the commits of each week.

mod numbers;
#[cfg(test)]
mod tests;
mod weeks;

use std::collections::BTreeMap;

pub use numbers::{FileNumbers, Numbers, NumbersShape, PersonNumbers};
pub use weeks::{MOST_BARS, WeekBar, WeekRange, week_bars, week_date, week_start};

use crate::Timestamp;

/// How many commits one read counts at most: past them, the numbers are those of the newest ones.
pub const READ_LIMIT: usize = 100_000;

/// How many files, and how many people, the numbers list.
pub const LISTED: usize = 100;

/// The seconds of a day.
const DAY: i64 = 86_400;

/// How far back the numbers go.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub enum Span {
    /// The last 30 days.
    Days30,
    /// The last 90 days: what a page opened shows.
    #[default]
    Days90,
    /// The last 365 days.
    Year,
    /// The whole history.
    All,
}

impl Span {
    /// Every span, in the order the page offers them.
    pub const EVERY: [Span; 4] = [Span::Days30, Span::Days90, Span::Year, Span::All];

    /// The moment the span starts at, counted back from now; none for the whole history.
    #[must_use]
    pub fn since(self, now: Timestamp) -> Option<Timestamp> {
        let days = match self {
            Span::Days30 => 30,
            Span::Days90 => 90,
            Span::Year => 365,
            Span::All => return None,
        };
        Some(Timestamp(now.0.saturating_sub(days * DAY)))
    }
}

/// The lines some commits added to a file and removed from it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Lines {
    /// The lines added.
    pub added: u64,
    /// The lines removed.
    pub removed: u64,
}

impl Lines {
    /// The lines added and removed together.
    #[must_use]
    pub fn changed(self) -> u64 {
        self.added.saturating_add(self.removed)
    }

    /// These lines and some more.
    fn add(&mut self, more: Lines) {
        self.added = self.added.saturating_add(more.added);
        self.removed = self.removed.saturating_add(more.removed);
    }
}

/// What a commit did to one file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileChange {
    /// The path of the file after the commit, from the top of the repository.
    pub path: String,
    /// The path it had before, when git found it renamed by the commit.
    pub earlier: Option<String>,
    /// The lines added and removed; none for a file git takes as binary.
    pub lines: Option<Lines>,
}

/// What a commit changed, with who made it and when.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CommitChanges {
    /// When it was committed.
    pub time: Timestamp,
    /// The name of its author, as `.mailmap` gives it.
    pub name: String,
    /// The email of its author, as `.mailmap` gives it.
    pub email: String,
    /// The files it changed; none for a merge.
    pub files: Vec<FileChange>,
}

/// What was counted of one file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
struct FileCounted {
    /// The commits that changed it.
    commits: u32,
    /// The lines they added and removed.
    lines: Lines,
    /// Whether one of them changed it as text.
    has_lines: bool,
}

/// What was counted of one person.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
struct PersonCounted {
    /// The email of their newest commit.
    email: String,
    /// The commits they made.
    commits: u32,
    /// The lines those added and removed.
    lines: Lines,
}

/// What was counted so far of the commits of a read, newest first.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Counted {
    /// The commits.
    commits: usize,
    /// The lines they added and removed.
    lines: Lines,
    /// The files, by the newest path known of each.
    files: BTreeMap<String, FileCounted>,
    /// The paths files had before a rename, each with the path its changes are counted under.
    renamed: BTreeMap<String, String>,
    /// The people, by name.
    people: BTreeMap<String, PersonCounted>,
    /// The commits of each week, by the moment the week starts.
    weeks: BTreeMap<i64, u32>,
}

impl Counted {
    /// How many commits were counted.
    #[must_use]
    pub fn commits(&self) -> usize {
        self.commits
    }

    /// The path the changes of a path are counted under: itself, or what a newer commit renamed it to. A chain of
    /// renames is followed a few steps, which is as far as a history renames one file within a span.
    fn counted_under(&self, path: &str) -> String {
        let mut current = path;
        for _ in 0..8 {
            match self.renamed.get(current) {
                Some(newer) if newer != current => current = newer,
                _ => break,
            }
        }
        current.to_owned()
    }

    /// Adds what a commit did to one file.
    fn add_file(&mut self, change: &FileChange) {
        let path = self.counted_under(&change.path);
        if let Some(earlier) = change.earlier.as_ref().filter(|earlier| **earlier != path) {
            let _before = self.renamed.insert(earlier.clone(), path.clone());
        }
        let file = self.files.entry(path).or_default();
        file.commits = file.commits.saturating_add(1);
        if let Some(lines) = change.lines {
            file.lines.add(lines);
            file.has_lines = true;
        }
    }

    /// Adds a commit.
    fn add(&mut self, commit: &CommitChanges) {
        self.commits = self.commits.saturating_add(1);
        let mut lines = Lines::default();
        for change in &commit.files {
            lines.add(change.lines.unwrap_or_default());
            self.add_file(change);
        }
        self.lines.add(lines);
        let is_known = self.people.contains_key(&commit.name);
        let person = self.people.entry(commit.name.clone()).or_default();
        if !is_known {
            person.email.clone_from(&commit.email);
        }
        person.commits = person.commits.saturating_add(1);
        person.lines.add(lines);
        let week = self.weeks.entry(week_start(commit.time).0).or_default();
        *week = week.saturating_add(1);
    }
}

/// Adds what some commits changed, newest first, to what was counted of the commits before them: the totals, each
/// file under its newest path, each person under their name, and the week of each commit. Counting some commits and
/// then some more gives what counting them all at once gives.
///
/// Feature: insights.count
pub fn count(counted: &mut Counted, commits: &[CommitChanges]) {
    for commit in commits {
        counted.add(commit);
    }
}
