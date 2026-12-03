//! The commits of each week of the Insights page, as bars: one for each week of the span, or for a few weeks when
//! they are many (`insights.week-bars`), oldest at the left, as high as its commits against the bar with most.

use model::insights::{WeekBar, week_date};
use ui::layout::Align;
use ui::{AccessRole, Description, Label, Rect, Sense, TextKind, Tone, Ui};

use crate::number::float_of_count;
use crate::text::insights as words;

/// A count of commits as a length.
fn length(commits: u32) -> f32 {
    float_of_count(usize::try_from(commits).unwrap_or(usize::MAX))
}

/// The bars, over a rectangle; the pointer on one says its week and its commits.
pub(super) fn bars(ui: &mut Ui<'_>, rect: Rect, weeks: &[WeekBar]) {
    let most = weeks.iter().map(|bar| bar.commits).max().unwrap_or(0).max(1);
    let theme = *ui.theme();
    let step = rect.width / float_of_count(weeks.len().max(1));
    let width = (step - theme.sizes.border).max(theme.sizes.border);
    for (index, bar) in weeks.iter().enumerate() {
        let column = Rect::new(rect.x + step * float_of_count(index), rect.y, step, rect.height);
        let id = ui.id(("insights week", index));
        let response = ui.interact(id, column, Sense::HOVER);
        let said = words::week(bar);
        ui.describe(id, column, &Description::new(AccessRole::Label, &said));
        ui.tooltip(&response, &said);
        if response.contains_pointer {
            ui.fill_rect(column, theme.colors.list_hover);
        }
        let (height, color) = if bar.commits == 0 {
            (theme.sizes.border, theme.colors.border)
        } else {
            let part = length(bar.commits) / length(most);
            ((rect.height * part).max(theme.sizes.border * 2.0), theme.colors.accent)
        };
        ui.fill_rect(Rect::new(column.x, rect.bottom() - height, width, height), color);
    }
}

/// Under the bars, the day the first week starts on at the left and the day the last one starts on at the right.
pub(super) fn axis(ui: &mut Ui<'_>, rect: Rect, weeks: &[WeekBar]) {
    let (Some(first), Some(last)) = (weeks.first(), weeks.last()) else {
        return;
    };
    let small = |text: &str, align: Align, ui: &mut Ui<'_>| {
        let label = Label::new(text).kind(TextKind::Small).tone(Tone::Muted).align(align);
        let _ = ui.label(rect, &label);
    };
    small(&week_date(first.start), Align::Start, ui);
    if weeks.len() > 1 {
        small(&week_date(last.start), Align::End, ui);
    }
}
