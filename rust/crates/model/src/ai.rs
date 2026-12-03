//! The language model: the settings of its provider, the question about a conflict (`ai.conflict-question`), what it
//! says of the commits of its lines (`ai.conflict-history`), the
//! answer read into the lines of a resolution, a reason and a confidence (`ai.read-answer`), and the lines around the
//! conflict it wrote again taken away (`ai.trim-answer`).

mod answer;
mod history;
mod question;
mod settings;
mod trim;

pub use answer::{AnswerError, Confidence, ConflictAnswer, read_answer, streamed_lines};
pub use history::{HistoryInput, conflict_history};
pub use question::{LinesAround, QuestionInput, conflict_question, lines_around};
pub use settings::{
    AiModel, AiModels, AiProvider, AiRequest, AiSettings, COPILOT_INSTALL_PAGE, COPILOT_SIGN_IN, CopilotNeed, Effort,
    Key,
};
pub use trim::{TrimInput, trim_answer};

/// Whether a line is a conflict marker: 7 signs `<`, `=`, `>` or `|`, then the end of the line or a space.
fn is_marker(line: &str) -> bool {
    ['<', '=', '>', '|'].iter().any(|sign| {
        line.strip_prefix(&sign.to_string().repeat(7))
            .is_some_and(|rest| rest.is_empty() || rest.starts_with(' '))
    })
}
