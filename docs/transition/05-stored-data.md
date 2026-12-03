# Stored data, in the extension and in the engine

What each app keeps between runs, side by side, and how the extension keeps what it keeps once the engine runs its
features. The rule does not change: a key of the workspace state, a setting, or a file Gitardo leaves in `.git` keeps
its name and its meaning ([extension/11-data.md](../extension/11-data.md), R14.2 of the extension's code rules). The
extension's side is [extension/11-data.md](../extension/11-data.md); the desktop's is read from
`rust/crates/app/src/persisted.rs` and `persisted/`, `rust/crates/settings/` and `rust/crates/app/src/settings/`, and the features that write files.

## Where each app keeps things

| What | The extension | Gitardo Desktop |
| --- | --- | --- |
| Settings of the user | VS Code's user settings, `gitardo.*` | `settings.json` in Gitardo's folder: `%APPDATA%\Gitardo Desktop`, `~/Library/Application Support/Gitardo Desktop`, `$XDG_CONFIG_HOME/gitardo-desktop` (`settings/src/folder.rs`) |
| Settings of a repository | `.vscode/settings.json` of the workspace folder, `gitardo.*` | `.gitardo/settings.json` of the repository (`settings/src/folder.rs`), with `.vscode/settings.json`'s `git.worktreeSymlinkFolders` and `git.worktreeIncludeFiles` read as a fallback (`features/src/worktree_setup/files.rs`) |
| Choices of the interface | VS Code's workspace state (8 keys) and each webview's state | `state.json` in Gitardo's folder, one per user, written whole (`persisted.rs`) |
| Secrets | none: GitHub through VS Code's sign-in, models through VS Code | the credential store of the system: the GitHub token, the key of the AI provider (`system::read_secret`) |
| Files in `.git` | `rebase-merge/gitardo-split` | `rebase-merge/gitardo-split` (`features/src/split.rs`), `gitardo-rebase-<time>/` (`features/src/message/edit.rs:189`, `rebase.rs:31`); from M19, `gitardo/task-groups.json` of the common git folder, the groups of tasks (`tasks.edit-groups`, D65) |
| Temporary files | `<temp>/gitardo-rebase-*/`, `<temp>/gitardo-<uuid>.patch`, `<temp>/gitardo-worktree-*/` | `<temp>/gitardo-<process>-<random>.<extension>` (`engine/src/readings.rs:72`) |

## Settings

The names coincide already: the desktop's key is the extension's without `gitardo.` (`settings/src/keys.rs` against
`extension/package.json`). 34 keys are in both; 10 are only in the extension and 13 only in the desktop. That is what
lets the extension send its settings to the engine as they are ([02-protocol.md](02-protocol.md#settings)).
`repositories.keepOpen` is in both since milestone M12, `true` by default in both since milestone M50
([D92](../08-decisions.md#d92--a-repository-chosen-is-shown-at-once-and-read-behind-what-it-shows-proposed)); in the
extension it is the extension's alone: the engine keeps the state of every repository opened anyway, and reads nothing of
the setting. `graph.compactRows` is in both since milestone M48, with the same meaning, `false` by default in the
desktop and `true` in the extension, whose wide Graph view has always been one line
([D90](../08-decisions.md#d90--the-extension-does-what-gitardo-desktop-does-and-the-differences-left-are-settled-proposed)):
only the views read it, and the engine nothing. `conflicts.aiHistory` is in both since milestone M56, off by default in
both, and the engine reads it when it writes the question about a conflict
([D98](../08-decisions.md#d98--the-ai-is-told-the-date-and-the-summary-of-the-commits-of-the-lines-of-a-conflict-when-the-user-turns-it-on-proposed)).

Only in the extension, and what becomes of each:

| Key | Becomes |
| --- | --- |
| `gitardo.conflicts.aiModel`, `gitardo.conflicts.aiEffort` | The desktop has `ai.model` and `ai.effort` for every use of AI. The extension keeps its two keys (they are on users' machines) and sends them as `ai.model` and `ai.effort`. Whether the extension gets `gitardo.ai.*` too is Q400. |
| `gitardo.flowDiff.collapseUnchanged` | The desktop's `diff.collapseUnchanged`; sent under that name. The Flow Diff stays in the extension, so only the webview reads it. |
| `gitardo.scm.stashButtons` | VS Code's Source Control only; never sent. |
| `gitardo.graph.islands` | The look of the Graph view; the desktop always has its islands (`graph.islands`). Sent as the others are; the engine reads nothing of it. |
| `gitardo.worktrees.branchFormat`, `gitardo.worktrees.inputs` | The desktop has `branches.format` and `branches.inputs` for every branch made from a format, the extension both pairs: the worktree's pair for a new worktree's branch. Sent as they are; the engine reads `worktrees.branchFormat` before `branches.format` for a worktree. That is a change to `features` (Q401). |
| `gitardo.worktrees.linkFolders`, `copyFiles`, `setupCommands` | The desktop reads them from `.gitardo/settings.json` and the user's `settings.json`, not from its settings of the window; the extension from VS Code's settings. Sent as settings while `host` is `"vscode"`, and written with `WriteSetting` (Q399). |

Only in the desktop, never sent: `theme`, `font.ui`, `font.code`, `font.size`, `editor.external`, `editor.wordWrap`,
`terminal.external`, `log.level` (the extension's is `logLevel` of `initialize`), `ai.endpoint`, `ai.provider` (sent as
`"vscode"`). `ai.provider` takes `copilot` since milestone M30, besides `anthropic` and `openai-compatible`: GitHub
Copilot through its CLI, with no key kept by Gitardo (`ai.copilot`); a window of before, which knew no such value,
reads it as no provider.

## The extension's workspace state

Each key stays where it is and keeps its name. None moves to the engine: the engine keeps nothing on disk while it runs
under the extension (`host` `"vscode"`).

| Key | Who reads and writes it once the engine runs |
| --- | --- |
| `gitardo.repository` | The extension, as today. |
| `gitardo.scope` | The extension; it sends the branches shown in `TimelineRequest.shown`. The desktop keeps the same thing as `branchesShown` in `state.json`. |
| `gitardo.favorites` | The extension; it sends them where a read needs them (none of the reads does today). The desktop's `favorites` in `state.json`. |
| `gitardo.commitFiles` | The extension's webviews. The desktop's `fileLayouts`. |
| `gitardo.recentComparisons` | The extension. The engine's `compare.choose` takes them as an answer given before it asks (`answers.recent_comparisons(RECENT)`, `features/src/compare/choose.rs:18`), as the desktop gives them from `state.json`: the extension puts them in `answers` of `feature/run`. |
| `gitardo.commitGraphDeclined` | The extension, since milestone M44: the roots of the repositories answered **Not for this repository** in the notice of git's commit-graph file (`upkeep.offer-commit-graph`). The desktop's `commitGraphDeclined` in `state.json`, by the folders of the main worktrees. |
| `gitardo.aiHistoryAgreed` | The extension, since milestone M56: `true` once the user agreed to what is sent to the language model of the commits of the lines of a conflict (`ai.history-notice`). The desktop keeps the same as `aiHistoryAgreed` in `state.json`, for the user. |
| `worktreeSetupOffered` | The extension, from `Settings` as `worktrees.setupOffered` (the desktop's `FeatureSettings::worktrees.setup_offered`), written on the follow-up the feature gives. |
| `worktreeInputs` | The extension, carried out from `RememberInputs`. The desktop's `branchInputs` in `state.json`. |

The webviews' own state (widths, folds, drafts, which groups are open) does not move: it is the interface's.

Gitardo Desktop keeps one more key of its own in `state.json` since milestone M13: `branchesListed`, for each repository
folder what its branch rail lists by its own filter (`refs.listed`), in the shape of `branchesShown` (a preset by its
name, the kinds listed, or the full names ticked), kept apart from it and for the 20 repositories chosen last; nothing
is kept for a repository whose rail lists everything. Since milestone M14 the sizes of the panes of each workspace
(`panes`) have `filesTree` too, the width of the tree of the Files page beside a file opened from it
(`file-view.beside-files`), absent where it starts; since milestone M16, `changesColumn`, the width of the column of
the Changes page beside a file opened from it (`changes.beside-file`), absent where it starts; since milestone M26,
`searchResults`, the width of the results of the Search page beside the preview (`file-search.preview`), absent where
it starts; and since milestone M26 a key of its own, `fileSearches`, for each repository folder what its Search page
searches (`file-search.remember`): what is typed, the switches, the mode, the scope with the path **Search here** named,
**Include** and **Exclude**, only what differs from a first search, for the 20 repositories searched last; nothing is
kept for a repository whose search is as a first one is, and an entry in a shape the version does not know is left
out. Since milestone M44 it keeps `commitGraphDeclined`, the folders of the main worktrees of the repositories whose
notice of git's commit-graph file was answered **Not for this repository** (`upkeep.offer-commit-graph`), in the order
they were, none cut, left out while it is empty; the extension keeps the same under `gitardo.commitGraphDeclined`. The extension's
references have their own filter since phase 3 of M13, kept under `gitardo.branchesListed` in the workspace state, in
the shape of `gitardo.scope`; the engine reads neither, since what the references list is drawn by the webviews alone.

Since milestone M14 the entry of each workspace in `panes` of the desktop's `state.json` also keeps its bottom panel
(`panel.bottom`): `panelShown` (`true` while it is shown, left out otherwise), `panelHeight` (the height dragged, in
logical pixels, left out while it is where it starts) and `panelTab` (`"commandLog"`, `"activity"` since milestone
M18, or `"tasks"` since milestone M19, left out for the terminal). The extension has nothing of the kind: its panel is
VS Code's.

Since milestone M16 the same entry keeps the side column (`repo.side-column`): `repositories` among its sizes (the
height of **Repositories** dragged, its heading included, in logical pixels, left out while it is where it starts),
and `repositoriesFolded` and `branchesFolded` (`true` while that section is folded, left out otherwise). `rail` and
`railHidden` keep their names and now say the width of the side column and whether it is put away. Since phase 13 it
also keeps `foldedTabs`, the folders of the repositories open whose worktrees and submodules are folded under their
rows (`repo.group-tabs`), left out when none is. Since milestone M24 it keeps the **Changes** section between them
(`changes.section`): `changesSection` (its height dragged, its heading included, in logical pixels, left out while it
is where it starts) and `changesFolded` (`true` while it is folded, left out otherwise); no key before them changed
its name or its meaning. The extension has nothing of the kind: its repositories and its
branches are VS Code's side bar.

## Files in `.git` and in the temporary folder

- **`gitardo-split`**, in `rebase-merge` of the worktree's git folder: the same name and the same meaning in both apps.
  A split stopped by the extension's TypeScript is continued by the engine, and the other way round. Nothing to do.
- **The files of an interactive rebase**: the extension writes them to `<temp>/gitardo-rebase-*/` (`actions.ts:900`),
  the desktop to `<git folder>/gitardo-rebase-<time>/` (`message/edit.rs:189`). The engine's place is the better one: it
  is on the same disk as the repository, it is removed with it, and the folder left by a rebase that stopped is beside
  the rebase and not in the temporary folder (the extension's [RS7](../extension/13-risks.md)). The extension takes the
  engine's place when the rebase area moves, a CHANGELOG entry; a folder `<temp>/gitardo-rebase-*` left by an older
  version is not looked at by either.
- **A patch from the clipboard**: both write it to the temporary folder and delete it after. Only the name differs;
  nothing reads it back.
- **The groups of tasks**, from M19: the desktop keeps them in `gitardo/task-groups.json` of the common git folder,
  shared by every worktree (`tasks.edit-groups`). The extension has no tasks of its own: Run My Tasks keeps its groups in
  VS Code's global state, and **Import groups…** and **Export groups…** carry them from one to the other by a file.
- **The ignored entries of a worktree**: the extension writes the patterns to a temporary folder; the desktop gives them
  to `git ls-files` on its standard input. Nothing is kept.

## How to make them coincide

1. **Settings**: nothing to rename. The extension sends its keys without the prefix; the two that the desktop names
   otherwise (`conflicts.aiModel` → `ai.model`, `conflicts.aiEffort` → `ai.effort`, `flowDiff.collapseUnchanged` →
   `diff.collapseUnchanged`) are mapped by the extension in the one function that builds `Settings`. A setting added
   later is added to the desktop first (D39) with its name, and to the extension as `gitardo.<that name>`.
2. **The workspace state**: unchanged, owned by the extension.
3. **Files in `.git`**: the engine's names, which are a superset; the move of the rebase files is said in the CHANGELOG.
4. **The desktop's `state.json`** is not read by the extension, nor the extension's workspace state by the desktop:
   a user of both apps chooses favorites twice. Sharing them is an idea, not part of this work.
5. A test of the extension sends the `Settings` of a workspace with every `gitardo.*` key set and checks the engine's
   `FeatureSettings` field by field, so a key that is misnamed on one side fails ([07-rules.md](07-rules.md)).
