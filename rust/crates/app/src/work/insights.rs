//! The read of the Insights page (`insights.page`): one `git log --numstat` of a history over a span, counted as git
//! prints it, the numbers so far given as they come (`insights.read-numbers`).

use std::path::Path;

use git::read::insights::{NumbersRequest, read_numbers};
use git::{CancelToken, Git};
use model::Timestamp;
use model::insights::{Numbers, READ_LIMIT, Span};

/// What the page asks to count.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct InsightsAsked {
    /// The branch whose history is counted, by its full name; none for what is checked out.
    pub revision: Option<String>,
    /// The folder or the file whose changes alone are counted, from the top of the repository.
    pub path: Option<String>,
    /// How far back.
    pub span: Span,
    /// The moment the span is counted back from, when the page was given one; none for the clock of the worker.
    pub now: Option<Timestamp>,
}

/// What a read of the page says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InsightsSaid {
    /// The numbers so far, while git still prints.
    SoFar(Numbers),
    /// The numbers, once git ended, or what git said when it failed.
    Ended(Result<Numbers, String>),
}

/// Reads the numbers a page asks for, giving those so far to `say` as they come and the last ones at the end.
pub fn read_insights(folder: &Path, asked: &InsightsAsked, cancel: &CancelToken, say: &mut dyn FnMut(InsightsSaid)) {
    let git = Git::new(folder).with_cancel(cancel.clone());
    let now = asked.now.unwrap_or_else(super::now);
    let request = NumbersRequest {
        revision: asked.revision.clone(),
        since: asked.span.since(now),
        now,
        path: asked.path.clone(),
        limit: READ_LIMIT,
    };
    let ended = read_numbers(&git, &request, &mut |numbers| say(InsightsSaid::SoFar(numbers)));
    say(InsightsSaid::Ended(ended.map_err(|error| error.to_string())));
}
