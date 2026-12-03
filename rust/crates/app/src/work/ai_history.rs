//! The question about a conflict asked with the commits of the lines of its sides: what is read for it, on the thread
//! of the question, and the question as it is sent (`ai.conflict-history`).

use std::path::PathBuf;

use engine::ai::ConflictRequest;

use super::ai::AiWork;

/// What the commits of the lines of the two sides of a conflict are read from (`review.read-sides-blame`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HistoryJob {
    /// The top folder of the working tree.
    pub folder: PathBuf,
    /// The file in conflict, from the top of the working tree.
    pub path: String,
    /// The conflict.
    pub conflict: model::review::ReviewConflict,
    /// Where its lines are in the commits (`review.blame-places`).
    pub places: model::review::BlamePlaces,
    /// `blame.ignoreWhitespaceAndMoves`.
    pub ignores_whitespace: bool,
}

/// The question about a conflict as it is sent: with what is said of the commits of the lines of its sides after
/// its other parts, once they are read, when it is asked with them and a line has one.
#[must_use]
pub fn conflict_request(work: &AiWork) -> Option<ConflictRequest> {
    match work {
        AiWork::Conflict(request) => Some(request.clone()),
        AiWork::ConflictWithHistory(request, job) => {
            let blame = git::read::review::SidesBlameRequest {
                path: &job.path,
                conflict: &job.conflict,
                places: &job.places,
                whitespace: if job.ignores_whitespace {
                    git::read::blame::Whitespace::IgnoredWithMoves
                } else {
                    git::read::blame::Whitespace::Counted
                },
            };
            let history = engine::ai::history_of(&git::Git::new(&job.folder), &blame);
            Some(match history {
                Some(history) => request.clone().with_history(&history),
                None => request.clone(),
            })
        }
        AiWork::Draft(_) | AiWork::Help(_) | AiWork::Explain(_) => None,
    }
}
