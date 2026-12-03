//! The checks of the commit selected, by name, in the inspector (`github.checks-in-details`): a line **Checks** that
//! counts them, then a line for each, those that failed first, each opening its page on GitHub.

use model::github::{CheckRun, ChecksOfCommit};
use ui::layout::{Align, Area, place};
use ui::{AccessRole, Description, Label, Sense, TextKind, Tone, Ui};

use super::check_mark::{icon_of, look_of, tone_of};
use crate::intent::Intent;
use crate::text::github as words;

/// How many checks are listed by name before **and `<n>` more**.
pub const LISTED_CHECKS: usize = 10;

/// What the lines of the checks are drawn from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChecksInDetails<'a> {
    /// What GitHub said of the checks of the commit.
    pub checks: &'a ChecksOfCommit,
    /// The width of the column of the names of the lines, as the other lines of its card have it.
    pub key_width: f32,
}

/// How many lines the checks of a commit take: **Checks**, one for each of the first 10, and one that counts the
/// rest.
#[must_use]
pub fn checks_in_details_lines(checks: &ChecksOfCommit) -> usize {
    let count = checks.runs.len();
    1 + count.min(LISTED_CHECKS) + usize::from(count > LISTED_CHECKS)
}

/// The lines of the checks, from the top of the rectangle its caller clipped them to: **Checks** with the icon of
/// their state and the count of each state, then each check with its icon and its name, those that failed first; a
/// click on a check that has a page opens it in the browser.
///
/// Feature: github.checks-in-details
pub fn checks_in_details_view(state: &ChecksInDetails<'_>, ui: &mut Ui<'_>) -> Vec<Intent> {
    let rect = ui.current_clip();
    let theme = *ui.theme();
    let line = theme.sizes.row_height;
    let size = theme.sizes.icon;
    let mut area = Area::new(rect);
    let mut first = Area::new(area.top(line));
    let _ = ui.label(
        first.left(state.key_width),
        &Label::new(words::CHECKS).kind(TextKind::Detail).tone(Tone::Muted),
    );
    let mut value = Area::with_gap(first.rest(), theme.sizes.spacing.small);
    let tone = state.checks.state.map_or(Tone::Muted, tone_of);
    if let Some(checks) = state.checks.state {
        let icon = place(value.left(size), (size, size), (Align::Start, Align::Center));
        ui.icon_in(icon, icon_of(checks), tone);
    }
    let _ = ui.label(
        value.rest(),
        &Label::new(&words::checks_summary(state.checks)).tone(tone),
    );
    let listed = state.checks.listed();
    let mut intents = Vec::new();
    for (place_of, run) in listed.iter().take(LISTED_CHECKS).enumerate() {
        let mut cells = Area::new(area.top(line));
        let _key = cells.left(state.key_width);
        intents.extend(check_line(ui, cells.rest(), (place_of, run)));
    }
    if listed.len() > LISTED_CHECKS {
        let mut cells = Area::new(area.top(line));
        let _key = cells.left(state.key_width);
        let more = words::and_more_checks(listed.len() - LISTED_CHECKS);
        let _ = ui.label(cells.rest(), &Label::new(&more).tone(Tone::Muted));
    }
    intents
}

/// The line of one check: its icon in the color of its state, and its name, which opens its page when it has one.
fn check_line(ui: &mut Ui<'_>, rect: ui::Rect, (place_of, run): (usize, &CheckRun)) -> Vec<Intent> {
    let theme = *ui.theme();
    let size = theme.sizes.icon;
    let mut value = Area::with_gap(rect, theme.sizes.spacing.small);
    let (icon, tone) = look_of(run.state);
    let cell = place(value.left(size), (size, size), (Align::Start, Align::Center));
    ui.icon_in(cell, icon, tone);
    let name = value.rest();
    let said = words::check_line(run);
    let Some(url) = &run.url else {
        let _ = ui.label(name, &Label::new(&run.name));
        let id = ui.id(("check of commit", place_of));
        ui.describe(id, name, &Description::new(AccessRole::Label, &said));
        return Vec::new();
    };
    let id = ui.id(("check of commit", place_of));
    let response = ui.interact(id, name, Sense::CLICK | Sense::HOVER);
    let shown = if response.contains_pointer {
        Tone::Accent
    } else {
        Tone::Normal
    };
    let _ = ui.label(name, &Label::new(&run.name).tone(shown));
    ui.describe(id, name, &Description::new(AccessRole::Button, &said));
    ui.tooltip(&response, words::OPEN_CHECK);
    if response.clicked {
        return vec![Intent::OpenUrl(url.clone())];
    }
    Vec::new()
}
