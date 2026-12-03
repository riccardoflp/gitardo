//! The hover of the blame of a committed line: the author, the date and time and the summary of its commit, and the
//! links that show it in the timeline, open it as a page and, when the commit has one before it for the file, blame the
//! file as it was before (`blame.file`, `blame.current-line`).

use std::hash::Hash;
use std::time::Duration;

use model::blame::BlameLine;
use model::contract::FeatureId;
use ui::layout::{Area, Insets, inset};
use ui::{Button, ButtonKind, Label, Popover, Rect, TextKind, Tone, Ui};

use super::BlameIntent;
use crate::file_view::FilePageId;
use crate::intent::Intent;
use crate::text::blame as words;

/// How long the pointer rests on the blame of a line before its hover opens.
pub(crate) const REST: Duration = Duration::from_millis(400);

/// How wide the hover is.
const WIDTH: f32 = 380.0;

/// A row of text of a hover.
#[derive(Clone, Copy, Debug)]
pub(crate) struct HoverRow<'a> {
    /// What it says.
    pub text: &'a str,
    /// Its typeface and size.
    pub kind: TextKind,
    /// Its color.
    pub tone: Tone,
}

/// A hover under what the pointer rests on: rows of text, then links, one under the other.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Hover<'a> {
    /// What it opens under, which keeps it open while the pointer is on it.
    pub anchor: Rect,
    /// Its name, for the screen reader.
    pub name: &'a str,
    /// Its rows of text.
    pub rows: &'a [HoverRow<'a>],
    /// Its links, each by what it says.
    pub links: &'a [&'a str],
}

/// What a hover answers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct HoverAnswer {
    /// The link clicked, by its place.
    pub clicked: Option<usize>,
    /// Whether it closes: a link was clicked, the pointer was pressed elsewhere, or it left both the hover and what it
    /// opened under.
    pub is_closed: bool,
}

/// Declares a hover, which stays while the pointer is on it or on what it opened under: the hover of the blame of a
/// line of the File page, and of a line of a conflict in the review (`review.line-blame`).
pub(crate) fn hover(ui: &mut Ui<'_>, key: impl Hash, hover: &Hover<'_>) -> HoverAnswer {
    let theme = *ui.theme();
    let row = theme.sizes.row_height;
    let count = crate::number::float_of_count(hover.rows.len() + hover.links.len());
    let popover = Popover {
        anchor: hover.anchor,
        size: (WIDTH, row * count + 2.0 * theme.sizes.spacing.large),
        name: hover.name,
        side: ui::PopoverSide::Below,
    };
    let answer = ui.popover(key, &popover, |ui, rect, _| {
        let mut area = Area::new(inset(rect, Insets::all(theme.sizes.spacing.large)));
        for said in hover.rows {
            let _ = ui.label(area.top(row), &Label::new(said.text).kind(said.kind).tone(said.tone));
        }
        let mut clicked = None;
        for (index, said) in hover.links.iter().enumerate() {
            let button = Button::secondary(said).kind(ButtonKind::Icon);
            if ui.button(("hover link", index), area.top(row), &button).clicked {
                clicked = Some(index);
            }
        }
        clicked
    });
    let is_left = ui
        .pointer()
        .is_none_or(|point| !answer.rect.contains(point) && !hover.anchor.contains(point));
    HoverAnswer {
        clicked: answer.inner,
        is_closed: answer.inner.is_some() || answer.is_dismissed || (is_left && !answer.is_new),
    }
}

/// The hover of the blame of a line, from 0, under the rectangle of what is beside it: in the column of the blame of the
/// file, with **Open it as a page** and **Blame the file as it was before** under **Show `<short hash>` in the
/// timeline**; at the end of the line of the cursor, with that link alone. Gives what a link asks, and that the hover
/// closes once the pointer leaves both.
pub(super) fn hover_card(
    ui: &mut Ui<'_>,
    (page, line, is_in_column): (FilePageId, usize, bool),
    blamed: &BlameLine,
    anchor: Rect,
) -> Vec<Intent> {
    let BlameLine::Committed(commit) = blamed else {
        return Vec::new();
    };
    let date = crate::text::dates::full_date(commit.author_time.0);
    let shown = words::show_in_timeline(commit.id.short());
    let said = |text, kind, tone| HoverRow { text, kind, tone };
    let rows = [
        said(commit.author.as_str(), TextKind::Heading, Tone::Normal),
        said(date.as_str(), TextKind::Body, Tone::Muted),
        said(commit.summary.as_str(), TextKind::Body, Tone::Normal),
    ];
    let mut links = vec![(shown.as_str(), "blame.reveal-line-commit")];
    if is_in_column {
        links.push((words::OPEN_AS_PAGE, "blame.open-line-commit"));
    }
    if is_in_column && commit.previous.is_some() {
        links.push((words::BLAME_FILE_BEFORE, "blame.previous"));
    }
    let texts: Vec<&str> = links.iter().map(|(text, _)| *text).collect();
    let card = Hover {
        anchor,
        name: words::HOVER,
        rows: &rows,
        links: &texts,
    };
    let answer = hover(ui, ("blame hover", page, line), &card);
    let mut intents = Vec::new();
    if let Some((_, feature)) = answer.clicked.and_then(|index| links.get(index)) {
        intents.push(Intent::Blame(BlameIntent::Run(
            page,
            FeatureId(feature),
            Some(line + 1),
        )));
    }
    if answer.is_closed {
        intents.push(Intent::Blame(BlameIntent::Hover(page, None)));
    }
    intents
}
