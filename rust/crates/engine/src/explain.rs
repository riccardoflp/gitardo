//! Explain with AI (`explain.ask`, decision D99): the question about some commits sent to a language model, its
//! answer passed on as it comes and then cleaned. What is sent is what `explain.question` wrote, and nothing else.

use model::explain::{ExplainQuestion, Explanation, clean_answer};

use crate::ai::{AiError, LanguageModel, Purpose};

/// Asks a language model what some commits do, or for a draft of their release notes: each piece of its answer is
/// given to `pieces` as it comes, and the whole answer is then cleaned of a code fence around it.
///
/// Feature: explain.ask
///
/// # Errors
///
/// When there is no provider or no model, the request fails, is refused or is cancelled, or the answer is cut at its
/// length, as [`LanguageModel::ask`].
pub fn ask(
    model: &mut dyn LanguageModel,
    question: &ExplainQuestion,
    pieces: &mut dyn FnMut(&str),
) -> Result<Explanation, AiError> {
    let asked = model.ask(Purpose::Explain, &question.request, pieces)?;
    Ok(Explanation {
        model: asked.model,
        markdown: clean_answer(&asked.text),
    })
}

#[cfg(test)]
mod tests;
