//! `explain.changes`: **Explain with AI**.

use model::contract::{Answers, Context, Outcome};
use model::explain::ExplainKind;

/// Opens the page where the AI provider says what a commit, the commits selected, a branch since it left another or
/// a comparison does. A branch asks first which branch it left. It changes nothing, and sends nothing itself.
///
/// Feature: explain.changes
#[must_use]
pub fn changes(context: &Context, answers: &Answers) -> Outcome {
    super::explained(context, answers, ExplainKind::Changes)
}
