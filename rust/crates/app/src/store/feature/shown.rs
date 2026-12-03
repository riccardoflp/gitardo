//! What the window shows of the operations: the question asked, the plan shown before it runs, and what was said
//! once the last one ended.

use views::feature::{QuestionState, SaidState};

use super::super::State;
use super::{Asking, Plan};

/// What the window shows of the question asked.
#[must_use]
pub fn question_state(state: &State) -> Option<QuestionState<'_>> {
    match state.operations.running.as_ref()?.asking.as_ref()? {
        Asking::Question {
            question,
            typed,
            picked,
        } => Some(QuestionState {
            question,
            typed,
            picked,
        }),
        Asking::Plan(_) => None,
    }
}

/// The plan shown before it runs.
#[must_use]
pub fn plan_shown(state: &State) -> Option<&Plan> {
    match state.operations.running.as_ref()?.asking.as_ref()? {
        Asking::Plan(plan) => Some(plan),
        Asking::Question { .. } => None,
    }
}

/// What was said once the last operation ended.
#[must_use]
pub fn said_state(state: &State) -> Option<SaidState<'_>> {
    state.operations.said.as_ref().map(|said| SaidState {
        text: &said.text,
        is_error: said.is_error,
        can_undo: said.can_undo,
        offers_stashes: said.offers_stashes,
        found: said.found.as_ref(),
        offer: said.offer.as_ref().map(|(feature, label)| (*feature, label.as_str())),
        stopped: super::super::conflicts::stopped_state(state, said),
        runs: &said.runs,
        link: said.link.as_ref().map(|(label, url)| (label.as_str(), url.as_str())),
        is_notice: false,
        log_at: said.log_at,
        shown_at: said.shown_at,
    })
}

/// The bisect a run that starts it shows until the repository is read with it: nothing marked yet.
static NOT_READ_YET: model::bisect::Bisect = model::bisect::Bisect {
    bad: None,
    good: Vec::new(),
    skipped: Vec::new(),
    remaining: None,
};

/// Whether the operation running is a test of `bisect.run` that runs: its plan was shown and agreed to.
fn is_testing(state: &State) -> bool {
    state.operations.running.as_ref().is_some_and(|running| {
        running.feature == model::contract::FeatureId("bisect.run")
            && running.asking.is_none()
            && running.title.is_some()
    })
}

/// The banner of the bisect of the repository shown (`bisect.banner`): while a bisect is under way, and while a test of
/// `bisect.run` runs, also one that starts the bisect, so that **Stop** is there from its first commit.
#[must_use]
pub fn bisect_banner<'a>(
    state: &'a State,
    read: &'a crate::store::RepositoryRead,
) -> Option<views::bisect::BisectBanner<'a>> {
    let is_testing = is_testing(state);
    let bisect = read.state.bisect.as_ref().or(is_testing.then_some(&NOT_READ_YET))?;
    Some(views::bisect::BisectBanner {
        bisect,
        head: read.state.head.commit.as_ref(),
        is_running: state.is_operation_running,
        is_testing,
    })
}
