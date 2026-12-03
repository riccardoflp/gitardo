//! Quick search (`Ctrl+K`, D17, D21): **Search** in the header, and the picker it opens of the commands of the catalog
//! that name Quick search, the branches, remote branches and tags, and the commits loaded.

use model::CommitId;
use ui::{Button, Key, Modifiers, Picker, PickerAnswer, PickerItem, PickerMode, Ui};

use super::SearchIntent;
use crate::icons;
use crate::intent::Intent;
use crate::text::header as header_words;
use crate::text::search as words;

/// What Quick search shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct QuickSearchState<'a> {
    /// What was typed in the picker, which it starts from when it opens again.
    pub typed: &'a str,
    /// Whether the picker is open.
    pub is_open: bool,
    /// What the picker lists, in order: the commands, the references, the commits.
    pub entries: &'a [QuickEntry],
}

/// An entry of Quick search.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuickEntry {
    /// Its words, which what is typed is matched against.
    pub label: String,
    /// What it is, on the right of its row.
    pub detail: String,
    /// What choosing it does.
    pub choice: QuickChoice,
}

/// What choosing an entry of Quick search does.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum QuickChoice {
    /// Runs a command.
    Command(QuickCommand),
    /// Goes to a commit in the timeline: a commit found, or the commit of a reference.
    Commit(CommitId),
    /// **Open Settings: <section>** or **Open Settings: <title>**: the settings page at a section or a setting
    /// (`settings.reveal`).
    Settings(crate::settings::SettingsAnchor),
    /// **Ask Gitardo: "<what was typed>"**, the last entry when what is typed finds no command: the Ask Gitardo page,
    /// with that question asked (`help.page`).
    Ask(String),
}

/// A command of the catalog whose card names Quick search among its entry points.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum QuickCommand {
    /// **Open Timeline** (`graph.view`).
    OpenTimeline,
    /// **Go to Commit…** (`search.go-to-commit`).
    GoToCommit,
    /// **Open Commit as a Page…** (`commit-page.open`).
    OpenCommitAsPage,
    /// **Refresh** (`repo.schedule-reads`).
    Refresh,
    /// **Open folder…** (`repo.open-folder`).
    OpenFolder,
    /// **Clone Repository…** (`repo.clone`).
    CloneRepository,
    /// **Create Repository…** (`repo.init`).
    CreateRepository,
    /// **Load More History** (`sync.deepen`), offered in a shallow clone.
    LoadMoreHistory,
    /// **Load the Whole History** (`sync.unshallow`), offered in a shallow clone.
    LoadWholeHistory,
    /// **Select Repository** (`repo.select`).
    SelectRepository,
    /// **Open workspace file…** (`repo.open-code-workspace`).
    OpenWorkspaceFile,
    /// **Open Repository in a Tab** (`repo.open-tab`).
    OpenRepositoryInTab,
    /// **Close Tab** (`repo.close-tab`), for the tab shown.
    CloseTab,
    /// **Show What Is Running** (`activity.what-is-running`).
    ShowWhatIsRunning,
    /// **Show branches** (`refs.tree`).
    ShowBranches,
    /// **Filter the Branch Rail** (`refs.list-filter`).
    FilterBranchRail,
    /// **Show Command Log** (`log.show`).
    ShowCommandLog,
    /// **Show Terminal** (`panel.bottom`).
    ShowTerminal,
    /// **New Terminal**: another terminal in the repository tab shown (`terminal.view`).
    NewTerminal,
    /// **Import groups…**: groups of tasks from a file (`tasks.import-groups`).
    ImportGroups,
    /// **Export groups…**: groups of tasks to a file (`tasks.export-groups`).
    ExportGroups,
    /// **Run Task…**: the picker of the tasks and the groups (`tasks.quick-run`).
    RunTask,
    /// **Show Tasks**: the bottom panel at the Tasks tab (`tasks.view`).
    ShowTasks,
    /// **Open Settings** (`settings.edit`).
    OpenSettings,
    /// **Welcome** (`welcome.page`).
    Welcome,
    /// **Ask Gitardo…** (`help.page`).
    AskGitardo,
    /// **Show changes** (`changes.page`).
    ShowChanges,
    /// **Create branch…** (`branch.create`).
    CreateBranch,
    /// **Create branch with no history…** (`branch.create-orphan`).
    CreateBranchWithNoHistory,
    /// **Fetch** (`sync.fetch`).
    Fetch,
    /// **Push** (`sync.push`).
    Push,
    /// **Stash Changes** (`stash.push`).
    StashChanges,
    /// **Show Stashes** (`stash.pane`).
    ShowStashes,
    /// **Compare Branches, Tags or Commits…** (`compare.choose`).
    Compare,
    /// **Browse reflog** (`reflog.browse`).
    BrowseReflog,
    /// **Fetch Notes…** (`note.fetch`).
    FetchNotes,
    /// **Push Notes…** (`note.push`).
    PushNotes,
    /// **Clean up branches** (`branch.clean-up`).
    CleanUpBranches,
    /// **Set upstream of the current branch…** (`branch.set-upstream`).
    SetUpstream,
    /// **Check tags on the remote**, for the remote of `remote.default` (`tag.remote-marks`).
    CheckTags,
    /// **Push tags…** (`tag.push-all`).
    PushTags,
    /// **Manage remotes** (`remote.manage`).
    ManageRemotes,
    /// **Switch Worktree…** (`worktree.switch`).
    SwitchWorktree,
    /// **Create Worktree…** (`worktree.create`).
    CreateWorktree,
    /// **Add Submodule…** (`submodule.add`).
    AddSubmodule,
    /// **Apply Patch…** (`patch.apply`).
    ApplyPatch,
    /// **Switch identity** (`identity.switch`).
    SwitchIdentity,
    /// **Sign in to GitHub** (`github.load-pull-requests`).
    SignInToGitHub,
    /// **Sign in to GitLab** (`hosting.load-merge-requests`).
    SignInToGitLab,
    /// **Check out a pull request…** (`hosting.checkout-pull-request`).
    CheckOutPullRequest,
    /// **Undo Last Operation** (`undo.last`).
    UndoLastOperation,
    /// **Review the resolutions of the conflicts** (`review.page`).
    ReviewConflicts,
    /// **Show files**: the Files page.
    ShowFiles,
    /// **Search in files…**: the Search page (`file-search.open`).
    SearchInFiles,
    /// **Choose the model that resolves conflicts** (`ai.choose-model`).
    ChooseAiModel,
    /// **Trusted folders…** (`trust.manage`).
    TrustedFolders,
    /// **Choose What New Worktrees Get…** (`worktree-setup.page`).
    ChooseWhatNewWorktreesGet,
    /// **Large Files (Git LFS)…**: the Large files page (`lfs.page`).
    LargeFiles,
    /// **Insights**: the Insights page (`insights.page`).
    Insights,
    /// **Show file history** (`file-history.file`), for the File page in front.
    ShowFileHistory,
    /// **Show history of selected lines** (`file-history.lines`).
    ShowLinesHistory,
    /// **Toggle file blame** (`blame.toggle-file`).
    ToggleFileBlame,
    /// **Toggle inline blame** (`blame.toggle-current-line`).
    ToggleInlineBlame,
    /// **Open commit of current line as a page** (`blame.open-line-commit`).
    OpenLineCommit,
    /// **Reveal commit of current line in the timeline** (`blame.reveal-line-commit`).
    RevealLineCommit,
    /// **Blame file before commit of current line** (`blame.previous`).
    BlamePrevious,
    /// **Toggle ignoring whitespace and moved lines in blame** (`blame.ignore-whitespace`).
    ToggleIgnoreWhitespace,
    /// **Toggle file blame in every file** (`blame.every-file`).
    ToggleEveryFile,
    /// **Remember How Conflicts Are Resolved…** (`rerere.turn-on`).
    RememberResolutions,
    /// **Stop Remembering How Conflicts Are Resolved** (`rerere.turn-off`).
    StopRememberingResolutions,
}

impl QuickCommand {
    /// Every command, in the order Quick search lists them: those that run now first.
    pub const ALL: [QuickCommand; 70] = [
        QuickCommand::OpenTimeline,
        QuickCommand::GoToCommit,
        QuickCommand::OpenCommitAsPage,
        QuickCommand::Refresh,
        QuickCommand::OpenFolder,
        QuickCommand::CloneRepository,
        QuickCommand::CreateRepository,
        QuickCommand::LoadMoreHistory,
        QuickCommand::LoadWholeHistory,
        QuickCommand::SelectRepository,
        QuickCommand::OpenWorkspaceFile,
        QuickCommand::OpenRepositoryInTab,
        QuickCommand::CloseTab,
        QuickCommand::ShowWhatIsRunning,
        QuickCommand::ShowBranches,
        QuickCommand::FilterBranchRail,
        QuickCommand::ShowCommandLog,
        QuickCommand::ShowTerminal,
        QuickCommand::NewTerminal,
        QuickCommand::RunTask,
        QuickCommand::ShowTasks,
        QuickCommand::ImportGroups,
        QuickCommand::ExportGroups,
        QuickCommand::OpenSettings,
        QuickCommand::Welcome,
        QuickCommand::AskGitardo,
        QuickCommand::ShowChanges,
        QuickCommand::ShowFiles,
        QuickCommand::SearchInFiles,
        QuickCommand::ChooseWhatNewWorktreesGet,
        QuickCommand::LargeFiles,
        QuickCommand::Insights,
        QuickCommand::ShowFileHistory,
        QuickCommand::ShowLinesHistory,
        QuickCommand::ToggleFileBlame,
        QuickCommand::ToggleInlineBlame,
        QuickCommand::OpenLineCommit,
        QuickCommand::RevealLineCommit,
        QuickCommand::BlamePrevious,
        QuickCommand::ToggleIgnoreWhitespace,
        QuickCommand::ToggleEveryFile,
        QuickCommand::CreateBranch,
        QuickCommand::CreateBranchWithNoHistory,
        QuickCommand::Fetch,
        QuickCommand::Push,
        QuickCommand::StashChanges,
        QuickCommand::ShowStashes,
        QuickCommand::Compare,
        QuickCommand::BrowseReflog,
        QuickCommand::FetchNotes,
        QuickCommand::PushNotes,
        QuickCommand::CleanUpBranches,
        QuickCommand::SetUpstream,
        QuickCommand::CheckTags,
        QuickCommand::PushTags,
        QuickCommand::ManageRemotes,
        QuickCommand::SwitchWorktree,
        QuickCommand::CreateWorktree,
        QuickCommand::AddSubmodule,
        QuickCommand::ApplyPatch,
        QuickCommand::SwitchIdentity,
        QuickCommand::SignInToGitHub,
        QuickCommand::SignInToGitLab,
        QuickCommand::CheckOutPullRequest,
        QuickCommand::UndoLastOperation,
        QuickCommand::ReviewConflicts,
        QuickCommand::ChooseAiModel,
        QuickCommand::TrustedFolders,
        QuickCommand::RememberResolutions,
        QuickCommand::StopRememberingResolutions,
    ];

    /// Whether what the command runs is built: the others are listed with **Not yet**, and choosing them does
    /// nothing.
    #[must_use]
    pub fn is_built(self) -> bool {
        self <= QuickCommand::ShowChanges
            || matches!(
                self,
                QuickCommand::ShowStashes
                    | QuickCommand::CheckTags
                    | QuickCommand::ReviewConflicts
                    | QuickCommand::ShowFiles
                    | QuickCommand::SearchInFiles
                    | QuickCommand::ChooseWhatNewWorktreesGet
                    | QuickCommand::LargeFiles
                    | QuickCommand::Insights
            )
    }

    /// The operation of the catalog the command runs on the File page in front: on the line of its cursor, or on the
    /// file it shows.
    #[must_use]
    pub fn file_page_operation(self) -> Option<&'static str> {
        match self {
            QuickCommand::ShowFileHistory => Some("file-history.file"),
            QuickCommand::ShowLinesHistory => Some("file-history.lines"),
            QuickCommand::ToggleFileBlame => Some("blame.toggle-file"),
            QuickCommand::ToggleInlineBlame => Some("blame.toggle-current-line"),
            QuickCommand::OpenLineCommit => Some("blame.open-line-commit"),
            QuickCommand::RevealLineCommit => Some("blame.reveal-line-commit"),
            QuickCommand::BlamePrevious => Some("blame.previous"),
            QuickCommand::ToggleIgnoreWhitespace => Some("blame.ignore-whitespace"),
            QuickCommand::ToggleEveryFile => Some("blame.every-file"),
            _ => None,
        }
    }

    /// Whether the command is offered only in a shallow clone: the fetches of more history (`sync.deepen`,
    /// `sync.unshallow`).
    #[must_use]
    pub fn is_for_shallow_clones(self) -> bool {
        matches!(self, QuickCommand::LoadMoreHistory | QuickCommand::LoadWholeHistory)
    }

    /// The operation of the catalog the command runs at `HEAD`, for the commands that run one: the window runs it once
    /// it is built.
    #[must_use]
    pub fn operation(self) -> Option<&'static str> {
        match self {
            QuickCommand::CloneRepository => Some("repo.clone"),
            QuickCommand::CreateRepository => Some("repo.init"),
            QuickCommand::LoadMoreHistory => Some("sync.deepen"),
            QuickCommand::LoadWholeHistory => Some("sync.unshallow"),
            QuickCommand::CreateBranch => Some("branch.create"),
            QuickCommand::CreateBranchWithNoHistory => Some("branch.create-orphan"),
            QuickCommand::Fetch => Some("sync.fetch"),
            QuickCommand::Push => Some("sync.push"),
            QuickCommand::StashChanges => Some("stash.push"),
            QuickCommand::CleanUpBranches => Some("branch.clean-up"),
            QuickCommand::SetUpstream => Some("branch.set-upstream"),
            QuickCommand::PushTags => Some("tag.push-all"),
            QuickCommand::ManageRemotes => Some("remote.manage"),
            QuickCommand::AddSubmodule => Some("submodule.add"),
            QuickCommand::Compare => Some("compare.choose"),
            QuickCommand::BrowseReflog => Some("reflog.browse"),
            QuickCommand::FetchNotes => Some("note.fetch"),
            QuickCommand::PushNotes => Some("note.push"),
            QuickCommand::ApplyPatch => Some("patch.apply"),
            QuickCommand::SwitchIdentity => Some("identity.switch"),
            QuickCommand::SignInToGitHub => Some("github.load-pull-requests"),
            QuickCommand::SignInToGitLab => Some("hosting.load-merge-requests"),
            QuickCommand::CheckOutPullRequest => Some("hosting.checkout-pull-request"),
            QuickCommand::UndoLastOperation => Some("undo.last"),
            QuickCommand::SwitchWorktree => Some("worktree.switch"),
            QuickCommand::CreateWorktree => Some("worktree.create"),
            QuickCommand::ChooseAiModel => Some("ai.choose-model"),
            QuickCommand::TrustedFolders => Some("trust.manage"),
            QuickCommand::RememberResolutions => Some("rerere.turn-on"),
            QuickCommand::StopRememberingResolutions => Some("rerere.turn-off"),
            _ => self.file_page_operation(),
        }
    }
}

impl QuickCommand {
    /// The card of the catalog the command does, for those Ask Gitardo may name (`help.show-me`): the operation it
    /// runs, or the feature of the window it shows.
    #[must_use]
    pub fn feature(self) -> Option<&'static str> {
        let window = match self {
            QuickCommand::GoToCommit => "search.go-to-commit",
            QuickCommand::OpenCommitAsPage => "commit-page.open",
            QuickCommand::OpenFolder => "repo.open-folder",
            QuickCommand::SelectRepository => "repo.select",
            QuickCommand::OpenWorkspaceFile => "repo.open-code-workspace",
            QuickCommand::OpenRepositoryInTab => "repo.open-tab",
            QuickCommand::CloseTab => "repo.close-tab",
            QuickCommand::ImportGroups => "tasks.import-groups",
            QuickCommand::ExportGroups => "tasks.export-groups",
            QuickCommand::RunTask => "tasks.quick-run",
            QuickCommand::Welcome => "welcome.page",
            QuickCommand::OpenSettings => "settings.edit",
            QuickCommand::ShowStashes => "stash.pane",
            QuickCommand::ReviewConflicts => "review.page",
            QuickCommand::SearchInFiles => "file-search.open",
            QuickCommand::ChooseWhatNewWorktreesGet => "worktree-setup.page",
            _ => return self.operation(),
        };
        Some(window)
    }

    /// The command of Quick search that does a card of the catalog, when there is one.
    #[must_use]
    pub fn of_feature(feature: &str) -> Option<QuickCommand> {
        QuickCommand::ALL
            .into_iter()
            .find(|command| command.feature() == Some(feature))
    }
}

/// **Search**: its icon and its word, with the keys `Ctrl K` after it, or its icon alone in a narrow window.
fn search_button(ui: &Ui<'_>) -> Button<'static> {
    if crate::line::is_narrow(ui) {
        Button::icon(icons::SEARCH, header_words::SEARCH_TOOLTIP).kind(ui::ButtonKind::Secondary)
    } else {
        Button::secondary(header_words::SEARCH)
            .with_icon(icons::SEARCH)
            .with_key_hint(header_words::QUICK_SEARCH_KEYS)
    }
}

/// The width **Search** takes in the header.
pub(crate) fn search_button_width(ui: &Ui<'_>) -> f32 {
    ui.button_size(&search_button(ui)).0
}

/// **Search** over the rectangle its caller clipped it to, which opens the picker of Quick search with nothing typed,
/// as `Ctrl+K` (`Cmd+K` on macOS) does anywhere in the window; with the picker over the window while it is open.
///
/// Feature: graph.search-button
pub fn quick_search_view(state: &QuickSearchState<'_>, ui: &mut Ui<'_>) -> Vec<Intent> {
    let mut intents = Vec::new();
    let opens = || Intent::Search(SearchIntent::OpenQuick(String::new()));
    if !state.is_open && ui.unclaimed_keys().into_iter().any(is_quick_key) {
        intents.push(opens());
    }
    let cell = ui.current_clip();
    if !cell.is_empty() {
        let clicked = ui.button("quick search", cell, &search_button(ui)).clicked;
        if clicked && !state.is_open {
            intents.push(opens());
        }
    }
    if state.is_open {
        intents.extend(picker(state, ui));
    }
    intents
}

/// The entry **Ask Gitardo: "<what is typed>"**, when something is typed and it finds no command (`help.page`).
fn ask_entry(state: &QuickSearchState<'_>, typed: &str) -> Option<QuickEntry> {
    if typed.trim().is_empty() {
        return None;
    }
    let commands = state
        .entries
        .iter()
        .filter(|entry| matches!(entry.choice, QuickChoice::Command(_)))
        .map(|entry| entry.label.as_str());
    if !ui::fuzzy::rank(typed, commands).is_empty() {
        return None;
    }
    Some(QuickEntry {
        label: crate::text::help::ask_about(typed),
        detail: crate::text::help::QUESTION.to_owned(),
        choice: QuickChoice::Ask(typed.trim().to_owned()),
    })
}

/// The picker of Quick search, and what was chosen in it; **Ask Gitardo: "…"** last when what is typed finds no
/// command.
fn picker(state: &QuickSearchState<'_>, ui: &mut Ui<'_>) -> Vec<Intent> {
    let typed = ui
        .picker_query("quick search picker")
        .unwrap_or_else(|| state.typed.to_owned());
    let ask = ask_entry(state, &typed);
    let items: Vec<PickerItem<'_>> = state
        .entries
        .iter()
        .map(|entry| PickerItem {
            label: &entry.label,
            description: &entry.detail,
        })
        .collect();
    let picker = Picker {
        placeholder: words::QUICK_SEARCH,
        items: &items,
        mode: PickerMode::Single,
        query: state.typed,
        checked: &[],
    };
    let last = ask.as_ref().map(|entry| PickerItem {
        label: &entry.label,
        description: &entry.detail,
    });
    let intent = match ui.picker_ending_with("quick search picker", &picker, last) {
        Some(PickerAnswer::Chose(index)) => state
            .entries
            .get(index)
            .or_else(|| ask.as_ref().filter(|_| index == state.entries.len()))
            .map_or(SearchIntent::CloseQuick, |entry| {
                SearchIntent::ChooseQuick(entry.choice.clone())
            }),
        Some(PickerAnswer::Cancelled) => SearchIntent::CloseQuick,
        // A picker of one item never answers with several.
        Some(PickerAnswer::ChoseMany(_)) | None => return Vec::new(),
    };
    vec![Intent::Search(intent)]
}

/// Whether a key opens Quick search: `Ctrl+K`, or `Cmd+K` on macOS.
fn is_quick_key(key: ui::KeyEvent) -> bool {
    matches!(key.key, Key::Character('k' | 'K')) && key.modifiers == Modifiers::CONTROL
}
