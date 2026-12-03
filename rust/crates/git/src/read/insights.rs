//! The numbers of a history over a span of time (D103): one `git log --numstat` read as git prints it, each commit
//! counted as soon as its record is whole, and the numbers so far given every few hundred commits.

use std::ffi::OsString;

use model::Timestamp;
use model::insights::{CommitChanges, Counted, FileChange, Lines, Numbers, NumbersShape, READ_LIMIT, WeekRange, count};

use crate::read::fields::{read_or_nothing, timestamp, unexpected};
use crate::read::repo::head_commit_arguments;
use crate::{Git, GitError, Taken};

/// The byte each record of a commit starts with: one that no name and no path has.
const RECORD: u8 = 1;

/// What each record says of its commit before its files: the time it was committed, and the name and the email of
/// its author as `.mailmap` gives them.
const FORMAT: &str = "--format=%x01%ct%x00%aN%x00%aE";

/// How many commits are counted between the numbers given while git still prints.
const GIVEN_EVERY: usize = 200;

/// Which history is counted, and how far back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NumbersRequest {
    /// The branch whose history is counted, by its full name, `refs/heads/main`; none for what is checked out.
    pub revision: Option<String>,
    /// The moment the span starts at; none for the whole history.
    pub since: Option<Timestamp>,
    /// Now: the week the bars end with.
    pub now: Timestamp,
    /// The folder or the file whose changes alone are counted, from the top of the repository; none for all of it.
    pub path: Option<String>,
    /// How many commits are counted at most: [`READ_LIMIT`] for a page.
    pub limit: usize,
}

impl NumbersRequest {
    /// The whole history of what is checked out, up to now, to the most commits a page counts.
    #[must_use]
    pub fn up_to(now: Timestamp) -> NumbersRequest {
        NumbersRequest {
            revision: None,
            since: None,
            now,
            path: None,
            limit: READ_LIMIT,
        }
    }
}

/// `git log -z --numstat -M` with the record of each commit, one commit more than are counted (which says whether
/// the history has more), the start of the span, the revision, and the path as a literal one.
#[must_use]
pub fn numbers_arguments(request: &NumbersRequest) -> Vec<OsString> {
    let mut arguments: Vec<OsString> = [
        "log",
        "-z",
        "--numstat",
        "-M",
        "--no-ext-diff",
        "--no-textconv",
        "--no-color",
        FORMAT,
    ]
    .into_iter()
    .map(OsString::from)
    .collect();
    arguments.push(OsString::from(format!(
        "--max-count={}",
        request.limit.saturating_add(1)
    )));
    if let Some(since) = request.since {
        arguments.push(OsString::from(format!("--since=@{}", since.0)));
    }
    arguments.push(OsString::from(request.revision.as_deref().unwrap_or("HEAD")));
    arguments.push(OsString::from("--"));
    if let Some(path) = request.path.as_deref().filter(|path| !path.is_empty()) {
        arguments.push(OsString::from(format!(":(literal){path}")));
    }
    arguments
}

/// The commits that [`numbers_arguments`] listed, newest first, each with what it changed: a record starts with the
/// byte 1, has the time, the name and the email, each ended by a NUL, then an entry for each file,
/// `<added>\t<removed>\t<path>`, or `<added>\t<removed>\t` and then the path before and the path after of a file
/// renamed; `-` in place of the lines of a binary file.
///
/// # Errors
///
/// When a record lacks a field, or an entry its numbers or its paths.
pub fn parse_changes(output: &[u8]) -> Result<Vec<CommitChanges>, GitError> {
    output
        .split(|byte| *byte == RECORD)
        .filter(|record| !record.is_empty())
        .map(parse_record)
        .collect()
}

/// One record.
fn parse_record(record: &[u8]) -> Result<CommitChanges, GitError> {
    let text = String::from_utf8_lossy(record);
    let mut fields = text.split('\0');
    let mut field = |what: &'static str| fields.next().ok_or_else(|| unexpected(what, &text));
    let time = timestamp("the time of a commit", field("the time of a commit")?)?;
    let name = field("the author of a commit")?.to_owned();
    let email = field("the email of an author")?.to_owned();
    let mut entries = fields
        .map(|entry| entry.trim_start_matches('\n'))
        .filter(|entry| !entry.is_empty());
    let mut files = Vec::new();
    while let Some(entry) = entries.next() {
        let mut parts = entry.splitn(3, '\t');
        let (Some(added), Some(removed), Some(path)) = (parts.next(), parts.next(), parts.next()) else {
            return Err(unexpected("the lines a commit changed", entry));
        };
        let lines = lines(added, removed)?;
        let change = if path.is_empty() {
            let mut name = || {
                entries
                    .next()
                    .map(str::to_owned)
                    .ok_or_else(|| unexpected("the names of a file renamed", entry))
            };
            let earlier = name()?;
            FileChange {
                path: name()?,
                earlier: Some(earlier),
                lines,
            }
        } else {
            FileChange {
                path: path.to_owned(),
                earlier: None,
                lines,
            }
        };
        files.push(change);
    }
    Ok(CommitChanges {
        time,
        name,
        email,
        files,
    })
}

/// The lines added and removed of an entry; none for `-`, a binary file.
fn lines(added: &str, removed: &str) -> Result<Option<Lines>, GitError> {
    if added == "-" && removed == "-" {
        return Ok(None);
    }
    let number = |text: &str| {
        text.parse::<u64>()
            .map_err(|_| unexpected("the lines a commit changed", text))
    };
    Ok(Some(Lines {
        added: number(added)?,
        removed: number(removed)?,
    }))
}

/// What a read has counted, and what it still holds of a record git has not finished printing.
struct Reading<'a> {
    /// What the read was asked.
    request: &'a NumbersRequest,
    /// What was counted.
    counted: Counted,
    /// What git printed after the last record that was whole.
    unread: Vec<u8>,
    /// How many commits were counted when the numbers were last given.
    given_at: Option<usize>,
    /// Whether the history has more commits than are counted.
    is_capped: bool,
}

impl Reading<'_> {
    /// Counts some records, up to the most the read counts; past them the history has more.
    fn count(&mut self, records: &[u8]) -> Result<(), GitError> {
        let mut commits = parse_changes(records)?;
        let room = self.request.limit.saturating_sub(self.counted.commits());
        if commits.len() > room {
            commits.truncate(room);
            self.is_capped = true;
        }
        count(&mut self.counted, &commits);
        Ok(())
    }

    /// The numbers of what was counted.
    fn numbers(&self) -> Numbers {
        self.counted.numbers(&NumbersShape {
            range: WeekRange {
                since: self.request.since,
                now: self.request.now,
            },
            is_capped: self.is_capped,
        })
    }

    /// Whether the numbers are given now: after the first commits counted, and then every [`GIVEN_EVERY`] more.
    fn is_due(&self) -> bool {
        let counted = self.counted.commits();
        match self.given_at {
            None => counted > 0,
            Some(given) => counted >= given.saturating_add(GIVEN_EVERY),
        }
    }
}

/// The numbers of a history over a span: the commits, the files changed most often, the people and the commits of
/// each week, counted from one `git log --numstat` as git prints it. The numbers so far are given to `numbers` after
/// the first commits and then every 200 more, and the last ones are returned when git ends, or when 100,000 commits
/// were counted, which the numbers then say. A merge is one commit with no file. In a repository with no commit,
/// nothing is run. Cancelled, the read kills its git and gives no more.
///
/// Feature: insights.read-numbers
///
/// # Errors
///
/// When git cannot be started, fails, is cancelled, or prints what this does not understand.
pub fn read_numbers(
    git: &Git,
    request: &NumbersRequest,
    numbers: &mut dyn FnMut(Numbers),
) -> Result<Numbers, GitError> {
    let mut reading = Reading {
        request,
        counted: Counted::default(),
        unread: Vec::new(),
        given_at: None,
        is_capped: false,
    };
    if request.revision.is_none() && read_or_nothing(git, &head_commit_arguments())?.is_none() {
        return Ok(reading.numbers());
    }
    git.run_read_as_printed(&numbers_arguments(request), &mut |part| {
        reading.unread.extend_from_slice(part);
        // A record is whole once the next one starts.
        let Some(end) = reading.unread.iter().rposition(|byte| *byte == RECORD) else {
            return Ok(Taken::More);
        };
        let records: Vec<u8> = reading.unread.drain(..end).collect();
        reading.count(&records)?;
        if reading.is_capped {
            return Ok(Taken::Enough);
        }
        if reading.is_due() {
            reading.given_at = Some(reading.counted.commits());
            numbers(reading.numbers());
        }
        Ok(Taken::More)
    })?;
    if !reading.is_capped {
        let rest = std::mem::take(&mut reading.unread);
        reading.count(&rest)?;
    }
    Ok(reading.numbers())
}
