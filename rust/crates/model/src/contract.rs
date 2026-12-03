//! The contract every feature follows (`docs/desktop/04-feature-contract.md`): what it is given, what it asks, what it
//! reads, and the plan it returns for the engine to run.

mod answers;
mod conflict_results;
mod context;
mod journal;
mod moved;
mod outcome;
mod plan;
mod question;
mod readings;
mod results;
mod words;

pub use answers::{Answer, AnswerKey, Answers, IdentityKeys, ReflogEntry};
pub use context::{
    BlameSettings, CommandPreview, Context, FeatureSettings, IdentityProfile, OpenIn, Target, WorktreeOpenIn,
    WorktreeSettings,
};
pub use journal::{JournalEntry, UndoRecord};
pub use moved::{MovedBranch, MovedBranchesUndo, moved_branches};
pub use outcome::{FeatureId, Operation, Outcome, Query, Refusal};
pub use plan::{Danger, FailureOffer, FollowUp, OfferedRun, Plan, SettingTarget, SettingWritten, Step, Undo};
pub use question::{Choice, FileFilter, FileQuestion, Question, QuestionKind, RUNS, Validation, count_of};
pub use results::EmptyStop;
pub use words::Text;
