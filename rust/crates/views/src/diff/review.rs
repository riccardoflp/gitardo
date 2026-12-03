//! The marks of the review comments on the rows of a Diff page (`github.review-comments`): beside the number of a
//! line of either side that a thread of the pull request of the branch checked out is on.

use model::diff::AlignedRow;
use model::github::{CommentPlaces, ThreadSide, place_review_comments};
use ui::{Rect, Ui};

use super::columns::Columns;
use super::{DiffPageState, DiffText};
use crate::github::{ReviewMarks, review_comments_view, shown_version, threads_on};
use crate::intent::Intent;

/// The marks of a row of a file: one on each side whose line has a thread on it.
pub(super) fn marks(
    ui: &mut Ui<'_>,
    state: &DiffPageState<'_>,
    (file, text, aligned): (usize, &DiffText, &AlignedRow),
    (row, columns): (&ui::Row, &Columns),
) -> Vec<Intent> {
    let Some(review) = state.review.filter(|review| !review.threads.is_empty()) else {
        return Vec::new();
    };
    let Some(paths) = state.files.get(file) else {
        return Vec::new();
    };
    let sides = [
        (ThreadSide::Old, aligned.left.as_ref(), columns.left),
        (ThreadSide::New, aligned.right.as_ref(), columns.right),
    ];
    let mut intents = Vec::new();
    for (side, line, column) in sides {
        let Some(line) = line else {
            continue;
        };
        let number = line.line + 1;
        let shown = match side {
            ThreadSide::Old => text.left_line(line.line),
            ThreadSide::New => text.right_line(line.line),
        };
        let line_text = |asked: ThreadSide, asked_line: usize| (asked == side && asked_line == number).then_some(shown);
        let placed = place_review_comments(&CommentPlaces {
            review,
            versions: (shown_version(state.versions.0), shown_version(state.versions.1)),
            paths: (&paths.left, &paths.right),
            line_text: &line_text,
        });
        let threads = threads_on(review, &placed, (side, number));
        if threads.is_empty() {
            continue;
        }
        let cell = Rect::new(column.x, row.rect.y, column.width, row.rect.height);
        let marks = ReviewMarks {
            threads: &threads,
            key: (state.id.0, row.index, side),
        };
        intents.extend(ui.clip(cell, |ui| review_comments_view(&marks, ui)));
    }
    intents
}
