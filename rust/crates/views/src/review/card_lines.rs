//! The lines of code of a card (`review.card`): a line of the file or of the base as it is, a line proposed with the
//! bar of where it comes from, and a row of what a side changed.

use model::review::SideRow;
use ui::{Rect, Ui};

use super::ProposedLine;
use super::lines::{Look, code_line, origin_bars};

/// A line of code with no bar, numbered or not.
pub(super) fn plain_line(
    ui: &mut Ui<'_>,
    (row, gutter): (Rect, f32),
    (number, text, color): (Option<usize>, &str, ui::Color),
) {
    let number = number.map_or_default(|number| number.to_string());
    code_line(
        ui,
        row,
        (text, gutter),
        &Look {
            gutter: &number,
            color,
            bars: [None, None],
            tint: None,
        },
    );
}

/// A line proposed, with the bar of where it comes from.
pub(super) fn proposed_line(ui: &mut Ui<'_>, row: Rect, (line, gutter): (&ProposedLine, f32)) {
    let colors = ui.theme().colors;
    let (bars, tint) = origin_bars(ui, line.origin);
    let tint = if line.is_warned {
        Some(colors.warning.with_alpha(40))
    } else {
        tint
    };
    code_line(
        ui,
        row,
        (&line.line.text, gutter),
        &Look {
            gutter: &line.line.number.to_string(),
            color: colors.foreground,
            bars,
            tint,
        },
    );
}

/// A row of what a side changed: the lines alike numbered, those it took out with `-`, those it wrote with `+`.
pub(super) fn side_line(ui: &mut Ui<'_>, row: Rect, (side_row, gutter): (&SideRow, f32)) {
    let colors = ui.theme().colors;
    let plain = Look {
        gutter: "",
        color: colors.foreground,
        bars: [None, None],
        tint: None,
    };
    match side_row {
        SideRow::Same { number, text } => {
            let number = number.to_string();
            code_line(
                ui,
                row,
                (text, gutter),
                &Look {
                    gutter: &number,
                    ..plain
                },
            );
        }
        SideRow::Removed { text, .. } => code_line(
            ui,
            row,
            (text, gutter),
            &Look {
                gutter: "-",
                tint: Some(colors.removed_background),
                ..plain
            },
        ),
        SideRow::Added { text, .. } => code_line(
            ui,
            row,
            (text, gutter),
            &Look {
                gutter: "+",
                tint: Some(colors.added_background),
                ..plain
            },
        ),
    }
}
