//! The answer of the page of an explanation: the Markdown as it comes, the model that wrote it once it is whole, and
//! a failure in the colors of an error with **Try again**; scrolled.

use ui::layout::{Align, place};
use ui::{AccessRole, Button, Label, Point, Rect, TextKind, Tone, Ui};

use super::{ExplainIntent, ExplainState};
use crate::file_view::{draw_markdown, lay_out_markdown};
use crate::intent::Intent;
use crate::text::explain as words;

/// The key of the scroll area.
const SCROLL: &str = "explain answer";

/// The answer over the rectangle its caller clipped it to: *Waiting for the first words…* until they come, then the
/// answer; under a whole answer, the model that wrote it; under what there is, the failure and **Try again**.
pub(super) fn answer_view(state: &ExplainState<'_>, ui: &mut Ui<'_>) -> Vec<Intent> {
    let rect = ui.current_clip();
    let theme = *ui.theme();
    let spacing = theme.sizes.spacing;
    let width = (rect.width - theme.sizes.scrollbar - spacing.small).max(1.0);
    let style = ui.text_style(TextKind::Body);
    let laid = state.has_words.then(|| lay_out_markdown(state.answer, ui, width));
    let is_waiting = state.is_asking && state.sent.is_some() && !state.has_words;
    let written = state.model.map(words::written_by);
    let written_height = written
        .as_ref()
        .map(|text| lines_height(ui, text, TextKind::Detail, width));
    let failure_height = state
        .failed
        .map(|failed| lines_height(ui, failed, TextKind::Body, width - 2.0 * spacing.large) + 2.0 * spacing.medium);
    let _ = style;
    let mut total = laid.as_ref().map_or(0.0, |laid| laid.height() + spacing.medium);
    if is_waiting {
        total += theme.sizes.row_height;
    }
    total += written_height.map_or(0.0, |height| height + spacing.medium);
    total += failure_height.map_or(0.0, |height| height + spacing.small + theme.sizes.control_height);
    let _ = ui.scroll_to_once(SCROLL, state.reveal, 0.0);
    let mut intents = Vec::new();
    ui.region(SCROLL, (rect, AccessRole::Region, words::ANSWER), |ui| {
        let (_, asked) = ui.scroll_area(SCROLL, rect, (rect.width, total), |ui, content| {
            let mut asked = Vec::new();
            let mut top = content.y;
            if let Some(laid) = &laid {
                let clicked = draw_markdown(laid, "explain markdown", ui, Point::new(content.x, top));
                asked.extend(
                    clicked
                        .into_iter()
                        .map(|link| Intent::Explain(ExplainIntent::OpenLink(link))),
                );
                top += laid.height() + spacing.medium;
            }
            if is_waiting {
                let line = Rect::new(content.x, top, width, theme.sizes.row_height);
                let _ = ui.label(line, &Label::new(words::WAITING).tone(Tone::Muted));
                top += theme.sizes.row_height;
            }
            if let (Some(written), Some(height)) = (&written, written_height) {
                let lines = Rect::new(content.x, top, width, height);
                let _ = ui.paragraph(lines, written, (TextKind::Detail, Tone::Muted));
                top += height + spacing.medium;
            }
            if let (Some(failed), Some(height)) = (state.failed, failure_height) {
                let frame = Rect::new(content.x, top, width, height);
                crate::help::draw_failure(ui, frame, failed);
                asked.extend(try_again(
                    ui,
                    Rect::new(content.x, frame.bottom() + spacing.small, width, 0.0),
                ));
            }
            asked
        });
        intents.extend(asked);
    });
    intents
}

/// The height some text takes once wrapped in a width.
fn lines_height(ui: &Ui<'_>, text: &str, kind: TextKind, width: f32) -> f32 {
    let style = ui.text_style(kind);
    let count = ui.fonts().wrap(text, style, width.max(1.0)).len().max(1);
    crate::number::float_of_count(count) * ui.line_height(style)
}

/// **Try again**, at the left of a row that starts at a place.
fn try_again(ui: &mut Ui<'_>, row: Rect) -> Vec<Intent> {
    let button = Button::secondary(words::TRY_AGAIN).with_icon(crate::icons::READ_AGAIN);
    let (width, height) = ui.button_size(&button);
    let cell = place(
        Rect::new(row.x, row.y, row.width, ui.theme().sizes.control_height),
        (width, height),
        (Align::Start, Align::Center),
    );
    if ui.button("explain try again", cell, &button).clicked {
        return vec![Intent::Explain(ExplainIntent::AskAgain)];
    }
    Vec::new()
}
