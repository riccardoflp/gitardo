//! The review from the keyboard (`review.keyboard`): the conflict in focus, the keys that go from conflict to
//! conflict and do on the one in focus what the buttons of its card do, and the arrows of the head with where the
//! focus is among the conflicts shown.

use model::review::{ChoiceKind, ProposalSource};
use ui::layout::{Align, Area, place};
use ui::{Button, ButtonKind, Key, KeyEvent, Label, Modifiers, NamedKey, TextKind, Tone, Ui};

use super::same::is_accept_same_offered;
use super::{ConflictCard, ConflictKey, ReviewIntent, ReviewRead, ReviewState};
use crate::icons;
use crate::intent::Intent;
use crate::merge_view::MergeIntent;
use crate::text::review as words;

/// The conflict in focus: the one the keys act on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Focus<'a> {
    /// Which conflict.
    pub key: &'a ConflictKey,
    /// How many times the keys moved the focus: the number of the move that brings its conflict into sight.
    pub moved: u64,
}

/// What a key of the review asks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Asked {
    /// `F7`: the next conflict shown.
    Next,
    /// `Shift+F7`: the previous one.
    Previous,
    /// `Alt+A`: **Accept**, or **Accepted** to take it back.
    Accept,
    /// `Shift+Alt+A`: **Accept all N**.
    AcceptSame,
    /// `Alt+C` and `Alt+I`: **Current only** and **Incoming only**.
    Choose(ChoiceKind),
    /// `Alt+Q`: **Ask the AI**, or **Ask again**.
    AskAi,
    /// `Alt+M`: **Resolve by hand**.
    ByHand,
    /// `Alt+L`: fold the conflict to one line, or unfold it.
    Fold,
    /// `Alt+W`: **Write N resolutions**.
    Write,
}

/// What a key asks of the review: `F7` alone or with `Shift`, or `Alt` with a letter (`Ctrl+Option` on macOS, which
/// holds `Alt` too); elsewhere `Ctrl` with `Alt` is the key that types a third character, and asks nothing.
fn asked_by(key: &KeyEvent) -> Option<Asked> {
    let modifiers = key.modifiers;
    let character = match key.key {
        Key::Named(NamedKey::Function(7)) if modifiers == Modifiers::NONE => return Some(Asked::Next),
        Key::Named(NamedKey::Function(7)) if modifiers == Modifiers::SHIFT => return Some(Asked::Previous),
        Key::Character(character) => character.to_ascii_lowercase(),
        Key::Named(_) => return None,
    };
    let types = !cfg!(target_os = "macos") && modifiers.contains(Modifiers::CONTROL);
    if !modifiers.contains(Modifiers::ALT) || modifiers.contains(Modifiers::META) || types {
        return None;
    }
    match (character, modifiers.shift()) {
        ('a', false) => Some(Asked::Accept),
        ('a', true) => Some(Asked::AcceptSame),
        ('c', false) => Some(Asked::Choose(ChoiceKind::CurrentOnly)),
        ('i', false) => Some(Asked::Choose(ChoiceKind::IncomingOnly)),
        ('q', false) => Some(Asked::AskAi),
        ('m', false) => Some(Asked::ByHand),
        ('l', false) => Some(Asked::Fold),
        ('w', false) => Some(Asked::Write),
        _ => None,
    }
}

/// The conflicts the filter and the file chosen show, in the order of the page: those the keys go through.
fn shown<'a>(state: &'a ReviewState<'a>) -> Vec<&'a ConflictCard> {
    state.conflicts().filter(|card| state.is_shown(card)).collect()
}

/// The place of the conflict in focus among those shown, while it is one of them.
fn focus_place(state: &ReviewState<'_>, shown: &[&ConflictCard]) -> Option<usize> {
    let focus = state.focus?;
    shown.iter().position(|card| card.key == *focus.key)
}

/// The conflict `F7` or `Shift+F7` goes to, with its place among those shown: the next or the previous of them, round
/// past the ends; with none in focus, the first or the last.
fn step<'a>(shown: &[&'a ConflictCard], focused: Option<usize>, asked: Asked) -> Option<(usize, &'a ConflictCard)> {
    let count = shown.len();
    if count == 0 {
        return None;
    }
    let place = match (focused, asked) {
        (Some(place), Asked::Next) => (place + 1) % count,
        (Some(place), _) => (place + count - 1) % count,
        (None, Asked::Next) => 0,
        (None, _) => count - 1,
    };
    shown.get(place).map(|card| (place, *card))
}

/// What a key does on the conflict in focus: what the button of its card does, and nothing while that button is not
/// offered.
fn on_card(state: &ReviewState<'_>, card: &ConflictCard, asked: Asked) -> Option<Intent> {
    let key = card.key.clone();
    let is_free = !state.is_running;
    let review = |intent: ReviewIntent| Some(Intent::Review(intent));
    match asked {
        Asked::Accept if card.proposal.is_none() || !is_free => None,
        Asked::Accept if card.is_accepted => review(ReviewIntent::TakeBack(key)),
        Asked::Accept => review(ReviewIntent::Accept(key)),
        Asked::AcceptSame if is_accept_same_offered(card, state.is_running) => review(ReviewIntent::AcceptSame(key)),
        Asked::Choose(kind) if card.choices.contains(&kind) && is_free && !card.ai.is_asked() => {
            review(ReviewIntent::Choose(key, kind))
        }
        Asked::AskAi if can_ask(state, card) => review(ReviewIntent::AskAi(Some(key))),
        Asked::ByHand => Some(Intent::MergeView(MergeIntent::OpenAt(key.path, card.line))),
        Asked::Fold => review(ReviewIntent::Fold(key, !card.shown.is_folded)),
        // The keys that are not of a card, and those whose button is not offered.
        _ => None,
    }
}

/// Whether **Ask the AI** or **Ask again** is offered on a card: with `conflicts.ai`, for a conflict with nothing
/// proposed or a proposal of the AI, while it is not asked about and nothing runs.
fn can_ask(state: &ReviewState<'_>, card: &ConflictCard) -> bool {
    let is_askable = !matches!(
        card.proposal.as_ref().map(|proposal| &proposal.source),
        Some(ProposalSource::Rules(_) | ProposalSource::Choice(_))
    );
    state.proposers.ai && is_askable && !card.ai.is_asked() && !state.is_running
}

/// The keys of the review that no widget used, read after the widgets of the page: `F7` and `Shift+F7` go to the next
/// and the previous conflict shown, and `Alt` with a letter does on the conflict in focus what the button of its card
/// does, `Alt+W` writing whatever is in focus. Nothing while the page is not read, or the box of **Edit** is open.
///
/// Feature: review.keyboard
pub fn keyboard_view(state: &ReviewState<'_>, ui: &mut Ui<'_>) -> Vec<Intent> {
    if state.read != ReviewRead::Read || state.writing.is_some() {
        return Vec::new();
    }
    let shown = shown(state);
    // Each key of a frame acts where the keys before it left the focus.
    let mut focused = focus_place(state, &shown);
    let mut intents = Vec::new();
    for asked in ui.unclaimed_keys().iter().filter_map(asked_by) {
        let intent = match asked {
            Asked::Next | Asked::Previous => step(&shown, focused, asked).map(|(place, card)| {
                focused = Some(place);
                Intent::Review(ReviewIntent::Focus(card.key.clone()))
            }),
            Asked::Write if state.to_write() > 0 && !state.is_running && state.report.is_none() => {
                Some(Intent::Review(ReviewIntent::Write))
            }
            Asked::Write => None,
            asked => focused
                .and_then(|place| shown.get(place))
                .and_then(|card| on_card(state, card, asked)),
        };
        intents.extend(intent);
    }
    intents
}

/// The arrows ▲ and ▼ at the left of an area of the head, with where the conflict in focus is among those shown
/// beside them, **2 / 5** or **– / 5**, while more than one conflict is shown.
pub(super) fn arrows(state: &ReviewState<'_>, ui: &mut Ui<'_>, area: &mut Area) -> Vec<Intent> {
    let shown = shown(state);
    if shown.len() < 2 {
        return Vec::new();
    }
    let focused = focus_place(state, &shown);
    let side = ui.theme().sizes.control_height;
    let mut intents = Vec::new();
    for (key, icon, said, asked) in [
        (
            "previous conflict",
            icons::PREVIOUS,
            words::PREVIOUS_CONFLICT,
            Asked::Previous,
        ),
        ("next conflict", icons::NEXT, words::NEXT_CONFLICT, Asked::Next),
    ] {
        let cell = place(area.left(side), (side, side), (Align::Start, Align::Center));
        let button = Button::icon(icon, said).kind(ButtonKind::Icon);
        if ui.button(key, cell, &button).clicked
            && let Some((_, card)) = step(&shown, focused, asked)
        {
            intents.push(Intent::Review(ReviewIntent::Focus(card.key.clone())));
        }
    }
    let position = crate::text::diff::position(focused, shown.len());
    let style = ui.text_style(TextKind::Detail);
    let width = ui.measure(&position, style);
    let _ = ui.label(
        area.left(width),
        &Label::new(&position).kind(TextKind::Detail).tone(Tone::Muted),
    );
    intents
}
