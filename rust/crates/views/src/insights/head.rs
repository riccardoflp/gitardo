//! The head of the Insights page: the name of the repository, the branch counted on a button that lists the others,
//! the path of the folder or the file with **Whole repository**, and at the right the spans and **Refresh**.

use model::insights::Span;
use ui::layout::{Align, Area, place};
use ui::{Button, ButtonKind, Label, MenuEntry, Rect, TextKind, Tone, Ui};

use super::{InsightsIntent, InsightsPageState};
use crate::icons;
use crate::intent::Intent;
use crate::text::insights as words;

/// The widest the button of the branch is.
const BRANCH_WIDTH: f32 = 240.0;

/// A branch of the list of the head.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BranchChoice {
    /// **What is checked out**.
    CheckedOut,
    /// A local branch, by its place.
    Local(usize),
    /// A remote branch, by its place.
    Remote(usize),
}

/// The head.
pub(super) fn head(state: &InsightsPageState<'_>, ui: &mut Ui<'_>, rect: Rect) -> Vec<Intent> {
    let mut parts = Area::with_gap(rect, ui.theme().sizes.spacing.medium);
    let mut intents = Vec::new();
    let mut ask = |intent: InsightsIntent| intents.push(Intent::Insights(intent));
    let refresh = Button::secondary(words::REFRESH)
        .with_icon(icons::READ_AGAIN)
        .with_tooltip(words::REFRESH_TOOLTIP);
    if button_at(ui, parts.right(ui.button_size(&refresh).0), ("refresh", &refresh)) {
        ask(InsightsIntent::Refresh);
    }
    for span in Span::EVERY.into_iter().rev() {
        let kind = if span == state.span {
            ButtonKind::Secondary
        } else {
            ButtonKind::Icon
        };
        let button = Button::secondary(words::span(span))
            .kind(kind)
            .with_tooltip(words::span_tooltip(span));
        let cell = parts.right(ui.button_size(&button).0);
        if button_at(ui, cell, (("span", span), &button)) && span != state.span {
            ask(InsightsIntent::Span(span));
        }
    }
    let title = words::of(state.repository);
    let width = ui.measure(&title, ui.text_style(TextKind::Heading));
    let _ = ui.label(parts.left(width), &Label::new(&title).kind(TextKind::Heading));
    if let Some(intent) = branch_list(state, ui, &mut parts) {
        ask(intent);
    }
    if let Some(path) = state.path {
        let whole = Button::outline(words::WHOLE_REPOSITORY).with_tooltip(words::WHOLE_REPOSITORY_TOOLTIP);
        let whole_width = ui.button_size(&whole).0;
        let room = (parts.rest().width - whole_width).max(0.0);
        let width = ui.measure(&path.path, ui.text_style(TextKind::Body)).min(room);
        let _ = ui.label(parts.left(width), &Label::new(&path.path).tone(Tone::Muted));
        if button_at(ui, parts.left(whole_width), ("whole repository", &whole)) {
            ask(InsightsIntent::WholeRepository);
        }
    }
    intents
}

/// A button in the middle of a cell, down, drawn; whether it was clicked.
fn button_at(ui: &mut Ui<'_>, cell: Rect, (key, button): (impl std::hash::Hash, &Button<'_>)) -> bool {
    let size = ui.button_size(button);
    let rect = place(cell, (size.0.min(cell.width), size.1), (Align::Start, Align::Center));
    ui.button(key, rect, button).clicked
}

/// The button of the branch counted, which lists **What is checked out**, the local branches and the remote ones;
/// what is asked when another one is chosen.
fn branch_list(state: &InsightsPageState<'_>, ui: &mut Ui<'_>, parts: &mut Area) -> Option<InsightsIntent> {
    let local = |name: &str| format!("refs/heads/{name}");
    let remote = |name: &str| format!("refs/remotes/{name}");
    let counted = state.branch;
    let mut entries = vec![MenuEntry::Item(icons::choice(
        words::CHECKED_OUT,
        BranchChoice::CheckedOut,
        counted.is_none(),
    ))];
    if !state.local.is_empty() {
        entries.push(MenuEntry::Separator);
    }
    entries.extend(state.local.iter().enumerate().map(|(index, branch)| {
        let is_chosen = counted == Some(local(&branch.name).as_str());
        MenuEntry::Item(icons::choice(&branch.name, BranchChoice::Local(index), is_chosen))
    }));
    if !state.remote.is_empty() {
        entries.push(MenuEntry::Separator);
    }
    entries.extend(state.remote.iter().enumerate().map(|(index, branch)| {
        let is_chosen = counted == Some(remote(&branch.name).as_str());
        MenuEntry::Item(icons::choice(&branch.name, BranchChoice::Remote(index), is_chosen))
    }));
    let name = counted.map_or(words::CHECKED_OUT, |full| {
        full.strip_prefix("refs/heads/")
            .or_else(|| full.strip_prefix("refs/remotes/"))
            .unwrap_or(full)
    });
    let button = Button::secondary(name)
        .with_trailing(icons::CHOOSE)
        .with_tooltip(words::BRANCH_TOOLTIP);
    let size = ui.button_size(&button);
    let cell = place(
        parts.left(size.0.min(BRANCH_WIDTH)),
        (size.0.min(BRANCH_WIDTH), size.1),
        (Align::Start, Align::Center),
    );
    let chosen = match ui.menu_button("insights branch", cell, &button, &entries)? {
        BranchChoice::CheckedOut => None,
        BranchChoice::Local(index) => Some(local(&state.local.get(index)?.name)),
        BranchChoice::Remote(index) => Some(remote(&state.remote.get(index)?.name)),
    };
    (chosen.as_deref() != counted).then_some(InsightsIntent::Branch(chosen))
}
