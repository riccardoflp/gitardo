//! The blame of the lines of a Merge page as the store keeps it (`merge-view.line-blame`): the line whose hint is
//! open, and for each version of the file the blame of its lines, read in runs of 200 with one `git blame` the first
//! time the pointer rests on a line of the run (`merge-view.read-line-blame`) and kept while the page is open. A blame
//! read against other versions of the file is forgotten, and one read with another
//! `blame.ignoreWhitespaceAndMoves` is read again when it is next wanted.

use std::sync::Arc;

use git::read::blame::Whitespace;
use git::read::merge_view::{LineBlameRequest, VersionBlame, run_of};
use model::blame::BlameCommit;
use model::merge_view::Column;
use model::review::Version;
use views::merge_view::{MergeHint, MergePageId, version_of};

use super::{MergePage, page_mut};
use crate::store::message::{Effect, JobId, JobKind};
use crate::store::state::State;
use crate::work::merge_view::MergeSidesText;

/// The blame of a run of lines of one version of the file of a page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunBlame {
    /// Whether whitespace and moved lines were ignored.
    pub ignores_whitespace: bool,
    /// The read running.
    pub job: Option<JobId>,
    /// Who last changed each line of the run, from its first, once read: none for a line no commit has as the
    /// version has it.
    pub lines: Option<Vec<Option<Arc<BlameCommit>>>>,
}

/// A version of the file and the first line of a run of it, from 1: what one `git blame` is kept by.
pub type RunKey = (Version, usize);

/// The run a line of a column is in, when the column shows a version git kept.
fn key_of((column, line): (Column, usize)) -> Option<RunKey> {
    Some((version_of(column)?, run_of(line + 1).0))
}

/// The blame kept for a run, when it was asked for with the same setting.
fn kept<'a>(page: &'a MergePage, key: &RunKey, ignores_whitespace: bool) -> Option<&'a RunBlame> {
    page.blames
        .get(key)
        .filter(|blame| blame.ignores_whitespace == ignores_whitespace)
}

/// The pointer rested on a line of a side or of the base, or left it: its hint is open, or none is; the blame of the
/// run of lines it is in is read when it is not kept yet.
pub(super) fn hint(state: &mut State, id: MergePageId, target: Option<(Column, usize)>) -> Vec<Effect> {
    let ignores_whitespace = state.settings.features.blame.ignores_whitespace;
    let Some(page) = page_mut(state, id) else {
        return Vec::new();
    };
    page.hint = target;
    let Some((target, key)) = target.and_then(|target| Some((target, key_of(target)?))) else {
        return Vec::new();
    };
    if kept(page, &key, ignores_whitespace).is_some() {
        return Vec::new();
    }
    let request = LineBlameRequest {
        file: page.path.clone(),
        version: key.0,
        line: target.1 + 1,
        whitespace: if ignores_whitespace {
            Whitespace::IgnoredWithMoves
        } else {
            Whitespace::Counted
        },
    };
    let folder = page.top.clone();
    let replaced = page.blames.remove(&key).and_then(|blame| blame.job);
    let job = crate::store::workspace::start_job(state, JobKind::ReadMergeLinesBlame { folder, request });
    let blame = RunBlame {
        ignores_whitespace,
        job: Some(job.id),
        lines: None,
    };
    if let Some(page) = page_mut(state, id) {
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

/// Takes the blame of a run of lines of a version. A read that failed leaves every line without a blame; the read of
/// a page closed meanwhile, or of a blame no longer kept, is dropped.
pub fn lines_blame_read(state: &mut State, job: JobId, result: Result<VersionBlame, String>) -> Vec<Effect> {
    let _finished = state.jobs.remove(&job);
    let blame = state
        .merge_pages
        .pages
        .iter_mut()
        .flat_map(|page| page.blames.iter_mut())
        .find(|(_, blame)| blame.job == Some(job));
    if let Some(((_, first_line), blame)) = blame {
        let read = result.ok().filter(|read| read.first_line == *first_line);
        blame.job = None;
        blame.lines = Some(read.map_or_default(|read| read.lines.into_iter().map(|line| line.commit).collect()));
    }
    Vec::new()
}

/// The versions of the file of a page were read: the blames of other versions are forgotten, with the hint open on
/// a line of one of them. Their reads still running answer nothing that is kept.
pub(super) fn versions_read(page: &mut MergePage, sides: &Arc<MergeSidesText>) {
    if page.sides.as_ref().is_some_and(|kept| kept == sides) {
        return;
    }
    page.blames.clear();
    page.hint = None;
}

/// The reads of the blame of a page that are still running.
pub(super) fn jobs(page: &MergePage) -> Vec<JobId> {
    page.blames.values().filter_map(|blame| blame.job).collect()
}

/// The commit that last changed the line whose hint is open, once its blame is read.
fn commit_of(page: &MergePage, ignores_whitespace: bool) -> Option<&Arc<BlameCommit>> {
    let target = page.hint?;
    let key = key_of(target)?;
    let lines = kept(page, &key, ignores_whitespace)?.lines.as_ref()?;
    lines.get((target.1 + 1).checked_sub(key.1)?)?.as_ref()
}

/// The hint open on a line of a page, with who last changed the line once its blame is read, the dates said from a
/// moment, in seconds since 1970.
pub(super) fn shown_hint<'a>(state: &State, page: &'a MergePage, now: i64) -> Option<MergeHint<'a>> {
    let (column, line) = page.hint?;
    Some(MergeHint {
        column,
        line,
        commit: commit_of(page, state.settings.features.blame.ignores_whitespace),
        now,
    })
}

/// The link of the hint: the commit that last changed its line is shown in the timeline as going to a commit does,
/// which loads the history up to it; the Merge page stays open behind the timeline.
pub(super) fn show_commit(state: &mut State, id: MergePageId) -> Vec<Effect> {
    let ignores_whitespace = state.settings.features.blame.ignores_whitespace;
    let Some(page) = page_mut(state, id) else {
        return Vec::new();
    };
    let Some(commit) = commit_of(page, ignores_whitespace).map(|commit| commit.id.clone()) else {
        return Vec::new();
    };
    page.hint = None;
    let mut effects = crate::store::pages::show_timeline(state);
    effects.extend(crate::store::search::go_to(state, commit));
    effects
}
