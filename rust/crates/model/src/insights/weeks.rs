//! The weeks of a span, Monday to Sunday in UTC, and the bars the page draws of the commits of each.

use std::collections::BTreeMap;

use crate::Timestamp;
use crate::graph::civil_date;

/// The seconds of a week.
const WEEK: i64 = 7 * 86_400;

/// A Monday at 00:00 UTC: 1969-12-29, the Monday of the week 1970 started in.
const A_MONDAY: i64 = -3 * 86_400;

/// How many bars the weeks of a span are drawn as, at most: two years by the week.
pub const MOST_BARS: usize = 104;

/// The weeks the bars go over.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct WeekRange {
    /// The moment the span starts at; none for the whole history, whose bars start at the oldest commit counted.
    pub since: Option<Timestamp>,
    /// Now: the bars end with its week.
    pub now: Timestamp,
}

/// Some weeks in a row, as one bar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WeekBar {
    /// The Monday it starts on, at 00:00 UTC.
    pub start: Timestamp,
    /// How many weeks it is.
    pub weeks: u32,
    /// The commits of those weeks.
    pub commits: u32,
}

/// The Monday, at 00:00 UTC, of the week a moment is in.
#[must_use]
pub fn week_start(moment: Timestamp) -> Timestamp {
    Timestamp(
        moment
            .0
            .saturating_sub((moment.0.saturating_sub(A_MONDAY)).rem_euclid(WEEK)),
    )
}

/// The day a week starts on, as the page says it: `2026-11-23`.
#[must_use]
pub fn week_date(start: Timestamp) -> String {
    let (year, month, day) = civil_date(start.0.div_euclid(86_400));
    format!("{year:04}-{month:02}-{day:02}")
}

/// The commits of each week as the bars the page draws, oldest first: from the week the span starts in, or the week
/// of the oldest commit for the whole history, to the week of now, a week with no commit at zero, and at most
/// [`MOST_BARS`] bars, each of as many weeks as that takes, the newest of the weeks left. A commit dated after now is
/// in the newest bar, one dated before the span in the oldest.
///
/// Feature: insights.week-bars
#[must_use]
pub fn week_bars(weeks: &BTreeMap<i64, u32>, between: &WeekRange) -> Vec<WeekBar> {
    let last = week_start(between.now).0;
    let oldest = weeks.keys().next().copied().unwrap_or(last);
    let first = between.since.map_or(oldest, |since| week_start(since).0).min(last);
    let count = usize::try_from((last - first) / WEEK).unwrap_or(0).saturating_add(1);
    let each = count.div_ceil(MOST_BARS);
    let mut bars: Vec<WeekBar> = (0..count.div_ceil(each))
        .map(|bar| WeekBar {
            start: Timestamp(first.saturating_add(seconds(bar * each))),
            weeks: u32::try_from(each.min(count - bar * each)).unwrap_or(u32::MAX),
            commits: 0,
        })
        .collect();
    for (week, commits) in weeks {
        let place = usize::try_from((*week).clamp(first, last).saturating_sub(first) / WEEK).unwrap_or(0) / each;
        if let Some(bar) = bars.get_mut(place) {
            bar.commits = bar.commits.saturating_add(*commits);
        }
    }
    bars
}

/// So many weeks, in seconds.
fn seconds(weeks: usize) -> i64 {
    i64::try_from(weeks).unwrap_or(i64::MAX).saturating_mul(WEEK)
}
