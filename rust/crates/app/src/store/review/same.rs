//! The conflicts of the review that are the same (`review.same`): which of them each card names, which of the same
//! conflicts of its file a conflict is, which keeps what is accepted of one conflict alone (`review.accept`), and
//! **Accept all N**, which gives the resolution of a card to the others and accepts them (`review.accept-same`).

use std::path::Path;

use model::review::{ProposalSource, ReviewFile, same_conflicts};
use views::review::{ConflictCard, ConflictKey, FileCards, SameConflict};

use super::{Accepted, Fingerprinted, ReviewPage, Reviews};
use crate::persisted::same_folder;
use crate::store::state::State;

/// Which of the conflicts of its file with its fingerprint a conflict is, from 0: a conflict resolved above it does
/// not change it, as it would its place among all the conflicts of the file.
#[must_use]
pub fn nth_same(file: &ReviewFile, index: usize, fingerprint: &str) -> usize {
    file.conflicts
        .iter()
        .filter(|conflict| conflict.index < index && conflict.fingerprint == fingerprint)
        .count()
}

/// What a conflict is accepted by: its file, its fingerprint, and which of the same conflicts of the file it is.
#[must_use]
pub fn accepted_key(page: &ReviewPage, key: &ConflictKey) -> Accepted {
    let nth = page
        .readout
        .as_deref()
        .and_then(|readout| readout.read.files.iter().find(|file| file.path == key.path))
        .map_or(0, |file| nth_same(file, key.index, &key.fingerprint));
    (key.path.clone(), key.fingerprint.clone(), nth)
}

/// Whether a conflict of a file is accepted, itself and not another of the file that is the same.
pub(super) fn is_accepted(page: &ReviewPage, file: &ReviewFile, key: &ConflictKey) -> bool {
    let nth = nth_same(file, key.index, &key.fingerprint);
    page.accepted
        .contains(&(key.path.clone(), key.fingerprint.clone(), nth))
}

/// Says on each card which other conflicts of the page are the same.
pub(super) fn name_same(files: &mut [FileCards]) {
    let fingerprints: Vec<Vec<&str>> = files
        .iter()
        .map(|file| {
            file.conflicts
                .iter()
                .map(|card| card.key.fingerprint.as_str())
                .collect()
        })
        .collect();
    let named: Vec<Vec<Vec<SameConflict>>> = same_conflicts(&fingerprints)
        .into_iter()
        .map(|file| {
            file.into_iter()
                .map(|places| {
                    places
                        .into_iter()
                        .filter_map(|place| files.get(place.file)?.conflicts.get(place.conflict))
                        .map(|card| SameConflict {
                            key: card.key.clone(),
                            line: card.line,
                            is_accepted: card.is_accepted,
                        })
                        .collect()
                })
                .collect()
        })
        .collect();
    for (file, same) in files.iter_mut().zip(named) {
        for (card, same) in file.conflicts.iter_mut().zip(same) {
            card.same = same;
        }
    }
}

/// The card of a conflict of the page.
fn card_of<'a>(page: &'a ReviewPage, key: &ConflictKey) -> Option<&'a ConflictCard> {
    page.cards
        .iter()
        .flat_map(|file| &file.conflicts)
        .find(|card| card.key == *key)
}

/// **Accept all N** on a card: each conflict that is the same gets the resolution of the card, then the conflict of
/// the card and each of the others that has a proposal without a warning are accepted. Nothing for a card with
/// nothing proposed, with a warning, or whose conflict is the same as no other.
pub(super) fn accept_same(state: &mut State, key: &ConflictKey) {
    let Some(page) = state.reviews.page.as_ref() else {
        return;
    };
    let Some(card) = card_of(page, key) else {
        return;
    };
    let Some(proposal) = card.proposal.as_ref().filter(|proposal| proposal.warnings.is_empty()) else {
        return;
    };
    if card.same.is_empty() {
        return;
    }
    let (folder, source) = (page.folder.clone(), proposal.source.clone());
    let mut all: Vec<ConflictKey> = card.same.iter().map(|same| same.key.clone()).collect();
    give(&mut state.reviews, &folder, (key, &source), &all);
    super::derive(state);
    all.push(key.clone());
    let Some(page) = state.reviews.page.as_mut() else {
        return;
    };
    let plain: Vec<ConflictKey> = all
        .into_iter()
        .filter(|key| {
            card_of(page, key)
                .and_then(|card| card.proposal.as_ref())
                .is_some_and(|proposal| proposal.warnings.is_empty())
        })
        .collect();
    for key in plain {
        super::intents::accept(page, &key);
    }
}

/// Gives the resolution of a conflict to the same conflict of other files: a choice is made on each too, with the
/// lines written for it; an answer of the AI is kept for the file of each too; and a choice or an answer each had
/// gives way. In its own file the conflict shares them already, kept by file and fingerprint.
fn give(reviews: &mut Reviews, folder: &Path, (from, source): (&ConflictKey, &ProposalSource), others: &[ConflictKey]) {
    let known: Fingerprinted = (from.path.clone(), from.fingerprint.clone());
    let written = reviews
        .written
        .iter()
        .find(|(known_folder, other, _)| same_folder(known_folder, folder) && *other == known)
        .map(|(_, _, lines)| lines.clone());
    let answers = &mut reviews.questions.answers;
    let answer = answers
        .iter()
        .find(|(known_folder, path, answer)| {
            same_folder(known_folder, folder) && *path == from.path && answer.fingerprint == from.fingerprint
        })
        .map(|(_, _, answer)| answer.clone());
    for other in others.iter().filter(|other| other.path != from.path) {
        let theirs: Fingerprinted = (other.path.clone(), other.fingerprint.clone());
        reviews
            .choices
            .retain(|(known_folder, choice, _)| !(same_folder(known_folder, folder) && *choice == theirs));
        reviews
            .written
            .retain(|(known_folder, lines, _)| !(same_folder(known_folder, folder) && *lines == theirs));
        match source {
            ProposalSource::Choice(kind) => {
                reviews.choices.push((folder.to_path_buf(), theirs.clone(), *kind));
                if let Some(lines) = &written {
                    reviews.written.push((folder.to_path_buf(), theirs, lines.clone()));
                }
            }
            ProposalSource::Ai { .. } => {
                let Some(answer) = &answer else {
                    continue;
                };
                answers.retain(|(known_folder, path, kept)| {
                    !(same_folder(known_folder, folder) && *path == other.path && kept.fingerprint == other.fingerprint)
                });
                answers.push((folder.to_path_buf(), other.path.clone(), answer.clone()));
            }
            // The rules propose for the same lines what they propose here.
            ProposalSource::Rules(_) => {}
        }
    }
}
