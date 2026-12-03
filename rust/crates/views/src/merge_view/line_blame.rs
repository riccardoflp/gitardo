//! Who last changed a line of a side, in the Merge page (`merge-view.line-blame`): the hint of the review of the
//! resolutions on the lines of the current side, of the incoming side and of the base, which opens once the pointer
//! rests on a line and says who last changed it in the commit of that version, with a link that shows the commit in
//! the timeline. The result, the file on disk, has none, and nothing is drawn beside the lines.

use std::sync::Arc;

use model::blame::BlameCommit;
use model::merge_view::Column;
use model::review::Version;
use ui::{Rect, Ui};

use super::{MergeIntent, MergePageId, MergePageIntent};
use crate::blame::line_hint::{HintBlame, LineHint, line_hint};
use crate::intent::Intent;

/// The hint open on a line of a Merge page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MergeHint<'a> {
    /// The column of the line.
    pub column: Column,
    /// The line, by its place in its column, from 0.
    pub line: usize,
    /// The commit that last changed it, once its blame is read and the commit has the line as the column shows it.
    pub commit: Option<&'a Arc<BlameCommit>>,
    /// The moment how long ago is said from, in seconds since 1970.
    pub now: i64,
}

/// A line of a column of a Merge page, where it is drawn, and the hint open on the page.
#[derive(Clone, Copy, Debug)]
pub struct MergeLineBlameState<'a> {
    /// The page.
    pub page: MergePageId,
    /// The column of the line.
    pub column: Column,
    /// The line, by its place in its column, from 0.
    pub line: usize,
    /// Where the line is drawn: the hint opens under it.
    pub anchor: Rect,
    /// The hint open on a line of the page, when one is.
    pub hint: Option<MergeHint<'a>>,
}

/// The version git kept of the file that a column shows; none for the result, which is the file on disk.
#[must_use]
pub fn version_of(column: Column) -> Option<Version> {
    match column {
        Column::Base => Some(Version::Base),
        Column::Current => Some(Version::Current),
        Column::Incoming => Some(Version::Incoming),
        Column::Result => None,
    }
}

/// The hint of a line of the current side, of the incoming side or of the base, over the place the line is drawn at:
/// asked open once the pointer rests on the line, then drawn under it with who last changed the line, once git
/// answered and when a commit has it, and the link that shows its commit in the timeline, until the pointer leaves
/// the line and the hint. A line of the result has no hint.
///
/// Feature: merge-view.line-blame
pub fn line_blame_view(state: &MergeLineBlameState<'_>, ui: &mut Ui<'_>) -> Vec<Intent> {
    if version_of(state.column).is_none() {
        return Vec::new();
    }
    let open = state
        .hint
        .filter(|hint| (hint.column, hint.line) == (state.column, state.line));
    let blame = open.and_then(|hint| hint.commit.map(|commit| HintBlame::of(commit, hint.now)));
    let hint = LineHint {
        anchor: state.anchor,
        first: None,
        has_place: true,
        tooltip: None,
        is_open: open.is_some(),
        blame: blame.as_ref(),
    };
    let answer = line_hint(ui, (state.page, state.column, state.line), &hint);
    let asked = |intent: MergePageIntent| Intent::MergeView(MergeIntent::Page(state.page, intent));
    let mut intents = Vec::new();
    if answer.is_rested {
        intents.push(asked(MergePageIntent::Hint(Some((state.column, state.line)))));
    }
    if answer.shown.is_some() {
        intents.push(asked(MergePageIntent::ShowBlamed));
    }
    if answer.is_closed {
        intents.push(asked(MergePageIntent::Hint(None)));
    }
    intents
}
