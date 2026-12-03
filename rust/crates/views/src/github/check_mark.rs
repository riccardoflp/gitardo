//! The mark of the checks of a commit on its row of the timeline (`github.check-mark`): an icon in the color of how
//! they went, with a hint that counts them; and which commits the timeline asks the checks of, from the rows it draws.

use std::ops::Range;

use model::CommitId;
use model::github::{CheckState, Checks, ChecksOfCommit, ChecksWanted, checks_to_ask};
use model::graph::{Row, ShownRow};
use ui::layout::{Align, place};
use ui::{AccessRole, Description, Icon, Sense, Tone, Ui};

use crate::graph::{GraphIntent, HistoryState, Selected};
use crate::icons;
use crate::intent::Intent;
use crate::text::github as words;

/// The mark of a commit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CheckMark<'a> {
    /// What GitHub said of the checks of the commit.
    pub checks: &'a ChecksOfCommit,
    /// The row of the commit, which tells its mark from the others.
    pub row: usize,
}

impl CheckMark<'_> {
    /// Its hint: `Checks on GitHub: 1 failed, 3 passed`.
    #[must_use]
    pub fn hint(&self) -> String {
        words::checks_hint(self.checks)
    }
}

/// The icon of the checks of a commit together.
pub(crate) fn icon_of(checks: Checks) -> Icon {
    match checks {
        Checks::Passed => icons::CHOSEN,
        Checks::Failed => icons::ERROR,
        Checks::Running => icons::WAITS,
    }
}

/// The color of the checks of a commit together, as the label of a pull request has it.
pub(crate) fn tone_of(checks: Checks) -> Tone {
    match checks {
        Checks::Passed => Tone::Success,
        Checks::Failed => Tone::Error,
        Checks::Running => Tone::Warning,
    }
}

/// The icon and the color of one check.
pub(crate) fn look_of(state: CheckState) -> (Icon, Tone) {
    match state {
        CheckState::Passed => (icons::CHOSEN, Tone::Success),
        CheckState::Failed => (icons::ERROR, Tone::Error),
        CheckState::Running => (icons::WAITS, Tone::Warning),
        CheckState::Skipped => (icons::SKIPPED, Tone::Muted),
    }
}

/// How wide the mark is: an icon.
#[must_use]
pub fn check_mark_width(ui: &Ui<'_>) -> f32 {
    ui.theme().sizes.icon
}

/// The mark at the start of the rectangle its caller clipped it to: the icon of the state of the checks in its color,
/// with its hint. It takes no click: a click on it is a click on its row. Nothing is drawn for a commit whose checks
/// say nothing together.
///
/// Feature: github.check-mark
pub fn check_mark_view(state: &CheckMark<'_>, ui: &mut Ui<'_>) -> Vec<Intent> {
    let Some(checks) = state.checks.state else {
        return Vec::new();
    };
    let rect = ui.current_clip();
    let side = check_mark_width(ui);
    let icon = place(rect, (side, side), (Align::Start, Align::Center));
    ui.icon_in(icon, icon_of(checks), tone_of(checks));
    let hint = state.hint();
    let id = ui.id(("check mark", state.row));
    let response = ui.interact(id, icon, Sense::HOVER);
    ui.describe(id, icon, &Description::new(AccessRole::Label, &hint));
    ui.tooltip(&response, &hint);
    Vec::new()
}

/// The checks of the commit of a row, when the pull requests are loaded and GitHub said the commit has some.
pub(crate) fn of_commit<'a>(state: &HistoryState<'a>, commit: &CommitId) -> Option<&'a ChecksOfCommit> {
    state.checks?.of_commit(commit).filter(|checks| checks.state.is_some())
}

/// What the timeline asks of GitHub for the rows it drew: the checks of their commits and of the one selected, those
/// `github.checks-to-ask` gives; nothing while the pull requests are not loaded.
pub(crate) fn ask_checks(state: &HistoryState<'_>, visible: &Range<usize>) -> Vec<Intent> {
    let Some(kept) = state.checks else {
        return Vec::new();
    };
    let commit_of = |shown: usize| match state.layout.folded.rows.get(shown)? {
        ShownRow::Row { index, .. } => match state.rows.get(*index)? {
            Row::Commit(commit) => Some(&commit.id),
            _ => None,
        },
        ShownRow::Fold(_) => None,
    };
    let in_sight: Vec<&CommitId> = visible.clone().filter_map(commit_of).collect();
    let selected = match state.selected {
        Some(Selected::Commit(commit)) => state
            .layout
            .shown_of
            .get(commit)
            .and_then(|shown| commit_of(*shown))
            .filter(|id| *id == commit),
        _ => None,
    };
    let asked = checks_to_ask(&ChecksWanted {
        in_sight: &in_sight,
        selected,
        unpushed: &state.layout.unpushed,
        kept,
        now: state.now,
    });
    if asked.is_empty() {
        Vec::new()
    } else {
        vec![Intent::Graph(GraphIntent::AskChecks(asked))]
    }
}
