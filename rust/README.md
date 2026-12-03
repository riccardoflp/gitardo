# Gitardo

A desktop application for Git: the commit graph, the history and the everyday operations of Git, in a window of its own.
It is the desktop app of Gitardo, beside the extension for VS Code, and does everything the extension does. It is
written from scratch in Rust, with the standard library and libraries where they serve: for TLS, and for the window,
the text and the pixels.

Its documents say what every feature does, as a function, and the rules the code follows; it was written from them in a
clean room until its engine became the extension's too. The code has milestone M0 of the
[roadmap](../docs/desktop/07-roadmap.md): the workspace of crates, `cargo xtask check`, the kit of the tests and JSON
with comments; and M1: every read of git, what the model derives from it, the engine that runs features with its log and
the journal of Undo, and the first features, run from a terminal by `gitardo-cli`; and M2: a window on Windows, drawn by
the program itself, with its own fonts, themes and toolkit and the icons of Lucide, shown in `gitardo-demo`. The window does not show a
repository yet.

## The documents

| Document | What it says |
| --- | --- |
| [00 — The clean room](../docs/desktop/00-clean-room.md) | How the program was written from behavior, never from the extension's code, until D40 ended it. |
| [01 — The product](../docs/desktop/01-product.md) | The window, its panes and pages, and what replaces each thing the extension took from VS Code. |
| [02 — Architecture](../docs/desktop/02-architecture.md) | The crates, which may use which, how a click becomes a git command, threads, state, drawing. |
| [03 — Code rules](../docs/desktop/03-code-rules.md) | The numbered rules every line follows, and what `cargo xtask check` enforces. |
| [04 — Every feature is a function](../docs/desktop/04-feature-contract.md) | The four kinds of feature, their signatures, questions, plans, steps, and the template of a card. |
| [05 — The operating systems](../docs/desktop/05-platform.md) | What is asked of Windows, Linux and macOS, and how; text, fonts, HTTP. |
| [06 — Testing](../docs/desktop/06-testing.md) | Unit, golden, integration, view snapshots, application tests, performance. |
| [07 — Roadmap](../docs/desktop/07-roadmap.md) | The milestones, from the empty workspace to three systems, and the checks before a release. |
| [08 — Decisions](../docs/08-decisions.md) | Why git is run rather than reimplemented, which libraries are used and why, why drawing in software, the Timeline window; the open questions. |
| [Features](../docs/features/README.md) | The catalog: one card per feature, with its function, its plan and its acceptance list. |

Read 00, 01 and 04 first. Then the cards of the area you work on.

## Building

```bash
cargo build --release
cargo xtask check
```

`gitardo-cli` prints the state of a repository and runs a feature on it through the engine, as the window will:

```bash
cargo run --bin gitardo-cli -- state
cargo run --bin gitardo-cli -- branch.create name=fix/login mode=checkout
cargo run --bin gitardo-cli -- --yes undo.last
```

A question it has no answer for is printed with the `<key>=<answer>` that answers it; a plan that is shown before it
runs is printed, and runs with `--yes`.

`gitardo-demo` opens a window, on Windows only for now, with every widget of the toolkit: buttons, check boxes, input
boxes, a list of a million rows, splitters, menus, dialogs, a quick pick, find in page (Ctrl+F) and drag and drop. The
**More actions** menu at the top right switches between the system's theme, dark, light and the two high contrast
themes; the window follows the scale of its monitor.

```bash
cargo run --release --bin gitardo-demo
```

In the review of the resolutions of the conflicts, resting the pointer on a line of a conflict says in a hint who last
changed it, how long ago and with which commit, with a link that shows the commit in the timeline; nothing is drawn
beside the lines. The Merge page has the same hint on the lines of the current side, of the incoming side and of the
base. A conflict that comes more than once, in one file or in several, says how many others are the same, and
**Accept all N** on its card gives its resolution to the others and accepts them; **Accept** takes one alone. The
review has its keys: `F7` and `Shift+F7` go from conflict to conflict, the one in focus outlined, and on it `Alt+A`
accepts, `Shift+Alt+A` accepts all that are the same, `Alt+C` and `Alt+I` take a side, `Alt+Q` asks the AI, `Alt+M`
resolves by hand, `Alt+L` folds, and `Alt+W` writes what is accepted.

With the setting `conflicts.aiHistory`, off by default, the question to the AI about a conflict also says the date and
the summary of the commit that last changed each line of the two sides, and no author; the first time, what is sent is
said and nothing is sent until you agree.

Conflicts can be resolved and commit messages drafted by a language model, once `ai.provider` names one: `anthropic`
or `openai-compatible` over HTTP, or `copilot` for GitHub Copilot, which Gitardo asks through the GitHub Copilot CLI
with the user's own sign-in and subscription; the CLI is installed and signed in to by the user (`copilot login`).
The same provider answers **Ask Gitardo**, a page where a question about how to do something with Gitardo, in the
user's own words, is answered from the cards of the catalog, with the words of the controls as they are on screen; it is
opened from Quick search, where a question that finds no command is asked by the last entry, and from the **…** menu.
Under an answer, a button for each feature it named runs the operation as Quick search would, opens the page, or shows
where the feature is and says what to choose there. Nothing of the repository is sent with a question.

**Explain with AI**, in the menu of a commit, of commits selected and of a branch and on the comparison page, asks the
same provider what they do and why, from their messages and their diff: the answer comes on a page of its own, which
says in a line what was sent, the messages of at most 100 commits and 40,000 characters of diff, never a name of an
author. A branch is explained since it left another one, which is asked. **Draft release notes with AI** asks the
same commits for a draft of release notes, to copy. Nothing is sent until one of the two is chosen, and nothing is
written to the repository.

Gitardo runs on Windows, on macOS and on Linux; on Linux both on X11 and on Wayland, where the window, its title bar
and its menu, and the clipboard speak to the compositor itself, with no XWayland, wherever the compositor offers a
clipboard to programs (`ext-data-control` or `wlr-data-control`, as KDE Plasma and Sway do; on GNOME, through
XWayland).

The only program needed besides the Rust toolchain is `git`, 2.40 or later for the previews of conflicts. Building
needs the C compiler the Rust toolchain uses on the system, for the cryptography of the TLS library.

## License

MIT, as Gitardo.
