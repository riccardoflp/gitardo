//! Who last changed a line of a conflict (`review.line-blame`): a hint that opens once the pointer rests on a line a
//! commit has, under what the line already says of where it comes from, with a link that shows the commit in the
//! timeline. Nothing is drawn beside the lines.

use model::conflicts::SideNames;
use model::review::{LineSpot, Origin, SideRow, Which};
use ui::{Rect, Ui};

use super::{ConflictCard, ConflictKey, ReviewIntent};
pub use crate::blame::line_hint::{HintBlame, hint_rows};
use crate::blame::line_hint::{LineHint, line_hint};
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

/// The hint of a line of a conflict, over the place the line is drawn at: asked open once the pointer rests on a line
/// a commit has, then drawn under the line with what it says first, the blame once git answered and the link that
/// shows its commit in the timeline, until the pointer leaves the line and the hint. A line no commit has keeps the
/// tooltip that says where it comes from, when it says so.
///
/// Feature: review.line-blame
pub fn line_blame_view(state: &LineBlameState<'_>, ui: &mut Ui<'_>) -> Vec<Intent> {
    let first = first_words(state.card, state.sides, state.line);
    let open = state.hint.filter(|hint| hint.target.line == state.line);
    let hint = LineHint {
        anchor: state.anchor,
        first: first.as_deref(),
        has_place: state.card.spots.of(state.line).is_some(),
        tooltip: first.as_deref().filter(|_| matches!(state.line, HintLine::Proposed(_))),
        is_open: open.is_some(),
        blame: open.and_then(|hint| hint.blame.as_ref()),
    };
    let answer = line_hint(ui, state.line, &hint);
    let mut intents = Vec::new();
    if answer.is_rested {
        let target = HintTarget {
            key: state.card.key.clone(),
            line: state.line,
        };
        intents.push(Intent::Review(ReviewIntent::Hint(Some(target))));
    }
    if let Some(commit) = answer.shown {
        intents.push(Intent::Review(ReviewIntent::ShowCommit(commit)));
    }
    if answer.is_closed {
        intents.push(Intent::Review(ReviewIntent::Hint(None)));
    }
    intents
}
