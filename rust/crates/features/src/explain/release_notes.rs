//! `explain.release-notes`: **Draft release notes with AI**.

use model::contract::{Answers, Context, Outcome};
use model::explain::ExplainKind;

/// Opens the page where the AI provider drafts the release notes of the commits selected, of a branch since it left
/// another or of a comparison, to copy; one commit alone has none. It changes nothing, and sends nothing itself.
///
/// Feature: explain.release-notes
#[must_use]
pub fn release_notes(context: &Context, answers: &Answers) -> Outcome {
    super::explained(context, answers, ExplainKind::ReleaseNotes)
}
