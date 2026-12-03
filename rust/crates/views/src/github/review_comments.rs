//! The mark of the review comments on a line (`github.review-comments`): a small speech bubble beside the number of
//! a line a thread of the pull request of the branch checked out is on, whose hint says what was written; a click
//! opens the thread on GitHub. Nothing else can be done to a thread here.

use model::github::{PlacedThread, ReviewComments, ReviewThread, ShownVersion, ThreadSide};
use ui::layout::{Align, place};
use ui::{AccessRole, Description, Point, Rect, Sense, Tone, Ui};

use crate::diff::DiffVersion;
use crate::intent::Intent;
use crate::text::github as words;

/// How wide the bubble is.
const WIDTH: f32 = 11.0;
/// How tall the bubble is, its tail included.
const HEIGHT: f32 = 11.0;
/// How tall the tail of the bubble is.
const TAIL: f32 = 3.0;
/// The radius of the corners of the bubble.
const CORNER: f32 = 2.5;

/// The mark of a line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReviewMarks<'a> {
    /// The threads on the line, in the order GitHub gave; with none, nothing is drawn.
    pub threads: &'a [&'a ReviewThread],
    /// The page, the row and the side of the line, which tell its mark from the others.
    pub key: (u64, usize, ThreadSide),
}

impl ReviewMarks<'_> {
    /// Its hint: each thread, with whether it is resolved or outdated, and each of its comments.
    #[must_use]
    pub fn hint(&self) -> String {
        words::review_hint(self.threads)
    }

    /// Whether every thread of the line is resolved: the mark is muted.
    #[must_use]
    pub fn is_resolved(&self) -> bool {
        self.threads.iter().all(|thread| thread.is_resolved)
    }
}

/// The mark at the start of the rectangle its caller clipped it to: a speech bubble in the accent color, muted when
/// every thread of the line is resolved, with the hint of the threads; a click opens the first thread on GitHub, at
/// its first comment. It is drawn over the row and takes the pointer before the row does.
///
/// Feature: github.review-comments
pub fn review_comments_view(state: &ReviewMarks<'_>, ui: &mut Ui<'_>) -> Vec<Intent> {
    let Some(first) = state.threads.first() else {
        return Vec::new();
    };
    let rect = ui.current_clip();
    let mark = place(rect, (WIDTH, HEIGHT), (Align::Start, Align::Center));
    let id = ui.id(("review comments", state.key));
    let response = ui.interact_above(id, mark, Sense::CLICK | Sense::HOVER);
    let tone = if state.is_resolved() { Tone::Muted } else { Tone::Accent };
    bubble(ui, mark, tone);
    let hint = state.hint();
    ui.describe(id, mark, &Description::new(AccessRole::Button, &hint));
    ui.tooltip(&response, &hint);
    match first.comments.first() {
        Some(comment) if response.clicked => vec![Intent::OpenUrl(comment.url.clone())],
        _ => Vec::new(),
    }
}

/// A speech bubble: a rounded box with a small tail under its left corner.
fn bubble(ui: &mut Ui<'_>, rect: Rect, tone: Tone) {
    let color = tone.color(ui.theme());
    let body = Rect::new(rect.x, rect.y, rect.width, rect.height - TAIL);
    ui.fill_rounded_rect(body, CORNER, color);
    let left = rect.x + CORNER;
    let mut path = ui::Path::new();
    let _ = path
        .move_to(Point::new(left, body.bottom() - 1.0))
        .line_to(Point::new(left, rect.bottom()))
        .line_to(Point::new(left + TAIL + 1.0, body.bottom() - 1.0))
        .close();
    ui.fill_path(path, color, ui::FillRule::NonZero);
}

/// A version of a Diff page as the places of the threads need to know it.
pub(crate) fn shown_version(version: &DiffVersion) -> ShownVersion<'_> {
    match version {
        DiffVersion::Head | DiffVersion::Index | DiffVersion::WorkingTree => ShownVersion::Live,
        DiffVersion::Commit { commit, .. } => ShownVersion::Commit(commit),
        DiffVersion::Empty | DiffVersion::Base | DiffVersion::Resolved(_) | DiffVersion::Marked => ShownVersion::Other,
    }
}

/// The threads placed on a line of a side, in order.
pub(crate) fn threads_on<'a>(
    review: &'a ReviewComments,
    placed: &[PlacedThread],
    (side, line): (ThreadSide, usize),
) -> Vec<&'a ReviewThread> {
    placed
        .iter()
        .filter(|placed| placed.side == side && placed.line == line)
        .filter_map(|placed| review.threads.get(placed.thread))
        .collect()
}
