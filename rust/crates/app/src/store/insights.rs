//! The Insights page as the store keeps it (`insights.page`): what is counted, the numbers so far and the read
//! running. The history is read when the page opens, when the span, the branch or the path changes, on **Refresh**
//! and for another repository, never because the repository was read again; each of those, and closing the page,
//! cancels the read running. Nothing is kept once the page is closed.

use std::path::PathBuf;

use model::Timestamp;
use model::insights::{Numbers, Span};
use model::search::{BoxMode, SearchMode};
use views::insights::{InsightsIntent, InsightsPageState, InsightsPath};
use views::page::Page;

use super::message::{Effect, JobId, JobKind};
use super::state::State;
use crate::persisted::same_folder;
use crate::work::insights::{InsightsAsked, InsightsSaid};

/// The Insights page.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct InsightsPage {
    /// The top folder of the working tree it counts.
    pub folder: Option<PathBuf>,
    /// The name of the repository, which the head says.
    pub name: String,
    /// The branch whose history is counted, by its full name; none for what is checked out.
    pub branch: Option<String>,
    /// The folder or the file whose changes alone are counted.
    pub path: Option<InsightsPath>,
    /// How far back.
    pub span: Span,
    /// The numbers so far; none before the first ones came.
    pub numbers: Option<Numbers>,
    /// What git said when the read failed.
    pub failed: Option<String>,
    /// The read running.
    pub job: Option<JobId>,
    /// The moment the spans are counted back from, when one is given; none for the clock.
    pub now: Option<Timestamp>,
}

/// An intent of the Large files page or of the Insights page, the two pages opened from the row of a repository.
pub(super) fn reduce_page_intent(state: &mut State, intent: views::Intent) -> Vec<Effect> {
    match intent {
        views::Intent::LargeFiles(intent) => super::large_files::reduce(state, intent),
        views::Intent::Insights(intent) => reduce(state, intent),
        // No other intent is given here.
        _ => Vec::new(),
    }
}

/// Something asked of the page.
pub fn reduce(state: &mut State, intent: InsightsIntent) -> Vec<Effect> {
    match intent {
        InsightsIntent::Open => open(state, None),
        InsightsIntent::OpenForTab(index) => {
            let mut effects = super::tabs::switch_tab(state, index);
            effects.extend(open(state, None));
            effects
        }
        InsightsIntent::OpenPath(path) => open(state, Some(path).filter(|path| !path.path.is_empty())),
        InsightsIntent::Span(span) => {
            state.insights.span = span;
            start(state)
        }
        InsightsIntent::Branch(branch) => {
            state.insights.branch = branch;
            start(state)
        }
        InsightsIntent::WholeRepository => {
            state.insights.path = None;
            start(state)
        }
        InsightsIntent::Refresh => start(state),
        InsightsIntent::ShowAuthor(name) => show_author(state, name),
    }
}

/// Opens the page of the repository shown for all of it or for a folder or a file, what is checked out, with the
/// span it had, and reads.
fn open(state: &mut State, path: Option<InsightsPath>) -> Vec<Effect> {
    let Some(folder) = state.shown_folder().cloned() else {
        return Vec::new();
    };
    super::pages::show_page(state, Page::Insights);
    let page = &mut state.insights;
    page.name = name_of(&folder);
    page.folder = Some(folder);
    page.branch = None;
    page.path = path;
    start(state)
}

/// The last name of a folder, which names its repository.
fn name_of(folder: &std::path::Path) -> String {
    folder.file_name().map_or_else(
        || folder.display().to_string(),
        |name| name.to_string_lossy().into_owned(),
    )
}

/// Cancels the read once the page is closed, forgetting its numbers, and reads again for another repository shown.
pub fn follow(state: &mut State) -> Vec<Effect> {
    if !state.pages.open.contains(&Page::Insights) {
        let effects = cancel(state);
        let page = &mut state.insights;
        if page.folder.is_some() {
            *page = InsightsPage {
                span: page.span,
                now: page.now,
                ..InsightsPage::default()
            };
        }
        return effects;
    }
    let Some(folder) = state.shown_folder().cloned() else {
        return Vec::new();
    };
    let page = &state.insights;
    if page.folder.as_deref().is_some_and(|known| same_folder(known, &folder)) {
        return Vec::new();
    }
    let page = &mut state.insights;
    page.name = name_of(&folder);
    page.folder = Some(folder);
    page.branch = None;
    page.path = None;
    start(state)
}

/// Starts a read of what the page counts, in place of the one running; the numbers before go.
fn start(state: &mut State) -> Vec<Effect> {
    let mut effects = cancel(state);
    let page = &mut state.insights;
    let Some(folder) = page.folder.clone() else {
        return effects;
    };
    page.numbers = None;
    page.failed = None;
    let asked = InsightsAsked {
        revision: page.branch.clone(),
        path: page.path.as_ref().map(|path| path.path.clone()),
        span: page.span,
        now: page.now,
    };
    let job = super::workspace::start_job(state, JobKind::ReadInsights { folder, asked });
    state.insights.job = Some(job.id);
    effects.push(Effect::Start(job));
    effects
}

/// Cancels the read running.
fn cancel(state: &mut State) -> Vec<Effect> {
    let Some(job) = state.insights.job.take() else {
        return Vec::new();
    };
    let _cancelled = state.jobs.remove(&job);
    vec![Effect::Cancel(job)]
}

/// Takes what a read says: the numbers so far, or the last ones, or what git said. What a read no longer wanted
/// says is left aside.
pub fn said(state: &mut State, job: JobId, said: InsightsSaid) -> Vec<Effect> {
    let page = &mut state.insights;
    if page.job != Some(job) {
        return Vec::new();
    }
    match said {
        InsightsSaid::SoFar(numbers) => page.numbers = Some(numbers),
        InsightsSaid::Ended(ended) => {
            page.job = None;
            let _finished = state.jobs.remove(&job);
            match ended {
                Ok(numbers) => state.insights.numbers = Some(numbers),
                Err(failed) => state.insights.failed = Some(failed),
            }
        }
    }
    Vec::new()
}

/// A person clicked: the timeline comes to the front narrowed to the commits by that author, as a list, with the
/// search box saying so (`search.list-mode`).
fn show_author(state: &mut State, name: String) -> Vec<Effect> {
    state.search.mode = BoxMode::Author;
    state.search.text.clone_from(&name);
    let asked = super::search::Asked {
        mode: SearchMode::Author,
        text: name,
    };
    let mut effects = super::search::show_list(state, asked);
    effects.extend(super::pages::show_timeline(state));
    effects
}

/// What the page shows.
#[must_use]
pub fn page_state(state: &State) -> InsightsPageState<'_> {
    let page = &state.insights;
    let read = state.shown_read();
    InsightsPageState {
        repository: &page.name,
        branch: page.branch.as_deref(),
        local: read.map_or(&[], |read| read.state.branches.as_slice()),
        remote: read.map_or(&[], |read| read.state.remote_branches.as_slice()),
        path: page.path.as_ref(),
        span: page.span,
        numbers: page.numbers.as_ref(),
        is_reading: page.job.is_some(),
        failed: page.failed.as_deref(),
    }
}
