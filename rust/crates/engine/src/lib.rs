//! What runs the plans of Gitardo Desktop: preview, steps, the log, the undo journal, activity and follow-ups.
//!
//! The engine is the only crate that changes the disk or the repository. It calls a feature with what is known so
//! far, asks its questions through an [`Asker`], answers its queries by reading git, shows its plan first when
//! [`needs_confirmation`] says so, and runs the plan's steps one by one, writing each to the [`CommandLog`] before it
//! starts.

#![forbid(unsafe_code)]

mod absorbing;
mod activity;
pub mod ai;
mod as_printed;
mod clock;
mod drive;
mod error;
pub mod explain;
pub mod github;
mod held;
pub mod help;
mod history;
mod host;
pub mod hosting;
mod ignoring;
pub mod log;
mod new_repository;
mod notes;
mod preview;
mod queries;
mod readings;
mod secrets;
mod setup;
mod stacking;
mod steps;
mod tasks;
pub mod timeline;
pub mod undo;
mod upkeep;

pub use activity::{Activities, ActivityEntry, ActivityGuard, ActivityReport, EndedActivity, ProgressReporter};
pub use as_printed::LogFollower;
pub use clock::{Clock, FixedClock};
pub use drive::{Asker, Engine, FindOperation, Finished};
pub use error::EngineError;
pub use host::Host;
pub use log::{CommandLog, LogEntry, LogKind, LogLevel};
pub use preview::needs_confirmation;
pub use secrets::{GITHUB_TOKEN, MemorySecrets, SecretStore, SystemSecrets};
pub use steps::StepFailure;
pub use tasks::{TaskEvent, TaskRunner, TaskSteps, TaskTalk, TasksFailure};
