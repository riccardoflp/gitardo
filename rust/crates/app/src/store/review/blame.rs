//! The blame of the lines of the conflicts as the review page keeps it (`review.line-blame`): the line whose hint is
//! open, and for each conflict and version of its file the blame of its lines, read with one `git blame` the first
//! time the pointer rests on one of them and kept while the page is open. A blame read against another `HEAD`, other
//! places or another `blame.ignoreWhitespaceAndMoves` is read again when it is next wanted.

use std::path::PathBuf;
use std::sync::Arc;

use git::read::blame::{BlameLinesRequest, Whitespace};
use model::CommitId;
use model::blame::{BlameCommit, BlameLine, BlamedLine, ago};
use model::review::{
    BlamePlace, BlamePlaces, LineSpot, Paired, ReviewConflict, ShownSide, Version, Which, column_spots, proposed_spot,
    row_spots,
};
use views::review::{CardSpots, ConflictCard, HintBlame, HintTarget, ShownHint};

use super::ReviewPage;
use crate::store::message::{Effect, JobId, JobKind};
use crate::store::state::State;

/// The blame of the lines of a conflict in the commit of one version of its file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VersionBlame {
    /// Where the lines blamed are in the commit.
    pub place: BlamePlace,
    /// The commit checked out when it was asked for.
    pub head: Option<CommitId>,
    /// Whether whitespace and moved lines were ignored.
    pub ignores_whitespace: bool,
    /// The read running.
    pub job: Option<JobId>,
    /// Who last changed each line of the place, from its first, once read: none for a line git said nothing of, or
    /// that the commit has otherwise than it is shown.
    pub lines: Option<Vec<Option<Arc<BlameCommit>>>>,
}

/// The conflict of a file and a version of it: what one `git blame` is kept by.
pub type BlameKey = (String, String, Version);

/// Which line of which version each line of a card is, for those a commit has.
pub(super) fn spots(
    conflict: &ReviewConflict,
    places: &BlamePlaces,
    card: &ConflictCard,
    first_file_line: usize,
) -> CardSpots {
    let in_a_commit = |spot: Option<LineSpot>| spot.filter(|spot| places.line(*spot).is_some());
    let column = |side: Which, count: usize| -> Vec<Option<LineSpot>> {
        let shown = ShownSide { first_file_line, count };
        column_spots(conflict, side, shown)
            .into_iter()
            .map(in_a_commit)
            .collect()
    };
    let rows = |side: Which, diff: &model::review::SideDiff| -> Vec<Option<LineSpot>> {
        row_spots(side, &diff.rows)
            .into_iter()
            .map(|spot| in_a_commit(Some(spot)))
            .collect()
    };
    let proposed = card.proposal.iter().flat_map(|proposal| {
        proposal
            .lines
            .iter()
            .zip(proposal.from_current.iter().zip(&proposal.to_incoming))
            .map(|(line, (from_current, to_incoming))| {
                let paired = Paired {
                    text: &line.line.text,
                    origin: line.origin,
                    from_current: *from_current,
                    to_incoming: *to_incoming,
                };
                in_a_commit(proposed_spot(conflict, &paired, first_file_line))
            })
    });
    let base = card.base.iter().flat_map(|base| {
        (0..base.len()).map(|index| {
            in_a_commit(Some(LineSpot {
                version: Version::Base,
                index,
            }))
        })
    });
    CardSpots {
        proposed: proposed.collect(),
        current: column(Which::Current, card.current.lines.len()),
        incoming: column(Which::Incoming, card.incoming.lines.len()),
        current_rows: rows(Which::Current, &card.side_diffs.0),
        incoming_rows: rows(Which::Incoming, &card.side_diffs.1),
        base: base.collect(),
    }
}

/// The commit checked out in the repository of the page.
fn head_of(page: &ReviewPage) -> Option<CommitId> {
    page.repository.head.commit.clone()
}

/// The card of a conflict of the page.
fn card_of<'a>(page: &'a ReviewPage, target: &HintTarget) -> Option<&'a ConflictCard> {
    page.cards
        .iter()
        .flat_map(|file| &file.conflicts)
        .find(|card| card.key == target.key)
}

/// The conflict of a file of the page by its fingerprint, with where its lines are in the commits.
fn conflict_of<'a>(
    page: &'a ReviewPage,
    path: &str,
    fingerprint: &str,
) -> Option<(&'a ReviewConflict, &'a BlamePlaces)> {
    let readout = page.readout.as_deref()?;
    let (file, places) = readout
        .read
        .files
        .iter()
        .zip(&readout.places)
        .find(|(file, _)| file.path == path)?;
    file.conflicts
        .iter()
        .zip(places)
        .find(|(conflict, _)| conflict.fingerprint == fingerprint)
}

/// The spot of the line of a hint, and the place of its version in the commits.
fn placed<'a>(page: &'a ReviewPage, target: &HintTarget) -> Option<(LineSpot, &'a BlamePlace)> {
    let spot = card_of(page, target)?.spots.of(target.line)?;
    let (_, places) = conflict_of(page, &target.key.path, &target.key.fingerprint)?;
    Some((spot, places.of(spot.version)?))
}

/// The blame kept for a place, when it was asked for with the same commit checked out and the same setting.
fn kept<'a>(
    page: &'a ReviewPage,
    key: &BlameKey,
    (place, ignores_whitespace): (&BlamePlace, bool),
) -> Option<&'a VersionBlame> {
    page.blames.get(key).filter(|blame| {
        blame.place == *place && blame.head == head_of(page) && blame.ignores_whitespace == ignores_whitespace
    })
}

/// The pointer rested on a line of a conflict, or left it: its hint is open, or none is; the blame of the lines of
/// that conflict in that version is read when it is not kept yet.
pub(super) fn hint(state: &mut State, target: Option<HintTarget>) -> Vec<Effect> {
    let ignores_whitespace = state.settings.features.blame.ignores_whitespace;
    let Some(page) = state.reviews.page.as_mut() else {
        return Vec::new();
    };
    page.hint.clone_from(&target);
    let Some(target) = target else {
        return Vec::new();
    };
    let Some((spot, place)) = placed(page, &target) else {
        return Vec::new();
    };
    let key: BlameKey = (target.key.path.clone(), target.key.fingerprint.clone(), spot.version);
    if kept(page, &key, (place, ignores_whitespace)).is_some() {
        return Vec::new();
    }
    let place = place.clone();
    let request = BlameLinesRequest {
        path: PathBuf::from(&target.key.path),
        first: place.first_line,
        last: place.last_line(),
        whitespace: if ignores_whitespace {
            Whitespace::IgnoredWithMoves
        } else {
            Whitespace::Counted
        },
        revision: place.revision.clone(),
    };
    let (folder, head) = (page.folder.clone(), head_of(page));
    let replaced = page.blames.remove(&key).and_then(|blame| blame.job);
    let job = crate::store::workspace::start_job(state, JobKind::ReadLinesBlame { folder, request });
    let blame = VersionBlame {
        place,
        head,
        ignores_whitespace,
        job: Some(job.id),
        lines: None,
    };
    if let Some(page) = state.reviews.page.as_mut() {
        let _ = page.blames.insert(key, blame);
    }
    let mut effects = Vec::new();
    if let Some(replaced) = replaced {
        let _cancelled = state.jobs.remove(&replaced);
        effects.push(Effect::Cancel(replaced));
    }
    effects.push(Effect::Start(job));
    effects
}

/// Takes the blame of the lines of a conflict: each line is given its commit when the commit has it as the conflict
/// shows it, the spaces at the ends aside. A read that failed leaves every line without a blame; the read of a page
/// closed meanwhile, or of a blame no longer kept, is dropped.
pub fn lines_blame_read(state: &mut State, job: JobId, result: Result<Vec<BlamedLine>, String>) -> Vec<Effect> {
    let _finished = state.jobs.remove(&job);
    let Some(page) = state.reviews.page.as_mut() else {
        return Vec::new();
    };
    let Some(key) = page
        .blames
        .iter()
        .find(|(_, blame)| blame.job == Some(job))
        .map(|(key, _)| key.clone())
    else {
        return Vec::new();
    };
    let blamed = result.unwrap_or_default();
    let shown: Vec<String> = conflict_of(page, &key.0, &key.1)
        .and_then(|(conflict, _)| conflict.version_lines(key.2))
        .map(<[String]>::to_vec)
        .unwrap_or_default();
    if let Some(blame) = page.blames.get_mut(&key) {
        let lines = (0..blame.place.count)
            .map(|index| {
                let line = blamed.get(index)?;
                let text = shown.get(blame.place.first_index + index)?;
                match &line.blame {
                    Some(BlameLine::Committed(commit)) if line.text.trim() == text.trim() => Some(Arc::clone(commit)),
                    _ => None,
                }
            })
            .collect();
        blame.job = None;
        blame.lines = Some(lines);
    }
    Vec::new()
}

/// Forgets the blames of the conflicts the page no longer has, and the hint of a line of one of them.
pub(super) fn prune(page: &mut ReviewPage) {
    let known: Vec<(String, String)> = page
        .readout
        .as_deref()
        .map(|readout| {
            readout
                .read
                .files
                .iter()
                .flat_map(|file| {
                    file.conflicts
                        .iter()
                        .map(|conflict| (file.path.clone(), conflict.fingerprint.clone()))
                })
                .collect()
        })
        .unwrap_or_default();
    let is_known = |path: &str, fingerprint: &str| {
        known
            .iter()
            .any(|(known_path, known)| known_path == path && known == fingerprint)
    };
    page.blames
        .retain(|(path, fingerprint, _), _| is_known(path, fingerprint));
    if page
        .hint
        .as_ref()
        .is_some_and(|hint| !is_known(&hint.key.path, &hint.key.fingerprint))
    {
        page.hint = None;
    }
}

/// The hint open on a line, with who last changed the line once its blame is read, the dates said from a moment, in
/// seconds since 1970.
pub(super) fn shown_hint(state: &State, now: i64) -> Option<ShownHint> {
    let page = state.reviews.page.as_ref()?;
    let target = page.hint.clone()?;
    let ignores_whitespace = state.settings.features.blame.ignores_whitespace;
    let commit = placed(page, &target).and_then(|(spot, place)| {
        let key: BlameKey = (target.key.path.clone(), target.key.fingerprint.clone(), spot.version);
        let blame = kept(page, &key, (place, ignores_whitespace))?;
        let index = spot.index.checked_sub(place.first_index)?;
        blame.lines.as_ref()?.get(index).cloned().flatten()
    });
    Some(ShownHint {
        target,
        blame: commit.map(|commit| HintBlame {
            said: views::text::blame::line_note(&commit.author, &ago(now - commit.author_time.0), &commit.summary),
            commit,
        }),
    })
}
