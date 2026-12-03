//! The numbers a page shows, from what was counted: the totals, the files changed most often, the people, and the
//! bars of the weeks.

use std::cmp::Ordering;

use super::{Counted, LISTED, Lines, WeekBar, WeekRange, week_bars};

/// The numbers of one file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileNumbers {
    /// Its path, the newest it had.
    pub path: String,
    /// The commits that changed it.
    pub commits: u32,
    /// The lines they added and removed; none for a file binary in every one of them.
    pub lines: Option<Lines>,
}

/// The numbers of one person.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PersonNumbers {
    /// Their name, as `.mailmap` gives it.
    pub name: String,
    /// The email of their newest commit.
    pub email: String,
    /// The commits they made.
    pub commits: u32,
    /// The lines those added and removed.
    pub lines: Lines,
}

/// What the numbers are made for, beside what was counted.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct NumbersShape {
    /// The weeks the bars go over.
    pub range: WeekRange,
    /// Whether the history has more commits than were counted.
    pub is_capped: bool,
}

/// The numbers of a history over a span.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Numbers {
    /// The commits.
    pub commits: usize,
    /// The lines they added and removed.
    pub lines: Lines,
    /// How many files they changed.
    pub files_count: usize,
    /// How many people made them.
    pub people_count: usize,
    /// The files changed most often, the first of them.
    pub files: Vec<FileNumbers>,
    /// The people, the first of them, by their commits.
    pub people: Vec<PersonNumbers>,
    /// The commits of each week, oldest first.
    pub weeks: Vec<WeekBar>,
    /// Whether the history has more commits than were counted, so that these are the numbers of the newest ones.
    pub is_capped: bool,
}

/// What a row is listed by: its commits, then its lines, most first, then its name.
type Rank<'a> = (u32, u64, &'a str);

/// How two rows are listed.
fn listed_before(one: &Rank<'_>, other: &Rank<'_>) -> Ordering {
    other
        .0
        .cmp(&one.0)
        .then(other.1.cmp(&one.1))
        .then_with(|| one.2.cmp(other.2))
}

/// The first rows of a list, in the order they are listed, found without sorting the rest.
fn first(mut ranks: Vec<Rank<'_>>) -> Vec<Rank<'_>> {
    if ranks.len() > LISTED {
        let _ = ranks.select_nth_unstable_by(LISTED, listed_before);
        ranks.truncate(LISTED);
    }
    ranks.sort_unstable_by(listed_before);
    ranks
}

impl Counted {
    /// The numbers of what was counted: the totals, the first 100 files by the commits that changed them, the first
    /// 100 people by their commits, and the weeks as bars.
    #[must_use]
    pub fn numbers(&self, shape: &NumbersShape) -> Numbers {
        let files = self
            .files
            .iter()
            .map(|(path, file)| (file.commits, file.lines.changed(), path.as_str()))
            .collect();
        let people = self
            .people
            .iter()
            .map(|(name, person)| (person.commits, person.lines.changed(), name.as_str()))
            .collect();
        Numbers {
            commits: self.commits,
            lines: self.lines,
            files_count: self.files.len(),
            people_count: self.people.len(),
            files: first(files).into_iter().filter_map(|rank| self.file(rank.2)).collect(),
            people: first(people)
                .into_iter()
                .filter_map(|rank| self.person(rank.2))
                .collect(),
            weeks: week_bars(&self.weeks, &shape.range),
            is_capped: shape.is_capped,
        }
    }

    /// The numbers of a file counted.
    fn file(&self, path: &str) -> Option<FileNumbers> {
        let file = self.files.get(path)?;
        Some(FileNumbers {
            path: path.to_owned(),
            commits: file.commits,
            lines: file.has_lines.then_some(file.lines),
        })
    }

    /// The numbers of a person counted.
    fn person(&self, name: &str) -> Option<PersonNumbers> {
        let person = self.people.get(name)?;
        Some(PersonNumbers {
            name: name.to_owned(),
            email: person.email.clone(),
            commits: person.commits,
            lines: person.lines,
        })
    }
}
