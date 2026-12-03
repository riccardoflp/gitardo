//! The read of the Insights tab, which version 1.24 adds for milestone M61 (`insights.read-numbers`, D103): the
//! numbers of a history over a span, counted by the engine from one `git log --numstat` as git prints it, sent as
//! they come in the notification `read/insights.numbers` and, the last ones, in the answer.

use model::insights::{FileNumbers, Lines, Numbers, PersonNumbers, Span, WeekBar};
use serde::{Deserialize, Serialize};

use crate::rpc::RequestId;

/// How far back the numbers go.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum InsightsSpanJson {
    /// The last 30 days.
    Days30,
    /// The last 90 days.
    #[default]
    Days90,
    /// The last 365 days.
    Year,
    /// The whole history.
    All,
}

impl From<InsightsSpanJson> for Span {
    fn from(span: InsightsSpanJson) -> Span {
        match span {
            InsightsSpanJson::Days30 => Span::Days30,
            InsightsSpanJson::Days90 => Span::Days90,
            InsightsSpanJson::Year => Span::Year,
            InsightsSpanJson::All => Span::All,
        }
    }
}

/// The parameters of `read/insights.read-numbers`, beside `repository`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InsightsParams {
    /// The branch whose history is counted, by its full name, `refs/heads/main`; null for what is checked out.
    #[serde(default)]
    pub revision: Option<String>,
    /// How far back, from the engine's clock.
    #[serde(default)]
    pub span: InsightsSpanJson,
    /// The folder or the file whose changes alone are counted, from the top of the repository with `/`; null for all
    /// of it.
    #[serde(default)]
    pub path: Option<String>,
}

/// The lines some commits added and removed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LinesJson {
    /// The lines added.
    pub added: u64,
    /// The lines removed.
    pub removed: u64,
}

impl From<Lines> for LinesJson {
    fn from(lines: Lines) -> LinesJson {
        LinesJson {
            added: lines.added,
            removed: lines.removed,
        }
    }
}

/// The numbers of one file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileNumbersJson {
    /// Its path, the newest it had, from the top of the repository with `/`.
    pub path: String,
    /// The commits that changed it.
    pub commits: u32,
    /// The lines they added and removed; null for a file binary in every one of them.
    pub lines: Option<LinesJson>,
}

impl From<&FileNumbers> for FileNumbersJson {
    fn from(file: &FileNumbers) -> FileNumbersJson {
        FileNumbersJson {
            path: file.path.clone(),
            commits: file.commits,
            lines: file.lines.map(LinesJson::from),
        }
    }
}

/// The numbers of one person.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PersonNumbersJson {
    /// Their name, as `.mailmap` gives it.
    pub name: String,
    /// The email of their newest commit.
    pub email: String,
    /// The commits they made.
    pub commits: u32,
    /// The lines those added and removed.
    pub lines: LinesJson,
}

impl From<&PersonNumbers> for PersonNumbersJson {
    fn from(person: &PersonNumbers) -> PersonNumbersJson {
        PersonNumbersJson {
            name: person.name.clone(),
            email: person.email.clone(),
            commits: person.commits,
            lines: person.lines.into(),
        }
    }
}

/// Some weeks in a row, as one bar.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WeekBarJson {
    /// The Monday it starts on, at 00:00 UTC, in seconds since 1970.
    pub start: i64,
    /// How many weeks it is.
    pub weeks: u32,
    /// The commits of those weeks.
    pub commits: u32,
}

impl From<&WeekBar> for WeekBarJson {
    fn from(bar: &WeekBar) -> WeekBarJson {
        WeekBarJson {
            start: bar.start.0,
            weeks: bar.weeks,
            commits: bar.commits,
        }
    }
}

/// The numbers of a history over a span: the answer of `read/insights.read-numbers`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NumbersJson {
    /// The commits.
    pub commits: usize,
    /// The lines they added and removed.
    pub lines: LinesJson,
    /// How many files they changed.
    pub files_count: usize,
    /// How many people made them.
    pub people_count: usize,
    /// The files changed most often, the first 100.
    pub files: Vec<FileNumbersJson>,
    /// The people with most commits, the first 100.
    pub people: Vec<PersonNumbersJson>,
    /// The commits of each week, oldest first, as at most 104 bars.
    pub weeks: Vec<WeekBarJson>,
    /// Whether the history has more commits than the 100,000 counted.
    pub is_capped: bool,
}

impl From<&Numbers> for NumbersJson {
    fn from(numbers: &Numbers) -> NumbersJson {
        NumbersJson {
            commits: numbers.commits,
            lines: numbers.lines.into(),
            files_count: numbers.files_count,
            people_count: numbers.people_count,
            files: numbers.files.iter().map(FileNumbersJson::from).collect(),
            people: numbers.people.iter().map(PersonNumbersJson::from).collect(),
            weeks: numbers.weeks.iter().map(WeekBarJson::from).collect(),
            is_capped: numbers.is_capped,
        }
    }
}

/// The notification `read/insights.numbers` (version 1.24): the numbers so far of a read of the numbers, while git
/// still prints.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InsightsNumbersParams {
    /// The id of the request `read/insights.read-numbers` they are of.
    pub read: RequestId,
    /// The numbers so far, which take the place of those sent before.
    pub numbers: NumbersJson,
}
