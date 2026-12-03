//! The hint of who last changed a line a commit has, where a page shows the versions of a file in conflict: the
//! review of the resolutions (`review.line-blame`) and the Merge page (`merge-view.line-blame`). It opens once the
//! pointer rests on the line, under it, with what the line says first, the blame once git answered and the link that
//! shows the commit in the timeline, and stays while the pointer is on the line or on the hint.

use std::hash::Hash;
use std::sync::Arc;

use model::CommitId;
use model::blame::BlameCommit;
use ui::{Rect, Sense, TextKind, Tone, Ui};

use super::card::{Hover, HoverRow, REST, hover};
use crate::text::review as words;

/// Who last changed a line, as its hint says it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HintBlame {
    /// `<author>, <how long ago> • <summary>`.
    pub said: String,
    /// The commit.
    pub commit: Arc<BlameCommit>,
}

impl HintBlame {
    /// What the hint says of a commit, how long ago said from a moment, in seconds since 1970.
    #[must_use]
    pub fn of(commit: &Arc<BlameCommit>, now: i64) -> HintBlame {
        let ago = model::blame::ago(now - commit.author_time.0);
        HintBlame {
            said: crate::text::blame::line_note(&commit.author, &ago, &commit.summary),
            commit: Arc::clone(commit),
        }
    }
}

/// The rows of text of the hint of a line: what the line says first, then who last changed it and, under it, the date
/// and time and the short hash.
#[must_use]
pub fn hint_rows(first: Option<&str>, blame: Option<&HintBlame>) -> Vec<String> {
    let mut rows: Vec<String> = first.map(str::to_owned).into_iter().collect();
    if let Some(blame) = blame {
        rows.push(blame.said.clone());
        let date = crate::text::dates::full_date(blame.commit.author_time.0);
        rows.push(words::dated(&date, blame.commit.id.short()));
    }
    rows
}

/// A line that may have a hint, where it is drawn.
#[derive(Clone, Copy, Debug)]
pub(crate) struct LineHint<'a> {
    /// Where the line is drawn: the hint opens under it.
    pub anchor: Rect,
    /// What the line says before its blame.
    pub first: Option<&'a str>,
    /// Whether a commit may have the line; a line no commit has only has the tooltip of what it says first.
    pub has_place: bool,
    /// What the tooltip of a line no commit has says.
    pub tooltip: Option<&'a str>,
    /// Whether the hint is open on this line.
    pub is_open: bool,
    /// The blame of the line, once git answered, while its hint is open.
    pub blame: Option<&'a HintBlame>,
}

/// What happened to the hint of a line.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub(crate) struct LineHintAnswer {
    /// The pointer has rested on the line, and no hint is open on it yet.
    pub is_rested: bool,
    /// The link was clicked: the commit to show in the timeline.
    pub shown: Option<CommitId>,
    /// The hint closes.
    pub is_closed: bool,
}

/// Declares the hint of a line over the place the line is drawn at: said to have been rested on once the pointer
/// stayed on a line a commit may have, then drawn under the line until the pointer leaves the line and the hint.
pub(crate) fn line_hint(ui: &mut Ui<'_>, key: impl Hash + Copy, hint: &LineHint<'_>) -> LineHintAnswer {
    let id = ui.id(("line blame", key));
    let response = ui.interact(id, hint.anchor, Sense::HOVER);
    let mut answer = LineHintAnswer::default();
    if !hint.has_place {
        if let Some(said) = hint.tooltip {
            ui.tooltip(&response, said);
        }
        return answer;
    }
    let rests = ui
        .hovered_since(&response)
        .is_some_and(|since| ui.now().saturating_sub(since) >= REST);
    if response.hovered && !rests {
        ui.request_frame_at(ui.now() + REST);
    }
    if !hint.is_open {
        answer.is_rested = rests;
        return answer;
    }
    let blame = hint.blame;
    let rows = hint_rows(hint.first, blame);
    answer.is_closed = if rows.is_empty() {
        // Nothing to say until git answers: the hint is forgotten once the pointer leaves the line.
        ui.pointer().is_none_or(|point| !hint.anchor.contains(point))
    } else {
        let link = blame.map(|blame| crate::text::blame::show_in_timeline(blame.commit.id.short()));
        let hovered = hover_of(ui, (key, hint.anchor), (&rows, link.as_deref()));
        if let (Some(_), Some(blame)) = (hovered.clicked, blame) {
            answer.shown = Some(blame.commit.id.clone());
        }
        hovered.is_closed
    };
    answer
}

/// Declares the hover of a line: its rows, the date and the hash of the blame dimmed under it, and its link.
fn hover_of(
    ui: &mut Ui<'_>,
    (key, anchor): (impl Hash, Rect),
    (rows, link): (&[String], Option<&str>),
) -> super::card::HoverAnswer {
    let last = rows.len().saturating_sub(1);
    let rows: Vec<HoverRow<'_>> = rows
        .iter()
        .enumerate()
        .map(|(index, text)| HoverRow {
            text,
            kind: TextKind::Body,
            tone: if link.is_some() && index == last {
                Tone::Muted
            } else {
                Tone::Normal
            },
        })
        .collect();
    let links: Vec<&str> = link.into_iter().collect();
    let card = Hover {
        anchor,
        name: words::LINE_HINT,
        rows: &rows,
        links: &links,
    };
    hover(ui, ("line blame hint", key), &card)
}
