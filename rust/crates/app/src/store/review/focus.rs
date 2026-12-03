//! The conflict in focus of the review (`review.keyboard`): the one the keys act on, kept with the page, moved by
//! `F7` and `Shift+F7` and by a button of a card used with the pointer, and following its conflict while the files
//! are read again.

use views::review::{ConflictKey, Focus, ReviewIntent};

use super::ReviewPage;

/// The conflict in focus of a page, and how many times the keys moved the focus.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Focused {
    /// The conflict in focus, when one is.
    pub key: Option<ConflictKey>,
    /// How many times the keys moved the focus: each move brings its conflict into sight once.
    pub moved: u64,
}

impl Focused {
    /// The focus as the page shows it.
    #[must_use]
    pub fn shown(&self) -> Option<Focus<'_>> {
        self.key.as_ref().map(|key| Focus { key, moved: self.moved })
    }
}

/// Takes the focus an intent of the page gives: `F7` and `Shift+F7` put it on a conflict, which is brought into sight,
/// its file unfolded; a button of a card puts it on that card, where it is already in sight.
pub(super) fn take(page: &mut ReviewPage, intent: &ReviewIntent) {
    match intent {
        ReviewIntent::Focus(key) => {
            page.focus.key = Some(key.clone());
            page.focus.moved += 1;
            let is_folded = page.cards.iter().any(|file| file.path == key.path && file.is_folded);
            if is_folded {
                let _ = page.file_folds.insert(key.path.clone(), false);
            }
        }
        ReviewIntent::Accept(key)
        | ReviewIntent::TakeBack(key)
        | ReviewIntent::AcceptSame(key)
        | ReviewIntent::Choose(key, _)
        | ReviewIntent::DropChoice(key)
        | ReviewIntent::ToggleSides(key)
        | ReviewIntent::ToggleBase(key)
        | ReviewIntent::Fold(key, _)
        | ReviewIntent::AskAi(Some(key)) => page.focus.key = Some(key.clone()),
        // What is not asked of one card leaves the focus where it is.
        _ => {}
    }
}

/// Keeps the focus on its conflict once the cards are derived again: on the conflict of its file with its fingerprint
/// when its place among the conflicts of the file changed, and on none once its conflict is gone or no longer shown
/// by the filter and the file chosen.
pub(super) fn follow(page: &mut ReviewPage) {
    let Some(focus) = page.focus.key.take() else {
        return;
    };
    let cards = || page.cards.iter().flat_map(|file| &file.conflicts);
    let found = cards()
        .find(|card| card.key == focus)
        .or_else(|| cards().find(|card| card.key.path == focus.path && card.key.fingerprint == focus.fingerprint));
    page.focus.key = found
        .filter(|card| {
            page.file_shown.as_ref().is_none_or(|path| *path == card.key.path)
                && (card.is_kept_by(page.filter) || page.kept_in_view.contains(&card.key))
        })
        .map(|card| card.key.clone());
}
