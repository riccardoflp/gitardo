//! What the AI is told of the commits of the lines of a conflict as the store keeps it (`ai.history-notice`,
//! `ai.conflict-history`): with `conflicts.aiHistory` on, the first question that would carry them waits until the
//! user was told what is sent and agreed, which is remembered; then each question is given what its commits are
//! read from.

use std::path::Path;

use engine::ai::ConflictRequest;
use views::review::{ConflictKey, HistoryNotice};

use crate::store::message::Effect;
use crate::store::state::State;
use crate::work::ai::{AiWork, HistoryJob};
use crate::work::review::ReviewReadout;

/// What was being asked of the AI when the user had to be told first.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WaitingAsk {
    /// One conflict, or each conflict that has nothing proposed.
    pub which: Option<ConflictKey>,
}

/// Whether the questions say the commits of the lines: `blame.ignoreWhitespaceAndMoves` when they do, with
/// `conflicts.aiHistory` on.
pub(super) fn is_sent(state: &State) -> Option<bool> {
    let features = &state.settings.features;
    features
        .conflicts_ai_history
        .then_some(features.blame.ignores_whitespace)
}

/// Whether a question to the AI waits for the user to be told what is sent of the commits: with
/// `conflicts.aiHistory` on, until it was agreed to once. What was being asked is kept, and asked on **Send**.
pub(super) fn waits_to_be_told(state: &mut State, which: Option<&ConflictKey>) -> bool {
    if !state.settings.features.conflicts_ai_history || state.persisted.ai_history.is_agreed() {
        return false;
    }
    state.reviews.history_asking = Some(WaitingAsk { which: which.cloned() });
    true
}

/// The answer to what is sent of the commits: **Send** is remembered and asks what was being asked; anything else
/// asks nothing and remembers nothing.
pub(super) fn answer(state: &mut State, is_agreed: bool) -> Vec<Effect> {
    let Some(waiting) = state.reviews.history_asking.take() else {
        return Vec::new();
    };
    if !is_agreed {
        return Vec::new();
    }
    state.persisted.ai_history = crate::persisted::agreed::Agreement::Agreed;
    let mut effects = vec![Effect::WritePersisted(state.persisted.clone())];
    effects.extend(super::ai::ask(state, waiting.which));
    effects
}

/// The question that says what is sent, while it waits for its answer.
#[must_use]
pub fn notice(state: &State) -> Option<HistoryNotice> {
    state.reviews.history_asking.as_ref().map(|_| HistoryNotice)
}

/// The question about a conflict with what its commits are read from, on the thread of the question; without, when
/// the page does not know the conflict any more.
pub(super) fn work(
    readout: &ReviewReadout,
    (folder, key): (&Path, &ConflictKey),
    (request, ignores_whitespace): (ConflictRequest, bool),
) -> AiWork {
    let found = readout
        .read
        .files
        .iter()
        .zip(&readout.places)
        .find(|(file, _)| file.path == key.path)
        .and_then(|(file, places)| {
            file.conflicts
                .iter()
                .zip(places)
                .find(|(conflict, _)| conflict.fingerprint == key.fingerprint)
        });
    match found {
        Some((conflict, places)) => AiWork::ConflictWithHistory(
            request,
            Box::new(HistoryJob {
                folder: folder.to_path_buf(),
                path: key.path.clone(),
                conflict: conflict.clone(),
                places: places.clone(),
                ignores_whitespace,
            }),
        ),
        None => AiWork::Conflict(request),
    }
}
