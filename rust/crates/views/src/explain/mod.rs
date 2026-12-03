//! The page of an explanation (`explain.page`, decision D99): what the AI provider says some commits do, or its draft
//! of their release notes, drawn as the preview of Markdown draws it while it comes, under what is explained and what
//! was sent for it.

mod answer;

use model::explain::{ExplainKind, Sent};
use ui::layout::{Align, Area, Insets, inset, place};
use ui::{AccessRole, Button, ButtonKind, Label, Rect, TextKind, Tone, Ui};

use crate::file_view::MarkdownContent;
use crate::intent::Intent;
use crate::text::explain as words;

/// The widest the page is; a wider window keeps it in its middle.
const WIDEST: f32 = 820.0;

/// What the page of an explanation shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExplainState<'a> {
    /// What is explained: `Commit 3f2a1c9`, `feature since main`.
    pub title: &'a str,
    /// What was asked about it.
    pub kind: ExplainKind,
    /// Whether it is one commit alone, which has no release notes to draft.
    pub is_one_commit: bool,
    /// What was sent to the AI provider, once the commits are read and the question is written.
    pub sent: Option<Sent>,
    /// Whether git is read or the answer comes: **Stop** is the one button.
    pub is_asking: bool,
    /// The answer so far, as Markdown.
    pub answer: &'a MarkdownContent,
    /// Whether the first words of the answer came.
    pub has_words: bool,
    /// The model that wrote the answer, once it is whole.
    pub model: Option<&'a str>,
    /// Why there is no answer, or no more of it: what git or the provider said.
    pub failed: Option<&'a str>,
    /// A number that changes each time the page is asked again, which brings its top into sight.
    pub reveal: u64,
}

/// Something asked of the page of an explanation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExplainIntent {
    /// **Stop**: the answer stops coming, what came of it kept.
    Stop,
    /// **Ask again**, or **Try again** under a failure: the same asked again.
    AskAgain,
    /// **Copy**: the Markdown of the answer on the clipboard.
    Copy,
    /// **Draft release notes** or **Explain**: the other question about the same commits.
    AskOther,
    /// A link of the answer clicked, as the answer writes it.
    OpenLink(String),
}

/// The page of an explanation over the rectangle its caller clipped it to: the title of what is explained with what
/// was asked beside it, the buttons at the right, what was sent in a line, then the answer as it comes, or why there
/// is none with **Try again**.
///
/// Feature: explain.page
pub fn page_view(state: &ExplainState<'_>, ui: &mut Ui<'_>) -> Vec<Intent> {
    let rect = ui.current_clip();
    let theme = *ui.theme();
    let spacing = theme.sizes.spacing;
    let mut intents = Vec::new();
    ui.region("explain page", (rect, AccessRole::Main, words::PAGE), |ui| {
        let padded = inset(rect, Insets::all(spacing.large));
        let width = padded.width.min(WIDEST);
        let column = Rect::new(padded.x + (padded.width - width) * 0.5, padded.y, width, padded.height);
        let mut area = Area::with_gap(column, spacing.medium);
        let head = area.top(theme.sizes.control_height);
        intents.extend(head_view(state, ui, head));
        let line = area.top(theme.sizes.row_height);
        let said = match (state.sent, state.is_asking) {
            (Some(sent), _) => words::sent(&sent),
            (None, true) => words::READING.to_owned(),
            (None, false) => String::new(),
        };
        let _ = ui.label(line, &Label::new(&said).kind(TextKind::Detail).tone(Tone::Muted));
        let body = area.rest();
        intents.extend(ui.clip(body, |ui| answer::answer_view(state, ui)));
    });
    intents
}

/// The title of what is explained and what was asked, then the buttons at the right: **Stop** while the answer comes;
/// otherwise the other question for more than one commit, **Ask again** and **Copy**.
fn head_view(state: &ExplainState<'_>, ui: &mut Ui<'_>, row: Rect) -> Vec<Intent> {
    let spacing = ui.theme().sizes.spacing;
    let mut parts = Area::with_gap(row, spacing.small);
    let mut intents = Vec::new();
    for (key, button, intent) in buttons(state) {
        let (width, height) = ui.button_size(&button);
        let cell = place(parts.right(width), (width, height), (Align::Start, Align::Center));
        if ui.button(key, cell, &button).clicked {
            intents.push(Intent::Explain(intent));
        }
    }
    let asked = match state.kind {
        ExplainKind::Changes => words::WHAT_IT_DOES,
        ExplainKind::ReleaseNotes => words::NOTES_DRAFT,
    };
    let asked_width = ui.measure(asked, ui.text_style(TextKind::Detail)) + spacing.small;
    let rest = parts.rest();
    let title_width = ui
        .measure(state.title, ui.text_style(TextKind::Heading))
        .min((rest.width - asked_width - spacing.medium).max(0.0));
    let title = Rect::new(rest.x, rest.y, title_width, rest.height);
    let _ = ui.label(title, &Label::new(state.title).kind(TextKind::Heading));
    let beside = Rect::new(title.right() + spacing.medium, rest.y, asked_width, rest.height);
    let _ = ui.label(beside, &Label::new(asked).kind(TextKind::Detail).tone(Tone::Muted));
    intents
}

/// The buttons of the head, from the right.
fn buttons(state: &ExplainState<'_>) -> Vec<(&'static str, Button<'static>, ExplainIntent)> {
    if state.is_asking {
        let stop = Button::secondary(words::STOP).with_icon(crate::icons::STOP);
        return vec![("explain stop", stop, ExplainIntent::Stop)];
    }
    let mut buttons = Vec::new();
    if state.has_words {
        let copy = Button::primary(words::COPY)
            .with_icon(crate::icons::COPY)
            .with_tooltip(words::COPY_TOOLTIP);
        buttons.push(("explain copy", copy, ExplainIntent::Copy));
    }
    if state.failed.is_none() {
        let again = Button::secondary(words::ASK_AGAIN)
            .kind(ButtonKind::Outline)
            .with_icon(crate::icons::READ_AGAIN);
        buttons.push(("explain again", again, ExplainIntent::AskAgain));
    }
    if !state.is_one_commit {
        let other = match state.kind {
            ExplainKind::Changes => words::DRAFT_RELEASE_NOTES,
            ExplainKind::ReleaseNotes => words::EXPLAIN_THEM,
        };
        let other = Button::secondary(other)
            .kind(ButtonKind::Outline)
            .with_icon(crate::icons::DRAFTED);
        buttons.push(("explain other", other, ExplainIntent::AskOther));
    }
    buttons
}
