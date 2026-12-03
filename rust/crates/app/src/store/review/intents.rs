//! What the review page asks of the store: accepting and taking back (`review.accept`, `review.accept-file`,
//! `review.accept-all`, `review.clear`), the choices (`review.choose`), what is shown, the result
//! (`review.show-result`), the write (`review.write`) and what follows it (`review.report`).

use std::sync::Arc;

use model::contract::{Answer, Answers, FeatureId, Target};
use model::review::{FileResolutions, Resolutions, Which};
use views::diff::{DiffFile, DiffTarget, DiffVersion};
use views::review::{ConflictKey, Filter, Report, ReviewIntent};

use super::cards::file_proposals;
use super::{Fingerprinted, ReviewPage, derive, read_again};
use crate::store::message::Effect;
use crate::store::state::State;

/// The operation that writes the accepted resolutions.
pub const WRITE: &str = "review.write";
/// The operation that continues the operation that stopped, once it is built.
pub const CONTINUE: &str = "conflicts.continue-operation";
/// The operation that puts back the conflicts of the files written, once it is built.
pub const RESTORE: &str = "conflicts.restore";
/// The operation that takes one side of a whole file.
pub const TAKE_SIDE: &str = "conflicts.take-side";
/// What **Forget it** runs on a file git resolved as before.
pub const FORGET: &str = "rerere.forget";

/// A choice put in place of what is proposed for a conflict, accepted at once, its card unfolded.
fn record_choice(state: &mut State, key: &ConflictKey, kind: model::review::ChoiceKind) {
    let Some(folder) = state.reviews.page.as_ref().map(|page| page.folder.clone()) else {
        return;
    };
    let known = fingerprinted(key);
    state.reviews.choices.retain(|(_, choice, _)| *choice != known);
    state.reviews.choices.push((folder, known, kind));
    if let Some(page) = state.reviews.page.as_mut() {
        // The other conflicts of the file that are the same get the choice too, and are not accepted by it.
        page.accepted
            .retain(|(path, fingerprint, _)| !(*path == key.path && *fingerprint == key.fingerprint));
        accept(page, key);
        let _ = page.folds.insert(fingerprinted(key), false);
    }
}

/// A conflict by its file and fingerprint.
fn fingerprinted(key: &ConflictKey) -> Fingerprinted {
    (key.path.clone(), key.fingerprint.clone())
}

/// What the review page asks.
pub fn reduce(state: &mut State, intent: ReviewIntent) -> Vec<Effect> {
    if let Some(page) = state.reviews.page.as_mut() {
        super::focus::take(page, &intent);
    }
    match intent {
        ReviewIntent::Open(only) => return super::open(state, only),
        ReviewIntent::TakeSide(path, taken) => return take_side(state, path, taken),
        ReviewIntent::ForgetRecorded(path) => return run(state, FORGET, Target::File(path)),
        ReviewIntent::ShowResult => return show_result(state),
        ReviewIntent::Write => return write(state),
        ReviewIntent::Undo => return undo(state),
        ReviewIntent::Continue => return run(state, CONTINUE, Target::Head),
        ReviewIntent::AskAi(which) => return super::ai::ask(state, which),
        ReviewIntent::StopAi => return super::ai::stop(state),
        ReviewIntent::Hint(target) => return super::blame::hint(state, target),
        ReviewIntent::ShowCommit(commit) => return show_commit(state, commit),
        ReviewIntent::ResolveWithAi(only) => return super::ai::resolve_with_ai(state, only),
        ReviewIntent::AnswerHistory(is_agreed) => return super::history::answer(state, is_agreed),
        ReviewIntent::Layout(layout) => state.reviews.layout = layout,
        ReviewIntent::Widths(widths) => state.reviews.widths = widths,
        ReviewIntent::Choose(key, model::review::ChoiceKind::Written) => super::lines::open_box(state, &key),
        ReviewIntent::Choose(key, kind) => record_choice(state, &key, kind),
        ReviewIntent::WriteLines(commands) => {
            super::lines::write_lines(state, &commands);
            return Vec::new();
        }
        ReviewIntent::CancelLines => state.reviews.lines = None,
        ReviewIntent::UseLines => {
            if let Some(key) = super::lines::use_lines(state) {
                record_choice(state, &key, model::review::ChoiceKind::Written);
            }
        }
        ReviewIntent::DropChoice(key) => {
            let known = fingerprinted(&key);
            state.reviews.choices.retain(|(_, choice, _)| *choice != known);
            state.reviews.written.retain(|(_, written, _)| *written != known);
            if let Some(page) = state.reviews.page.as_mut() {
                page.accepted
                    .retain(|(path, fingerprint, _)| !(*path == key.path && *fingerprint == key.fingerprint));
            }
        }
        ReviewIntent::AcceptSame(key) => super::same::accept_same(state, &key),
        intent => {
            if let Some(page) = state.reviews.page.as_mut() {
                change_page(page, intent);
            }
        }
    }
    derive(state);
    Vec::new()
}

/// The link of a hint: the commit is shown in the timeline as going to a commit does, which loads the history up to
/// it; the page of the review stays open behind the timeline.
fn show_commit(state: &mut State, commit: model::CommitId) -> Vec<Effect> {
    if let Some(page) = state.reviews.page.as_mut() {
        page.hint = None;
    }
    let mut effects = crate::store::pages::show_timeline(state);
    effects.extend(crate::store::search::go_to(state, commit));
    effects
}

/// Accepts a conflict, and no other: folds it, and keeps it in view while **Not accepted** is on.
pub(super) fn accept(page: &mut ReviewPage, key: &ConflictKey) {
    let known = fingerprinted(key);
    let _ = page.accepted.insert(super::same::accepted_key(page, key));
    let _ = page.folds.remove(&known);
    let _ = page.file_folds.remove(&key.path);
    page.report = None;
    if page.filter == Filter::NotAccepted && !page.kept_in_view.contains(key) {
        page.kept_in_view.push(key.clone());
    }
}

/// A change of what the page has accepted, or shows.
fn change_page(page: &mut ReviewPage, intent: ReviewIntent) {
    match intent {
        ReviewIntent::Accept(key) => accept(page, &key),
        ReviewIntent::TakeBack(key) => {
            let known = fingerprinted(&key);
            let _ = page.accepted.remove(&super::same::accepted_key(page, &key));
            let _ = page.folds.remove(&known);
            let _ = page.file_folds.remove(&key.path);
        }
        ReviewIntent::AcceptFile(path) => {
            for key in acceptable(page, Some(&path)) {
                accept(page, &key);
            }
        }
        ReviewIntent::AcceptAll => {
            for key in acceptable(page, None) {
                accept(page, &key);
            }
        }
        ReviewIntent::AcceptRecorded(path, is_accepted) => {
            page.recorded_accepted.retain(|accepted| *accepted != path);
            if is_accepted {
                page.recorded_accepted.push(path);
            }
        }
        ReviewIntent::Clear => {
            page.accepted.clear();
            page.folds.clear();
            page.file_folds.clear();
        }
        ReviewIntent::ToggleSides(key) => toggle(&mut page.sides_shown, fingerprinted(&key)),
        ReviewIntent::ToggleBase(key) => toggle(&mut page.base_shown, fingerprinted(&key)),
        ReviewIntent::Fold(key, is_folded) => {
            let _ = page.folds.insert(fingerprinted(&key), is_folded);
        }
        ReviewIntent::FoldFile(path, is_folded) => {
            let _ = page.file_folds.insert(path, is_folded);
        }
        ReviewIntent::Filter(filter) => {
            page.filter = filter;
            page.kept_in_view.clear();
        }
        ReviewIntent::ShowFile(path) => page.file_shown = path,
        _ => {}
    }
}

/// Adds a conflict to a set, or takes it out.
fn toggle(set: &mut std::collections::BTreeSet<Fingerprinted>, known: Fingerprinted) {
    if !set.remove(&known) {
        let _ = set.insert(known);
    }
}

/// The conflicts of a file, or of the page, whose proposal could be accepted with the others.
fn acceptable(page: &ReviewPage, path: Option<&str>) -> Vec<ConflictKey> {
    page.cards
        .iter()
        .filter(|file| path.is_none_or(|path| path == file.path))
        .flat_map(|file| &file.conflicts)
        .filter(|card| card.is_acceptable_with_others())
        .map(|card| card.key.clone())
        .collect()
}

/// The accepted resolutions of every file of the page.
fn resolutions(state: &State) -> Option<Resolutions> {
    let page = state.reviews.page.as_ref()?;
    let readout = page.readout.as_deref()?;
    let choices: Vec<super::cards::Chosen> = state
        .reviews
        .choices
        .iter()
        .map(|(_, known, kind)| (known.clone(), *kind, super::written_of(state, known).to_vec()))
        .collect();
    let settings = (
        state.settings.features.conflicts_auto_resolve,
        state.settings.features.conflicts_ai,
    );
    let files = readout
        .read
        .files
        .iter()
        .map(|file| {
            let answers = super::ai::answers_of(&state.reviews.questions, &page.folder, &file.path);
            let accepted = file
                .conflicts
                .iter()
                .zip(file_proposals(file, (&choices, &answers), settings))
                .filter(|(conflict, _)| {
                    let nth = super::same::nth_same(file, conflict.index, &conflict.fingerprint);
                    page.accepted
                        .contains(&(file.path.clone(), conflict.fingerprint.clone(), nth))
                })
                .filter_map(|(_, proposal)| proposal)
                .collect();
            FileResolutions {
                path: file.path.clone(),
                text: file.text.clone(),
                conflicts: file.conflicts.len(),
                accepted,
            }
        })
        .collect();
    Some(Resolutions {
        files,
        recorded: page.recorded_accepted.clone(),
    })
}

/// What the report will say once the write ran.
fn report_of(resolutions: &Resolutions, page: &ReviewPage) -> Report {
    let written: Vec<&FileResolutions> = resolutions
        .files
        .iter()
        .filter(|file| !file.accepted.is_empty())
        .collect();
    let others = page
        .readout
        .as_deref()
        .map_or(0, |readout| readout.read.deleted.len() + readout.read.others.len());
    Report {
        conflicts: resolutions.accepted(),
        files: written.len() + resolutions.recorded.len(),
        from_ai: resolutions.from_ai(),
        staged: written.iter().filter(|file| file.is_whole()).count() + resolutions.recorded.len(),
        conflicts_left: written.iter().map(|file| file.conflicts - file.accepted.len()).sum(),
        files_left: resolutions.files.iter().filter(|file| !file.is_whole()).count() + others,
    }
}

/// Runs `review.write` on the accepted resolutions.
fn write(state: &mut State) -> Vec<Effect> {
    let Some(resolutions) = resolutions(state) else {
        return Vec::new();
    };
    let Some(page) = state.reviews.page.as_mut() else {
        return Vec::new();
    };
    page.writing = Some(report_of(&resolutions, page));
    run(state, WRITE, Target::Resolutions(Box::new(resolutions)))
}

/// Runs an operation in the repository of the page.
fn run(state: &mut State, feature: &'static str, target: Target) -> Vec<Effect> {
    run_with(state, (feature, target), Answers::new())
}

/// Runs an operation in the repository of the page, with answers given already.
fn run_with(state: &mut State, (feature, target): (&'static str, Target), answers: Answers) -> Vec<Effect> {
    let Some(page) = state.reviews.page.as_ref() else {
        return Vec::new();
    };
    if features::operation(feature).is_none() {
        return Vec::new();
    }
    let repository = (page.folder.clone(), Arc::clone(&page.repository));
    crate::store::feature::run_in(state, repository, (FeatureId(feature), target), answers)
}

/// **Keep it, with these changes** or **Delete it** on a file deleted on one side: `conflicts.take-side` of that side,
/// which asks first.
fn take_side(state: &mut State, path: String, taken: Which) -> Vec<Effect> {
    let side = match taken {
        Which::Current => "current",
        Which::Incoming => "incoming",
    };
    let answers = Answers::new().with(features::conflicts::SIDE, Answer::Choice(side.to_owned()));
    run_with(state, (TAKE_SIDE, Target::File(path)), answers)
}

/// **Undo** in the report: `conflicts.restore` once it is built, else `undo.last`, which puts back the conflicts of the
/// files written from the journal.
fn undo(state: &mut State) -> Vec<Effect> {
    if let Some(page) = state.reviews.page.as_mut() {
        page.report = None;
    }
    if features::operation(RESTORE).is_some() {
        run(state, RESTORE, Target::Head)
    } else {
        run(state, "undo.last", Target::Head)
    }
}

/// Opens one Diff page with every file that has an accepted resolution: the file on disk beside the file with them in
/// place.
fn show_result(state: &mut State) -> Vec<Effect> {
    let Some(resolutions) = resolutions(state) else {
        return Vec::new();
    };
    let resolved: Vec<(String, String)> = resolutions
        .files
        .iter()
        .filter(|file| !file.accepted.is_empty())
        .filter_map(|file| file.resolved().ok().map(|text| (file.path.clone(), text)))
        .collect();
    if resolved.is_empty() {
        return Vec::new();
    }
    let target = DiffTarget {
        left: DiffVersion::WorkingTree,
        files: resolved.iter().map(|(path, _)| DiffFile::same(path)).collect(),
        right: DiffVersion::Resolved(resolved),
        title: Some(String::from(views::text::review::RESULT_PAGE)),
    };
    crate::store::diff_page::open(state, target)
}

/// Once an operation ended: after `review.write` ran, the report takes the place of the buttons; when it was refused,
/// the page reads its files again.
pub fn ended(state: &mut State, feature: Option<FeatureId>, has_run: bool) -> Vec<Effect> {
    if feature != Some(FeatureId(WRITE)) {
        return Vec::new();
    }
    let Some(page) = state.reviews.page.as_mut() else {
        return Vec::new();
    };
    let writing = page.writing.take();
    if has_run {
        page.report = writing;
        page.accepted.clear();
        page.recorded_accepted.clear();
        page.folds.clear();
        page.file_folds.clear();
        Vec::new()
    } else {
        read_again(state)
    }
}
