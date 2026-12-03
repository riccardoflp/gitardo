//! Milestone M57, Explain with AI (`read/explain.ask`, version 1.20, D99): the commits its follow-up named are read
//! in the repository opened, the question is written from them, and it is asked of VS Code's first language model
//! with `host/languageModel` under the id of the read, so that the tab shows the text as it comes; the answer has the
//! Markdown, the model and what was sent. With no commit and no change no model is asked. Nothing changes in the
//! repository.

use std::sync::Arc;
use std::time::Instant;

use engine::ai::AiError;
use git::read::explain::{MaterialRequest, read_material};
use git::{CancelToken, Git};
use model::ai::AiSettings;
use model::explain::{ExplainInput, ExplainTarget, NOTHING_TO_EXPLAIN, question};
use protocol::explain::{ExplainAnswerJson, ExplainAskParams, methods};
use protocol::rpc::{RequestId, ResponseError, codes};
use serde_json::Value;

use crate::host::HostQuestions;
use crate::session::{Session, git_failure, json, parameters};

/// The answer of `read/explain.ask`, logged as a read with how long it took, the time the model took included. A
/// model that fails or refuses, and nothing to explain, are a `failed` answer.
///
/// # Errors
///
/// When the parameters are not the read's, the repository is not open, git fails, or the read is cancelled.
pub fn ask(
    session: &Arc<Session>,
    id: &RequestId,
    params: Value,
    cancel: &CancelToken,
) -> Result<Value, ResponseError> {
    let params: ExplainAskParams = parameters(params)?;
    let target = ExplainTarget::try_from(&params.target)
        .map_err(|problem| ResponseError::new(codes::INVALID_PARAMS, problem.to_string()))?;
    let folder = session.opened(&params.repository)?.folder().to_path_buf();
    let git = Git::new(&folder).with_cancel(cancel.clone());
    let started = Instant::now();
    let answer = explained(session, id, (&git, &target), cancel);
    session.log_read(
        &params.repository,
        format!("Read {} in {}", methods::ASK, params.repository),
        started.elapsed(),
    );
    answer
}

/// Reads the commits, writes the question and asks it of the host's first model, with no effort, as the draft of a
/// commit message is asked.
fn explained(
    session: &Arc<Session>,
    id: &RequestId,
    (git, target): (&Git, &ExplainTarget),
    cancel: &CancelToken,
) -> Result<Value, ResponseError> {
    let request = MaterialRequest {
        subject: target.subject.clone(),
    };
    let material = read_material(git, &request).map_err(|error| git_failure(&error))?;
    let input = ExplainInput {
        target,
        material: &material,
    };
    let Some(written) = question(&input) else {
        return json(&ExplainAnswerJson::Failed {
            message: String::from(NOTHING_TO_EXPLAIN),
        });
    };
    let mut model = HostQuestions::new(
        Arc::clone(session),
        cancel.clone(),
        Some(id.clone()),
        AiSettings::default(),
    );
    match engine::explain::ask(&mut model, &written, &mut |_| {}) {
        Ok(explanation) => json(&ExplainAnswerJson::answered(&explanation, written.sent)),
        Err(AiError::Cancelled) => Err(crate::ai::cancelled()),
        Err(error) => json(&ExplainAnswerJson::Failed {
            message: error.to_string(),
        }),
    }
}
