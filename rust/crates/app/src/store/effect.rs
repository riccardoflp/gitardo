//! What the store asks of the outside once it has reduced a message: jobs for the workers, dialogs, settings and
//! watches, operations, and the end of the program.

use std::path::PathBuf;
use std::time::Duration;

#[cfg(doc)]
use super::message::Message;
use super::message::{Job, JobId};
use crate::persisted::Persisted;
use crate::settings::SettingsFiles;

/// What the store asks of the outside, carried out after the reduce, in order.
#[derive(Clone, Debug, PartialEq)]
pub enum Effect {
    /// Runs a job on a worker.
    Start(Job),
    /// Cancels a job that is not wanted any more: the git it runs is stopped.
    Cancel(JobId),
    /// Asks the AI provider a question, on a thread of its own (`ai.resolve-conflicts`, `commit.draft-message`).
    Ask(Box<crate::work::ai::AiQuestion>),
    /// Cancels questions to the AI provider under way: nothing more comes of them.
    StopAsking(Vec<crate::work::ai::AskId>),
    /// Opens the system's folder dialog, whose answer comes back as [`Message::FolderChosen`].
    ChooseFolder,
    /// Opens the system's dialog for a workspace file of VS Code, whose answer comes back as
    /// [`Message::WorkspaceFileChosen`].
    ChooseWorkspaceFile,
    /// Writes what is kept between runs.
    WritePersisted(Persisted),
    /// Sets a value in a settings file, keeping the rest of its text, on a thread of its own: a switch of the timeline
    /// in the user's file.
    WriteSetting {
        /// The file.
        file: PathBuf,
        /// The key.
        key: &'static str,
        /// The value.
        value: json::Value,
    },
    /// Watches these settings files, in place of those watched before.
    WatchSettings(SettingsFiles),
    /// Draws the window with the theme and the fonts of the settings in force.
    ApplySettings,
    /// Watches this working tree and its git folder for changes, in place of the one watched before; none stops
    /// watching (`repo.watch-changes`).
    WatchRepository(Option<PathBuf>),
    /// Watches these working trees and their git folders, those of the tabs not shown, in place of the ones watched
    /// before; each sends [`Message::TabChanged`] (`repo.watch-hidden`).
    WatchTabs(Vec<PathBuf>),
    /// Reads what these folders are on, on a thread of its own, which sends [`Message::SummariesRead`]
    /// (`repo.worktree-summary`).
    ReadSummaries(Vec<crate::work::summaries::SummaryAsk>),
    /// Sends [`Message::Wake`] at this moment, counted from when the window opened, in place of the wake asked for
    /// before (`repo.schedule-reads`).
    WakeAt(Duration),
    /// Runs an operation of the catalog in a repository, on the thread of the operations; the window sets the time of
    /// its context.
    RunFeature {
        /// The repository.
        folder: PathBuf,
        /// The operation.
        feature: model::contract::FeatureId,
        /// The answers it is given before it asks: none, or what the entry chosen names.
        preset: model::contract::Answers,
        /// What it is given, boxed for its settings.
        context: Box<model::contract::Context>,
    },
    /// Gives the operation running what the user answered.
    ReplyToFeature(super::feature::Reply),
    /// Stops the operation running: the step it runs is ended with what it started (`bisect.run`).
    StopFeature,
    /// Puts text on the clipboard of the system: the URL of a remote (`remote.manage`).
    CopyText(String),
    /// Opens a folder in a new window of Gitardo Desktop, as a repository of its own
    /// (`submodule.open-in-new-window`, `worktree.open-in-new-window`).
    OpenWindow(PathBuf),
    /// Opens the system's dialog to choose a file to open, or where to save one, for the question of the operation
    /// running; the path chosen, or none, is its answer.
    ChooseFile {
        /// The title of the dialog.
        title: String,
        /// Where it starts and which files it shows.
        question: model::contract::FileQuestion,
        /// Whether it chooses a file to open, where to save one, or a folder.
        choosing: Choosing,
    },
    /// Looks for the repository on GitHub or reads its pull requests, on a thread of its own (`github.read-pull-requests`).
    GitHub(super::github::GitHubJob),
    /// Writes a command of a new worktree in the Command log, or runs the steps a plan has after its commands
    /// (`worktree-setup.command-steps`).
    Commands(super::tasks_tab::CommandsEffect),
    /// Starts, writes to, sizes or ends the terminals of the bottom panel (`terminal.view`).
    Terminal(super::terminals::TerminalEffect),
    /// Something asked of the window's task runs, for the tasks of the Tasks tab (`tasks.view`).
    TaskRuns(super::tasks_tab::TaskRunEffect),
    /// Opens an address in the browser of the system: a pull request on GitHub (`github.open-pull-request`).
    OpenUrl(String),
    /// Minimizes, maximizes, restores or closes the window, as a button of its title bar asked
    /// (`window.caption-buttons`).
    Window(views::window::WindowIntent),
    /// Closes the window and ends the program.
    Quit,
}

/// What the system's dialog of a question chooses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choosing {
    /// A file to open.
    FileToOpen,
    /// Where to save a file.
    WhereToSave,
    /// A folder (`repo.clone`, `repo.init`).
    Folder,
}

impl Choosing {
    /// The file the system's dialog of a question starts from, and what it chooses; none for a question asked in a
    /// dialog of the window.
    #[must_use]
    pub fn of(kind: &model::contract::QuestionKind) -> Option<(&model::contract::FileQuestion, Choosing)> {
        use model::contract::QuestionKind;
        match kind {
            QuestionKind::OpenFile(file) => Some((file, Choosing::FileToOpen)),
            QuestionKind::SaveFile(file) => Some((file, Choosing::WhereToSave)),
            QuestionKind::OpenFolder(file) => Some((file, Choosing::Folder)),
            _ => None, // The others are asked in a dialog of the window.
        }
    }
}
