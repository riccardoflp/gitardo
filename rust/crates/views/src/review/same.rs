//! The conflicts that are the same as the conflict of a card (`review.accept-same`): the note after its title that
//! says how many they are and where, and **Accept all N**, which gives its resolution to them and accepts them all.

use ui::layout::{Align, Area, place};
use ui::{Button, Label, Sense, TextKind, Tone, Ui};

use super::card::CardState;
use super::{ConflictCard, ConflictKey, ReviewIntent};
use crate::intent::Intent;
use crate::text::review as words;

/// Another conflict of the page that is the same as the conflict of a card (`review.same`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SameConflict {
    /// Which conflict.
    pub key: ConflictKey,
    /// The line of its first marker, from 1.
    pub line: usize,
    /// Whether it is accepted.
    pub is_accepted: bool,
}

/// Whether **Accept all N** is offered on a card: its conflict is the same as others, has a proposal without a warning,
/// it or one of the others is not accepted, the AI is not asked about it, and nothing runs.
pub(super) fn is_accept_same_offered(card: &ConflictCard, is_running: bool) -> bool {
    let is_plain = card
        .proposal
        .as_ref()
        .is_some_and(|proposal| proposal.warnings.is_empty());
    let is_left = !card.is_accepted || card.same.iter().any(|same| !same.is_accepted);
    is_plain && !card.same.is_empty() && is_left && !card.ai.is_asked() && !is_running
}

impl CardState<'_> {
    /// Whether **Accept all N** is offered on the card.
    fn offers_accept_same(&self) -> bool {
        is_accept_same_offered(self.card, self.is_running)
    }

    /// Where the conflicts that are the same are, each by the path of its file and its line.
    fn same_places(&self) -> Vec<(&str, usize)> {
        self.card
            .same
            .iter()
            .map(|same| (same.key.path.as_str(), same.line))
            .collect()
    }
}

/// **Same as N others** at the left of an area, for a conflict that is the same as others, with where they are under
/// the pointer.
pub(super) fn same_note(state: &CardState<'_>, ui: &mut Ui<'_>, area: &mut Area) {
    let card = state.card;
    if card.same.is_empty() {
        return;
    }
    let said = words::same_as(card.same.len());
    let width = ui.measure(&said, ui.text_style(TextKind::Small));
    let cell = area.left(width);
    let _ = ui.label(cell, &Label::new(&said).kind(TextKind::Small).tone(Tone::Muted));
    let id = ui.id("same");
    let response = ui.interact(id, cell, Sense::HOVER);
    ui.tooltip(&response, &words::same_places(&card.key.path, &state.same_places()));
}

/// **Accept all N**, at the right of the rectangle its caller clipped it to, on the card of a conflict that is the
/// same as others: it gives the resolution of the card to the others and accepts them all. Nothing while it is not
/// offered.
///
/// Feature: review.accept-same
pub fn accept_same_view(state: &CardState<'_>, ui: &mut Ui<'_>) -> Vec<Intent> {
    if !state.offers_accept_same() {
        return Vec::new();
    }
    let rect = ui.current_clip();
    let others = state.card.same.len();
    let said = words::accept_all_same(others + 1);
    let tooltip = words::accept_all_same_tooltip(others);
    let button = Button::secondary(&said).with_tooltip(&tooltip);
    let (width, height) = ui.button_size(&button);
    let cell = place(rect, (width, height), (Align::End, Align::Center));
    if ui.button("accept same", cell, &button).clicked {
        return vec![Intent::Review(ReviewIntent::AcceptSame(state.card.key.clone()))];
    }
    Vec::new()
}

/// The width **Accept all N** takes on a card, none while it is not offered.
pub(super) fn accept_same_width(state: &CardState<'_>, ui: &Ui<'_>) -> Option<f32> {
    state.offers_accept_same().then(|| {
        let said = words::accept_all_same(state.card.same.len() + 1);
        ui.button_size(&Button::secondary(&said)).0
    })
}
