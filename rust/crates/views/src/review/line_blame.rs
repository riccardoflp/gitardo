//! Who last changed a line of a conflict (`review.line-blame`): a hint that opens once the pointer rests on a line a
//! commit has, under what the line already says of where it comes from, with a link that shows the commit in the
//! timeline. Nothing is drawn beside the lines.

use std::sync::Arc;

use model::blame::BlameCommit;
use model::conflicts::SideNames;
use model::review::{LineSpot, Origin, SideRow, Which};
use ui::{Rect, Sense, TextKind, Tone, Ui};

use super::{ConflictCard, ConflictKey, ReviewIntent};
use crate::blame::card::{Hover, HoverAnswer, HoverRow, REST, hover};
use crate::intent::Intent;
use crate::text::review as words;

/// A line a card shows that a commit may have.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum HintLine {
    /// A line proposed, by its place among them.
    Proposed(usize),
    /// A line of the column of a side, by its place among the lines of the side there (`review.columns`).
    Column(Which, usize),
    /// A row of what a side changed, by its place among them (**Compare with the sides**).
    Row(Which, usize),
    /// A line of the base, by its place among them (**Show the base**).
    Base(usize),
}

/// A line of a conflict the pointer rests on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HintTarget {
    /// The conflict.
    pub key: ConflictKey,
    /// The line.
    pub line: HintLine,
}

/// Which line of which version of the file each line of a card is, for those a commit has (`review.blame-places`);
/// none for a line with no place, which has no blame.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct CardSpots {
    /// The lines proposed.
    pub proposed: Vec<Option<LineSpot>>,
    /// The lines of the current column.
    pub current: Vec<Option<LineSpot>>,
    /// The lines of the incoming column.
    pub incoming: Vec<Option<LineSpot>>,
    /// The rows of what the current side changed.
    pub current_rows: Vec<Option<LineSpot>>,
    /// The rows of what the incoming side changed.
    pub incoming_rows: Vec<Option<LineSpot>>,
    /// The lines of the base.
    pub base: Vec<Option<LineSpot>>,
}

impl CardSpots {
    /// Where a line of the card is, when a commit has it.
    #[must_use]
    pub fn of(&self, line: HintLine) -> Option<LineSpot> {
        let (spots, index) = match line {
            HintLine::Proposed(index) => (&self.proposed, index),
            HintLine::Column(Which::Current, index) => (&self.current, index),
            HintLine::Column(Which::Incoming, index) => (&self.incoming, index),
            HintLine::Row(Which::Current, index) => (&self.current_rows, index),
            HintLine::Row(Which::Incoming, index) => (&self.incoming_rows, index),
            HintLine::Base(index) => (&self.base, index),
        };
        spots.get(index).copied().flatten()
    }
}

/// The hint open on a line, and the blame of that line once git answered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShownHint {
    /// The line.
    pub target: HintTarget,
    /// Who last changed it, when its blame is read and the commit has the line as it is shown.
    pub blame: Option<HintBlame>,
}

/// Who last changed a line, as its hint says it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HintBlame {
    /// `<author>, <how long ago> • <summary>`.
    pub said: String,
    /// The commit.
    pub commit: Arc<BlameCommit>,
}

/// A line of a card, where it is drawn, and the hint open on its card.
#[derive(Clone, Copy, Debug)]
pub struct LineBlameState<'a> {
    /// The card.
    pub card: &'a ConflictCard,
    /// What the two sides are.
    pub sides: &'a SideNames,
    /// The line.
    pub line: HintLine,
    /// Where the line is drawn: the hint opens under it.
    pub anchor: Rect,
    /// The hint open on a line of the card, when one is.
    pub hint: Option<&'a ShownHint>,
}

/// What the line says before its blame: where a line proposed comes from, or which side took the line out.
#[must_use]
pub fn first_words(card: &ConflictCard, sides: &SideNames, line: HintLine) -> Option<String> {
    let name = |which: Which| match which {
        Which::Current => words::side_name(&sides.current),
        Which::Incoming => words::side_name(&sides.incoming),
    };
    match line {
        HintLine::Proposed(index) => {
            let origin = card.proposal.as_ref()?.lines.get(index)?.origin;
            origin_words(origin, &(name(Which::Current), name(Which::Incoming)))
        }
        HintLine::Row(which, index) => {
            let diff = match which {
                Which::Current => &card.side_diffs.0,
                Which::Incoming => &card.side_diffs.1,
            };
            matches!(diff.rows.get(index), Some(SideRow::Removed { .. })).then(|| words::taken_out_by(&name(which)))
        }
        HintLine::Column(..) | HintLine::Base(_) => None,
    }
}

/// What the pointer on a line proposed says.
pub(super) fn origin_words(origin: Origin, (current, incoming): &(String, String)) -> Option<String> {
    Some(match origin {
        Origin::Current => words::from_side(current),
        Origin::Incoming => words::from_side(incoming),
        Origin::Both => String::from(words::ON_BOTH_SIDES),
        Origin::Base => String::from(words::AS_BEFORE),
        Origin::New => String::from(words::NEW_LINE),
        Origin::Blank => return None,
    })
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

/// The hint of a line of a conflict, over the place the line is drawn at: asked open once the pointer rests on a line
/// a commit has, then drawn under the line with what it says first, the blame once git answered and the link that
/// shows its commit in the timeline, until the pointer leaves the line and the hint. A line no commit has keeps the
/// tooltip that says where it comes from, when it says so.
///
/// Feature: review.line-blame
pub fn line_blame_view(state: &LineBlameState<'_>, ui: &mut Ui<'_>) -> Vec<Intent> {
    let first = first_words(state.card, state.sides, state.line);
    let id = ui.id(("line blame", state.line));
    let response = ui.interact(id, state.anchor, Sense::HOVER);
    if state.card.spots.of(state.line).is_none() {
        if let (HintLine::Proposed(_), Some(said)) = (state.line, &first) {
            ui.tooltip(&response, said);
        }
        return Vec::new();
    }
    let open = state.hint.filter(|hint| hint.target.line == state.line);
    let rests = ui
        .hovered_since(&response)
        .is_some_and(|since| ui.now().saturating_sub(since) >= REST);
    if response.hovered && !rests {
        ui.request_frame_at(ui.now() + REST);
    }
    let Some(hint) = open else {
        return if rests {
            let target = HintTarget {
                key: state.card.key.clone(),
                line: state.line,
            };
            vec![Intent::Review(ReviewIntent::Hint(Some(target)))]
        } else {
            Vec::new()
        };
    };
    let rows = hint_rows(first.as_deref(), hint.blame.as_ref());
    let mut intents = Vec::new();
    let is_closed = if rows.is_empty() {
        // Nothing to say until git answers: the hint is forgotten once the pointer leaves the line.
        ui.pointer().is_none_or(|point| !state.anchor.contains(point))
    } else {
        let link = hint
            .blame
            .as_ref()
            .map(|blame| crate::text::blame::show_in_timeline(blame.commit.id.short()));
        let answer = hover_of(ui, state, (&rows, link.as_deref()));
        if let (Some(_), Some(blame)) = (answer.clicked, &hint.blame) {
            intents.push(Intent::Review(ReviewIntent::ShowCommit(blame.commit.id.clone())));
        }
        answer.is_closed
    };
    if is_closed {
        intents.push(Intent::Review(ReviewIntent::Hint(None)));
    }
    intents
}

/// Declares the hover of a line: its rows, the date and the hash of the blame dimmed under it, and its link.
fn hover_of(ui: &mut Ui<'_>, state: &LineBlameState<'_>, (rows, link): (&[String], Option<&str>)) -> HoverAnswer {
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
        anchor: state.anchor,
        name: words::LINE_HINT,
        rows: &rows,
        links: &links,
    };
    hover(ui, ("line blame hint", state.line), &card)
}
