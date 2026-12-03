//! The marks of the review comments on the lines of the diffs of the page of a commit (`github.review-comments`):
//! beside the number a line has before, or after, when a thread of the pull request of the branch checked out is on
//! it.

use model::commit_page::DiffLine;
use model::github::{CommentPlaces, ShownVersion, ThreadSide, place_review_comments};
use ui::{Rect, TextKind, Ui};

use super::rows::Page;
use crate::github::{ReviewMarks, review_comments_view, threads_on};
use crate::intent::Intent;

/// The marks of a line of the diff of a file: one beside each of its two numbers that has a thread on it.
pub(super) fn marks(ui: &mut Ui<'_>, page: &Page<'_>, (row, file, line): (&ui::Row, usize, &DiffLine)) -> Vec<Intent> {
    let Some(review) = page.state.review.filter(|review| !review.threads.is_empty()) else {
        return Vec::new();
    };
    let (Some(patch), Some(commit)) = (page.patch(file), page.data.detail.id.as_ref()) else {
        return Vec::new();
    };
    let before = page.data.detail.parents.first();
    let versions = (
        before.map_or(ShownVersion::Other, ShownVersion::Commit),
        ShownVersion::Commit(commit),
    );
    let old_path = patch.original_path.as_deref().unwrap_or(&patch.path);
    let column = ui.measure("00000", ui.text_style(TextKind::Code)) + ui.theme().sizes.spacing.medium;
    let sides = [
        (ThreadSide::Old, line.before, 0.0),
        (ThreadSide::New, line.after, column),
    ];
    let mut intents = Vec::new();
    for (side, number, offset) in sides {
        let Some(number) = number else {
            continue;
        };
        let text = line.text.as_str();
        let line_text = |asked: ThreadSide, asked_line: usize| (asked == side && asked_line == number).then_some(text);
        let placed = place_review_comments(&CommentPlaces {
            review,
            versions,
            paths: (old_path, &patch.path),
            line_text: &line_text,
        });
        let threads = threads_on(review, &placed, (side, number));
        if threads.is_empty() {
            continue;
        }
        let cell = Rect::new(row.rect.x + offset, row.rect.y, column, row.rect.height);
        let marks = ReviewMarks {
            threads: &threads,
            key: (page.state.id.0, row.index, side),
        };
        intents.extend(ui.clip(cell, |ui| review_comments_view(&marks, ui)));
    }
    intents
}
