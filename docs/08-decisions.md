# Decisions

The decisions that shape Gitardo, its engine and its two apps, Gitardo Desktop and the extension for VS Code, each with
why and what was rejected, and the questions still open. A decision is never edited away: when it changes, a new one
replaces it, and the old one says *Replaced by*.

*Source: Michael Nygard, "Documenting Architecture Decisions" (2011).*

## How they are numbered

The two apps had a list each until they came into one repository. Gitardo Desktop's decisions and questions keep their
numbers, since its code, its cards and its commits cite them: D1 to D22 and Q1 to Q374. The extension's come after
them: its D1 to D14 are D23 to D36 here, and its Q1 to Q18 are Q375 to Q392, so that a number found in an old commit of
the extension is its own number minus 22, or minus 374. Decisions taken for the one repository start at D37.

| Decision | Here | | Question | Here |
| --- | --- | --- | --- | --- |
| D1 | D23 | | Q1 | Q375 |
| D2 | D24 | | Q2 | Q376 |
| D3 | D25 | | Q3 | Q377 |
| D4 | D26 | | Q4 | Q378 |
| D5 | D27 | | Q5 | Q379 |
| D6 | D28 | | Q6 | Q380 |
| D7 | D29 | | Q7 | Q381 |
| D8 | D30 | | Q8 | Q382 |
| D9 | D31 | | Q9 | Q383 |
| D10 | D32 | | Q10 | Q384 |
| D11 | D33 | | Q11 | Q385 |
| D12 | D34 | | Q12 | Q386 |
| D13 | D35 | | Q13 | Q387 |
| D14 | D36 | | Q14 | Q388 |
|  |  | | Q15 | Q389 |
|  |  | | Q16 | Q390 |
|  |  | | Q17 | Q391 |
|  |  | | Q18 | Q392 |

## The decisions of Gitardo Desktop, D1 to D22

## D1 — The git executable, not a library

Gitardo Desktop runs the `git` on the `PATH` for every read and every operation, as the extension does.

- The command preview, the log and "do it again in a terminal" need real git commands.
- Hooks, credentials, `fsmonitor`, signing, `includeIf`, worktrees, sparse checkouts and every configuration of the
  user work because git itself runs.
- Writing git's object store, packs, index and merge machinery from scratch would be most of the project, and would
  still differ from git in its corners.

The cost is a process per read; it is paid back by asking git for many things at once, by machine formats, and by
reading only what a view needs.

## D2 — No dependencies

*Replaced by [D20](#d20--libraries-where-they-serve). It had been narrowed by
[D16](#d16--libraries-for-the-window-the-text-and-the-pixels), which let in the libraries of the window, the text and
the pixels.*

No crate from outside the workspace (see [02-architecture.md](desktop/02-architecture.md#dependencies)), with
one exception, TLS ([D13](#d13--one-library-for-tls)). Everything the program does is in this repository, readable, and changeable without waiting for anyone. The price is
that some parts are written here that a library would give: fonts, PNG, deflate, JSON, diffs. Each is written from its
public specification and kept small by doing only what Gitardo needs.

## D3 — Drawing in software

The program draws every frame into a buffer of pixels, and the system only shows it. One drawing code for every system,
deterministic snapshots, and no GPU API to bind. A window of 2560 × 1440 at 60 frames a second is within what a CPU
does when only the regions that changed are drawn. A GPU backend, through the system's APIs, can come later behind the
same `render` interface if measurements ask for it.

## D4 — Our own text rendering

*Replaced by [D16](#d16--libraries-for-the-window-the-text-and-the-pixels) and
[D18](#d18--the-fonts-come-with-the-program).*

Fonts are read and rasterized by Gitardo, not by the system, so that text looks and measures the same everywhere and the
snapshots are stable. The first release covers Latin, Greek, Cyrillic, CJK characters one by one, and symbols; it does
not shape right-to-left or complex scripts, nor draw color emoji. File names and messages in those scripts are still
shown, character by character.

## D5 — HTTPS through curl

*Replaced by [D13](#d13--one-library-for-tls).*

The standard library has no TLS, and writing TLS and its cryptography here would be a risk no one should take.
`curl` is on every supported system and speaks to the system's certificates. Gitardo runs it as it runs git, with the
request on standard input so that tokens never show in the list of processes. The alternatives were the system's own
HTTP APIs (WinHTTP, NSURLSession, nothing standard on Linux), which would mean three implementations.

## D6 — Windows first

The maintainer works on Windows, and Windows has the most corners (junctions, folders held by other programs, line
endings). Linux and macOS come after the program is complete on Windows, behind the same `platform` interface.

## D7 — One store, reduced on the UI thread

All state of a window is in one store, changed only by `reduce(state, message)`. Views are functions of it. This makes
every change traceable to a message and every view testable by giving it a state.

## D8 — Features as pure functions

Every operation is a pure function that asks questions, asks for reads, refuses, or returns a plan (see
[04-feature-contract.md](desktop/04-feature-contract.md)). Questions, previews, the log, Undo and tests are written once in the
engine and work for every feature.

## D9 — The diff and merge are Gitardo's own pages

There is no editor of VS Code to fall back on, so the Flow Diff and the Flow Merge of the extension become the only
diff and merge of the application, and Gitardo has its own text editor for the editable sides, the File page and blame.

## D10 — The AI provider is configured, not discovered

VS Code offered the language models of the user's account. Here the user names a provider, a model and a key
(`ai.*` settings, key in the credential store). Nothing is sent until the user asks, as in the extension.

## D11 — GitHub through git's credentials

The token for GitHub comes from `git credential fill` for `https://github.com`, which works with the credential
manager most users already have, or from a token the user gives, kept in the system's credential store. Gitardo never
opens a sign-in page on its own and never signs in for the user.

## D12 — Numbers that are Gitardo Desktop's own

Where the extension had no number because VS Code decided (the length of the log, the size of the undo journal), the
cards give one and say it is new: the command log keeps 10,000 lines, the journal 50 entries per repository.

## D13 — One library, for TLS

*Replaces [D5](#d5--https-through-curl). How its libraries are kept in their crate is now
[D22](#d22--libraries-with-judgment), and the allowlist it speaks of is gone; why these are the ones for TLS, and why
only `crates/tls` uses them, still stands.*

Gitardo speaks HTTPS itself for two things only: the API of GitHub and the AI provider. Fetching, pulling, pushing and
cloning, over HTTPS or SSH, are done by the `git` process, which has its own TLS and runs the system's `ssh`; they need
nothing of this.

TLS and its cryptography are the one part not written here: a mistake there is a security hole, not a bug, and the
cryptography must be checked by people who do only that. So D2 has one exception:

- **`rustls`**, TLS 1.2 and 1.3 written in Rust, with **`ring`** as its cryptography, and only the features it needs
  (`default-features = false`; `std`, `tls12`, `ring`);
- **`rustls-native-certs`**, which reads the root certificates the system trusts, so that a company's own certificate
  authority is trusted as it is by the browser and by git.

How the exception is kept an exception:

- These crates, and the packages they bring with them, are the only packages of `Cargo.lock` outside the workspace.
  Their names and exact versions are in `xtask/allowed-packages.txt`, and `cargo xtask check` fails on any other
  package, or on another version of these.
- Only `crates/tls` depends on them. It gives the rest of the program an interface of Gitardo's own, a stream that
  reads and writes, opened with a host name and a port, so that replacing the library changes that crate only. No type
  of the library appears outside it.
- HTTP itself is Gitardo's: HTTP/1.1, chunked bodies, server-sent events and proxies, over `std::net::TcpStream` and
  that stream, in `crates/http`.
- Updating them is a commit of its own that says why (a security advisory, a fix that Gitardo needs) and changes the
  allowlist in the same commit.
- Their own build scripts and `unsafe` are theirs: the rules R1.2 and R5 are about the crates of the workspace.

Why not the others:

- **`curl` as a process** (D5): a process per request, a different curl on each system, errors that are harder to tell
  apart while an answer streams, and a token that passes through another program.
- **`native-tls`**: on Linux it needs OpenSSL installed, and it behaves differently on each system.
- **`aws-lc-rs`** in place of `ring`: it needs CMake and NASM to build on Windows.
- **Writing TLS here**: no.

## D14 — The types of the contract are in `model`

*Answers a question of the implementation side, 2026-11-12.*

The types every feature speaks in (`Context`, `Answers`, `Outcome`, `Question`, `Query`, `Refusal`, `Plan`, `Step`,
`Danger`, `Undo`, `FollowUp`, `Target`) are data of the domain, as `RepositoryState` is, and live in `model`. `features`
returns them; `engine` runs the plans, answers the queries and keeps the journal of Undo, so `engine` uses `model`
directly. The engine calls a feature as a plain function, `fn(&Context, &Answers) -> Outcome`, that `app` hands it: it
needs no edge to `features`.

## D15 — `app` may use every crate below it

*Answers Q6, 2026-11-12.*

`app` owns the windows and the event loop, draws the frame, keeps the store and reads the settings, so it uses
`platform`, `ui`, `render`, `model` and `git` as well as what the picture drew. It may use every crate of the workspace
but `testkit` (a dev-dependency only) and `xtask`; nothing uses `app`.

## D16 — Libraries for the window, the text and the pixels

*The maintainer's decision, 2026-11-12. Narrows [D2](#d2--no-dependencies), replaces
[D4](#d4--our-own-text-rendering), answers Q24, Q25, Q26 and Q28. How its libraries are kept in their crates is now
[D22](#d22--libraries-with-judgment), and the allowlist it speaks of is gone; which libraries, and why, still stands.*

The first version of milestone M2 wrote the window of Windows, the reader and rasterizer of TrueType fonts and the
rasterizer of shapes here. They worked, but they are the parts where a library gives the most and Gitardo's own code
the least: text that needs shaping (Arabic, Indic scripts, right-to-left, emoji in color, which commit messages do
have), input methods, screen readers, and a window on Linux and macOS, each of which would be thousands of lines of
calls to the system. The toolkit above them, which gives Gitardo its look and its speed, stays Gitardo's own.

The libraries let in, each used by the crates named and by no other:

| Library | For | Used by |
| --- | --- | --- |
| `winit` | Windows, input, input methods, scale, cursors, the event loop, on Windows, Linux (X11 and Wayland) and macOS | `platform` |
| `softbuffer` | Showing a frame of pixels drawn in memory in a window | `platform` |
| `arboard` | The clipboard | `platform` |
| `rfd` | The system's dialogs to choose a folder or a file | `platform` |
| `accesskit`, `accesskit_winit` | What is on screen, told to the screen reader of the system | `ui` (`accesskit`, the tree of what is drawn), `platform` (`accesskit_winit`) |
| `tiny-skia` | Shapes, paths, anti-aliasing, images | `render` |
| `cosmic-text` | Text: fonts, shaping, right-to-left, fallback fonts, emoji, line breaking, the glyphs | `render` |

How they are kept in their place:

- Their names and exact versions, and the packages they bring, are in `xtask/allowed-packages.txt`, each with the crates
  of the workspace that may depend on it; `cargo xtask check` fails on a package not listed, at another version, or used
  by another crate.
- No type of `winit`, `softbuffer`, `arboard`, `rfd`, `tiny-skia` or `cosmic-text` appears in the interface of
  `platform` or `render`: the rest of the program sees the types of Gitardo, so that replacing a library changes one
  crate. The one exception is the tree of `accesskit`, which is plain data that `ui` builds and `platform` hands over.
- Drawing stays in software ([D3](#d3--drawing-in-software)): `tiny-skia` and `cosmic-text` draw into the frame buffer
  of `render`, and `softbuffer` shows it. A GPU backend is still a later decision.
- `ui` keeps its own types of input, which `app` makes from those of `platform` (Q25), and the toolkit, its widgets,
  its layout and its look are Gitardo's.
- The program still writes the rest itself: git, the engine, the features, diffs, JSON, PNG, HTTP, and the parts of the
  system no library above covers (junctions, killing a tree of processes, the credential store, watching files), behind
  `platform`.
- Updating one is a commit of its own that says why and changes the allowlist.

Why not a whole toolkit:

- **gpui** (the toolkit of the Zed editor): no release since October 2025; using it means depending on the repository
  of Zed.
- **iced**: no screen reader support and no list that draws only the rows in sight; restyling it to a look of
  Gitardo's own costs about what the toolkit already written cost.
- **egui**: the weakest text of all (no right-to-left, no emoji in color, no fonts of the system), and its look fights
  every change.
- **Slint**: a markup language of its own and a licence to weigh, for views that are mostly drawn by hand, like the graph.
- **A web view** (Tauri): not a program drawn in Rust, and several hundred megabytes of memory.

## D17 — The Timeline: a window of Gitardo's own

*The maintainer's decision, 2026-11-12. Replaces the window of the first version of [01-product.md](desktop/01-product.md),
which was shaped like VS Code, and answers Q27. [D21](#d21--islands-a-bar-of-views-and-a-status-bar) adds a status bar
and a bar of views, and makes Quick search a button.*

The window is not a copy of an editor's: there is no side bar of folding panes, no row of tabs, no panel and no status
bar. The history is the window, and everything else opens from it.

- **The timeline** fills the middle: the commits with their lanes, two lines a row (the subject; the author, the date),
  labels as pills in the color of their lane. The uncommitted changes are a **draft** at its top: the message of the
  next commit and a **Commit** button, with **Review** for the files.
- **The branch rail**, on the left, lists the branches in the colors of their lanes, so it is also the legend of the
  graph; then the remote branches, and what is kept aside: stashes, worktrees, tags.
- **The inspector**, on the right, is the selected commit as a card: its message, its author, its files, its actions.
- **The header** holds the repository, the branch and how far it is from its upstream, **Quick search** (`Ctrl+K`,
  `Cmd+K` on macOS: commits, branches, files and commands in one field), what is running, **Sync**, and the
  **Activity** drawer with the command log and the tasks.
- **Pages** (a commit, a comparison, a diff, a merge, the conflicts, a file, the settings) open in place of the timeline
  with a trail to come back; `Ctrl+Tab` goes through the pages open.
- The look is calm and warm: a dark graphite or a light paper ground, one accent, the lanes in four colors told apart by
  lightness as well as hue, rounded rows and cards, Inter for the interface and JetBrains Mono for hashes and code
  ([D18](#d18--the-fonts-come-with-the-program)). The themes are dark, light, and the two of high contrast.

The pictures of the direction chosen are the canvas *Gitardo Desktop directions*, artboards *A · Timeline*.

## D18 — The fonts come with the program

*2026-11-12. Replaces the system fonts of the first version of [05-platform.md](desktop/05-platform.md).*

Inter (for the interface) and JetBrains Mono (for hashes and code), both under the SIL Open Font License, are part of
the program, in `crates/render/fonts/` with their licences. The text looks and measures the same on every system, and
the snapshots of the tests are drawn with the same fonts as the program. A character neither has is looked for in the
fonts of the system, through `cosmic-text`. The settings `font.ui` and `font.code` can name a font of the system
instead.

## D19 — The answers about the Timeline window

*The maintainer's decision, 2026-11-12. Answers Q37, Q38, Q39 and Q40, asked when the catalog moved to the Timeline
([D17](#d17--the-timeline-a-window-of-gitardos-own)).*

- **Sync** (Q37). A click on **Sync** in the header fetches, pulls as the settings of how to pull say, then pushes what
  is ahead (`sync.sync`); fetch, pull and push, with their other ways, stay in its menu, and **Branch**, **Stash**,
  **Undo** and **Refresh** stay entries of the **…** menu of the header. One click does what the counts on it promise,
  as other Git clients do.
- **The commits of what is checked out** (Q38) are the timeline narrowed to the branch checked out
  (`filter.show-only`), read by `graph.read-commits`, with what is not pushed ringed by `graph.unpushed`; the cards
  `commits.view`, `commits.read-log` and `commits.push-state` are gone, with their code. One history, read once, with
  the filter and the search of the timeline, instead of a second list.
- **The branch rail** (Q39). A click on a branch narrows the timeline to its history and selects its tip, and a second
  click brings the whole history back; a tag, a stash or a worktree still goes to its commit. The lists of **Kept
  aside**, **Submodules** among them, start closed and the others open, and each remote has a heading of its own.
  The rail is the legend and the filter of the timeline.
- **The draft** (Q40) shows the message, **Commit**, **Review** and the counts only; **Amend last commit**, the button
  that drafts the message with the AI and the identity are on the Changes page only, which is also where one commits
  while the timeline is narrowed to branches that do not hold the commit checked out. The draft stays a calm card, and
  the rest of the commit box is where there is room for it.

## D20 — Libraries where they serve

*Replaced by [D22](#d22--libraries-with-judgment), which keeps its reasons and drops the allowlist.*

*The maintainer's decision, 2026-11-12. Replaces [D2](#d2--no-dependencies). [D13](#d13--one-library-for-tls) and
[D16](#d16--libraries-for-the-window-the-text-and-the-pixels) stay as the reasons for the libraries they name.*

Writing everything here was meant to keep the program readable and free of other people's schedules. D16 showed the
price: the parts a library does well (text, the window, the screen reader) cost the most to write and gave the least,
and the time went there instead of into the features. From now on a crate of the workspace may depend on a library
from crates.io when the library does a job better than code written here would: highlighting code, watching files,
the credential store, property tests, and the like.

What a library must be:

- under a licence that MIT code may use: MIT, Apache-2.0, BSD, ISC, Zlib, Unicode, or MPL-2.0 used unchanged;
- kept up, with a release in the last year, or small and finished;
- built by Cargo alone. A library that needs a C compiler, CMake or a library installed on the system is a decision of
  its own, as `aws-lc-rs` was in D13;
- used with the fewest features that work, named in the `Cargo.toml` that uses it.

How libraries are kept in their place:

- `xtask/allowed-packages.txt` names each library a manifest names, with the crates of the workspace that may use it,
  and `cargo xtask check` fails on a library not listed there or used by a crate it does not name. The versions are
  those of `Cargo.lock`, and what the libraries bring is not listed. Adding a library is a line in that file, in the
  commit that first uses it, which says why.
- The pure crates (`features`, `model`, `text`, `json`) use only libraries that do no I/O, start no thread and read no
  clock ([R3](desktop/03-code-rules.md)).
- The types of a library stay in the crates the allowlist names for it, so that replacing it changes those crates only.
- The build scripts and procedural macros of libraries are theirs (a `derive` of `serde` is fine). The crates of the
  workspace still have none of their own.
- `git` is still run as a program, not replaced by a library ([D1](#d1--the-git-executable-not-a-library)), and the
  clean room still holds: a library is used through its interface and its documentation, never copied
  ([00-clean-room.md](desktop/00-clean-room.md)).
- What is already written here (PNG, deflate, JSON, diffs, HTTP, the file watcher, the credential store) stays until a
  library is worth the change. Each replacement is a commit of its own, and the tests stay as they are.

## D21 — Islands, a bar of views and a status bar

*The maintainer's decision, 2026-11-14. Changes [D17](#d17--the-timeline-a-window-of-gitardos-own) where it said there
is no status bar and that Quick search is a box of the header; the rest of D17 stays.*

The window was one flat ground with the inspector as its only card, and two boxes of text one above the other (Quick
search in the header, the search of the timeline) that looked alike and did different things. The maintainer chose,
among three drafts, the one with a bar of views.

- **Islands.** The header, the branch rail, the timeline and the inspector, or the page shown, are each a rounded card
  of their own, an **island**, on a ground one step darker in the dark themes and one step deeper in the light ones,
  with a gap between them. The gap is where the panes are dragged to be resized. In the high contrast themes the
  islands are told apart by their border.
- **The bar of views**, a column of icons on the left edge of the window, outside the islands: **Timeline**,
  **Changes** with the number of changed files, **Files** and **Compare**, then, at its foot, **Activity** and
  **Settings**. Each shows its place with one click; the one shown is marked. It does not replace the draft, the trail
  or `Ctrl+Tab`: it is one more way to the same places, always in the same spot.
- **A status bar**, a line of small text at the foot of the window, outside the islands: what is running on the left,
  which opens the Activity drawer, as the indicator of the header did; on the right the identity commits are made
  with, which a click switches, as on the Changes page. Nothing is only there.
- **Quick search is a button**, **Search** with `Ctrl K` beside it, since the box only ever opened the picker. When the
  window is narrow it keeps its icon. The one box of text left at the top is the search of the timeline, with the
  branch filter beside it.

The pictures of the drafts are the page *Gitardo Desktop a riquadri*, variant C.

## D22 — Libraries with judgment

*The maintainer's decision, 2026-11-14. Replaces [D20](#d20--libraries-where-they-serve): the allowlist and its check
are gone. [D13](#d13--one-library-for-tls) and [D16](#d16--libraries-for-the-window-the-text-and-the-pixels) stay as
the reasons for the libraries they chose.*

The allowlist made every library a stop to ask, and the stop gave little once D20 let libraries in: the choice is still
worth thinking about, but whoever writes the code makes it, and says why in the commit. Libraries are not to be
avoided; they are to be chosen. A crate of the workspace may depend on a library from crates.io when it does the job
better than code written here would.

What to weigh before adding one:

- **What it saves against what it brings.** A library for text, a window or TLS saves years; one for twenty lines
  that are easy to write saves nothing, and brings its packages, its build time and its updates.
- **Whether one already used does the job.** Two libraries for the same job is one too many.
- **Whether it is kept up**: a release in the last year, or small and finished, and more than one person behind it
  for the parts that matter.
- **What it needs to build and to run.** A C compiler, CMake or a library installed on the system (WebKitGTK on
  Linux, for a web view) is a cost to say in the README, next to what the program needs.
- **The fewest features that work**, named in the `Cargo.toml` that uses it.
- **Its licence**, the one thing not weighed: MIT code must be able to use it (MIT, Apache-2.0, BSD, ISC, Zlib,
  Unicode, or MPL-2.0 used unchanged). A library under another licence is not used.

What still holds, because it keeps a library easy to replace rather than because it limits which:

- A library is used by the crate whose job it serves, behind that crate's interface: no type of it appears in the
  interface, so that replacing it changes that crate only ([R1.6](desktop/03-code-rules.md)). Where a type has to cross, as
  the tree of `accesskit` does between `ui` and `platform`, the code says why.
- The pure crates (`features`, `model`, `text`, `json`) use only libraries that do no I/O, start no thread and read no
  clock ([R3](desktop/03-code-rules.md)).
- TLS and cryptography only through `crates/tls` ([D13](#d13--one-library-for-tls), [R1.5](desktop/03-code-rules.md)).
- `git` is run as a program ([D1](#d1--the-git-executable-not-a-library)), and the clean room holds: a library is used
  through its interface and its documentation, never copied ([00-clean-room.md](desktop/00-clean-room.md)).
- The crates of the workspace still have no build script and no procedural macro of their own
  ([R1.2](desktop/03-code-rules.md)); those of libraries are theirs. No crate depends on a folder outside the workspace.
- The commit that adds a library says why in its message, and an update that changes what the program does is a
  commit of its own.

`cargo xtask check` no longer reads a list of libraries. It still fails on a build script or a procedural macro of the
workspace, and on a dependency on a folder outside it.

## The decisions of the extension, D23 to D36

The choices Gitardo is built on, each with why and what was rejected. A decision is never edited away: when it changes,
a new one replaces it, and the old one says *Replaced by*. Most of these were made while the code was written and are
reconstructed here from the history and from the maintainer's words; they say so. Where the reason is not known, it is
an open question at the end, not a guess.

## D23 — A VS Code extension, with its views in the panel and the Source Control side bar

*D1 of the extension until the two apps shared one repository.*

Gitardo lives inside VS Code: the graph in the bottom panel next to the terminal, its other views in the Source Control
side bar under VS Code's own, its pages as editor tabs. It has no icon of its own in the activity bar: git already has
its place there, and a second one would split it. The views were first in a container of their own; they moved to the
Source Control side bar in `3d5998b`. A standalone application is a separate project, not a mode of this one.

*Reconstructed from `d790289` and `3d5998b`, and from the maintainer's choice of the three zones of the graph.*

## D24 — Run the git executable, never a library

*D2 of the extension until the two apps shared one repository.*

Gitardo runs `git` from the `PATH` for everything it reads and does, with the arguments as a list and no shell. What it
shows is then what git would do for the user in a terminal, with the user's configuration, hooks, credentials and
version, and the user can run the same commands. A library (isomorphic-git, libgit2 bindings) was not used: it would
behave differently from the user's git in the corners (hooks, filters, configuration) and add a native or large
dependency. The cost: a process per command, and parsing what git prints.

*Reconstructed from `d790289` and the README's Command preview.*

## D25 — React for the views, Monaco only where text is edited

*D3 of the extension until the two apps shared one repository.*

Every view and tab is one React bundle, picked by the `data-view` of the page. Monaco, which is heavy, is loaded only by
the Flow Diff and the Flow Merge, where text is compared and edited side by side; the colors of code elsewhere come
from shiki, loaded on demand. *Reconstructed from the maintainer's choice of React, `137bfd1` and `9e97d6e`.*

## D26 — An operation is a GitOp built before it runs

*D4 of the extension until the two apps shared one repository.*

Everything that changes the repository is first data: a title, the exact commands, whether it can lose work, what
Gitardo writes itself, and what to offer if git refuses. One function, `Controller.run`, asks, runs, logs and reads
again. That gives the command preview, the log and Undo to every operation for nothing, and lets the tests run an
operation's commands on a real repository without VS Code. The questions an operation asks are still asked by its case
of `resolveAction`, with VS Code's dialogs, rather than returned as data: moving them would make every operation
testable without VS Code, but costs a rewrite of `actions.ts` for features that work; it is not planned. See
[the feature contract](extension/04-feature-contract.md#an-operation-as-it-is-built-today).

*Reconstructed from `src/git/ops.ts` and AGENTS.md, "From a click to git".*

## D27 — Show the exact commands, and always ask before losing work

*D5 of the extension until the two apps shared one repository.*

`gitardo.commandPreview` set to `all` shows the commands of every operation before they run; `off`, the default, asks
only before what can lose work or rewrite history, which is asked whatever the setting. The commands shown are the ones
that run, with no flag added after. The alternative, asking before everything always, was rejected as noise; asking
before nothing, as unsafe.

*Reconstructed from the maintainer's choice at the start of the project (then `gitar.commandPreview`).*

## D28 — Undo reads the reflog, and remembers only what it cannot tell

*D6 of the extension until the two apps shared one repository.*

**Undo** takes back the last operation by reading the reflog of `HEAD`, so it also undoes what was done in a terminal,
and undoing twice redoes. What leaves no trace there (a deleted branch, a dropped stash, conflicts resolved, a squash
merge, a series of commits made in one operation) Gitardo remembers itself, in memory, for as long as the top of the
reflog stays what it was. It is not kept across a reload of the window: a stale undo that moves a branch is worse than
none. *Reconstructed from `Controller.action` and the README's Undo.*

## D29 — Resolving conflicts automatically, and with AI, is experimental and off

*D7 of the extension until the two apps shared one repository.*

The rules for the conflicts that need no choice, and the language model, only **propose**; nothing is written until the
user accepts, in the review or in the Flow Merge, and Undo marks the conflicts again. Both are behind settings that are
off by default (`gitardo.conflicts.autoResolve`, `gitardo.conflicts.ai`) and marked experimental in the Settings
editor: a wrong resolution can be committed without being noticed. *Reconstructed from `11c06c4`.*

## D30 — Everything in English, and the former names nowhere

*D8 of the extension until the two apps shared one repository.*

Code, comments, UI text, the README, the CHANGELOG, these documents and commit messages are in English. The extension
had other names before 0.2.0; they are written nowhere but the 0.2.0 entry of the CHANGELOG, which explains the change.
The identifier changed with the name (`gitardo.*`), knowing that it made a new listing on the Marketplace.
*Reconstructed from `eda8186` and the maintainer's instructions.*

## D31 — Settings are `gitardo.*`, and VS Code's Git settings are read when Gitardo's are not set

*D9 of the extension until the two apps shared one repository.*

Every setting is a VS Code setting named `gitardo.<area>.<name>`. Where VS Code's Git extension has a setting for the
same thing, Gitardo reads it while its own is not set (`git.branchSortOrder`, `git.worktreeSymlinkFolders`,
`git.worktreeIncludeFiles`), so that a user of both configures it once. *Reconstructed from the settings in
`package.json`.*

## D32 — The README is for users; `docs/` is for whoever changes the code

*D10 of the extension until the two apps shared one repository.*

The README is the extension's page on the Marketplace and its **Details** tab in VS Code, so it says only what a user
needs. What a developer needs (the scripts, the tests, the layout of the source, the architecture, the rules) is in
`docs/`, and `AGENTS.md` is the way in. The CHANGELOG and the walkthrough stay as they are: they are part of the
product. Before this, the README had a **Development** section and `AGENTS.md` held the architecture and the rules;
both moved into `docs/` when it was written, so that nothing is said twice.

## D33 — Cards first for the areas where a mistake costs

*D11 of the extension until the two apps shared one repository.*

The catalog has cards for the areas whose operations can lose work, rewrite history or leave the repository in a state
that is hard to read: changes and commits, branches and sync, merging and rewriting, stashes, conflicts, worktrees,
submodules, and Undo with the preview and the log. The other areas (the graph, search, the tab of a commit,
comparisons, history and blame, patches, GitHub, the Flow Diff and the Flow Merge, repositories) are described for
users in the README and get their cards the first time one of their features is changed, in that commit.

Why: the README already describes every feature at the level of a card, so cards add most where they add the function,
the tests, the danger and the undo of an operation; writing all of them at once would cost much and age before it was
read. What it costs: a change to a feature of an area without cards first writes the cards of that area, or at least of
the features it touches.

To change this choice, replace this decision: to write the whole catalog at once, list the areas in
[04-feature-contract.md](extension/04-feature-contract.md#the-areas) as *Written* as their files come, and run
`npm run check:docs`; to write fewer, mark areas *Later* and delete their files.

## D34 — No linter, no formatter

*D12 of the extension until the two apps shared one repository.*

The project has `tsc --noEmit` in strict mode and no ESLint or Prettier: the code is laid out as Prettier would lay it
out with a width of 160, by hand, matching the file. A linter would enforce rules that review catches today (R5, R6)
but adds configuration and dependencies to keep. *Reconstructed from AGENTS.md; the reason for leaving Prettier out is
Q377.*

## D35 — Tests are named by what the user sees

*D13 of the extension until the two apps shared one repository.*

Tests are named with a sentence of what the user sees (`it('discards a file taken out of the index and left on disk back
to HEAD, rather than deleting it')`), not with the identifier of a card. The card's **Tested by** line names the test by
its file and title, so that the link goes from the documents to the tests. The cost: a test renamed or removed leaves a
**Tested by** line that no tool finds (see [RS6](extension/13-risks.md)). The alternative, starting each test's name with its
card's identifier, would rename hundreds of tests for a link the card already gives.

## D36 — The maintainer publishes by hand

*D14 of the extension until the two apps shared one repository. Replaced by
[D52](#d52--a-tag-publishes-the-release-once-the-maintainer-approves), which keeps the maintainer's hand on every
release and lets the pipeline do the upload.*

No agent pushes, tags or publishes. A release is a commit with the version and the CHANGELOG, a tag, and a package made
with `npm run package` that the maintainer uploads to the Marketplace. *Reconstructed from AGENTS.md.*

## The decisions of the one repository and the one engine, from D37

*The maintainer's decisions, 2026-11-14, taken when the two apps came into one repository to share one engine. The
documents of the transition are in [transition/](transition/README.md). D49 is proposed, not taken.*

## D37 — One engine, the Rust one, for both apps

Gitardo Desktop and the extension run the same features on one engine: the Rust crates of `rust/` without a window.
The extension becomes an interface of VS Code over it: it shows, asks and opens editors, and hands every read and every
operation of git to the engine ([transition/01-engine.md](transition/01-engine.md)). The TypeScript engine
(`extension/src/git`) is emptied area by area and removed ([transition/06-roadmap.md](transition/06-roadmap.md)). Two
engines doing the same features already drift apart ([transition/04-differences.md](transition/04-differences.md)
counts 54 differences), and the Rust one is the one written from cards with a test per acceptance line. Rejected:
keeping two engines and a shared catalog (the drift stays); moving the desktop onto the TypeScript engine (a runtime in
the desktop, and the features rewritten as pure functions anyway). Once an area has moved, [D26](#d26--an-operation-is-a-gitop-built-before-it-runs)
and [D28](#d28--undo-reads-the-reflog-and-remembers-only-what-it-cannot-tell) no longer hold for it: an operation is a
feature of the engine, and Undo is the engine's journal.

## D38 — One repository: `rust/`, `extension/`, and the documents at the root

The branch `main-merge`, from `main`, holds both apps: the Rust workspace in `rust/`, the extension in `extension/`,
and at the root only what both share or what must be there: `AGENTS.md` and `CLAUDE.md`, `README.md`, `docs/` with
one catalog, `SECURITY.md`, `LICENSE`, `.gitignore`, `.gitattributes`, `.github/`, `.vscode/`. The history of
`main-desktop` came in whole through a branch that moved its files into `rust/` and a merge with
`--allow-unrelated-histories`, so `git log --follow` reaches the first commit of each file. Until stage 1 of the
roadmap, commits on `main-desktop` come in with a plain `git merge main-desktop`, which follows the moves by itself
(tried once: `-Xsubtree=rust` loses the move of the documents and must not be used); after it, the work was done only
here. Once the transition was done, `main-merge` came into `main` by a fast-forward and was deleted, with
`main-desktop` (2026-11-16): the work is done on `main`. Rejected: two repositories with the engine as a package (the desktop
first rule needs one commit for both); `engine/` and `vscode/` as names (the folder holds the whole desktop, not only
the engine).

## D39 — Desktop first, and a status for each app

A feature is built first in the engine and the window of Gitardo Desktop, with its card, its tests and
`rust/CHANGELOG.md`; then in the extension, with its interface, its tests and `extension/CHANGELOG.md`. A card has a
status for each app; it may be Built in the desktop and Planned in the extension, never Built in the extension while
not in the desktop, unless a decision says why for that card. A feature that only VS Code can host (the Agents window,
the Repositories view of Source Control) has an extension card marked Host only, and needs no desktop card. Rejected:
the extension first, since it has the users (the engine would then be written after the fact, as the TypeScript one
was); both at once in every commit (each change twice as large, and the window's tests and VS Code's run on different
machines).

## D40 — The clean room ends

*Replaces the rule of [desktop/00-clean-room.md](desktop/00-clean-room.md), which stays as the record of how the
desktop was written.*

The desktop was written from the documents, never from the extension's code. With one engine for both, the extension's
code is read to move its behavior, and its differences are found by reading both
([transition/04-differences.md](transition/04-differences.md)). What stays: no code of another project is copied, the
libraries are used through their interface and their documentation ([D22](#d22--libraries-with-judgment)), and a
behavior moves into the engine through its card and its tests, not by translating TypeScript line by line.

## D41 — JSON-RPC over the standard input and output, one process per window

The extension starts `gitardo-engine --stdio`, one process for its extension host (one per window of VS Code, and on
the remote machine with Remote SSH, WSL or a container), with one `Engine` per repository opened in it. The messages
are JSON-RPC 2.0, framed as the Language Server Protocol frames them; both sides send requests, since the engine asks
the questions of a feature ([transition/02-protocol.md](transition/02-protocol.md)). Rejected: a library loaded into
Node (N-API: a crash of the engine takes the extension host down, and one binary per Node ABI); WebAssembly (no
processes, so no `git`); a process per repository (twice the memory for a workspace of many repositories, and the
journal of a worktree apart from its repository's); a socket (a port to protect, and nothing gained over pipes).

## D42 — The messages' types in a crate `protocol`, with `serde`

The types of the messages are in `rust/crates/protocol`, with `serde` and `serde_json`, converted from and to those of
`model`, and versioned `major.minor`. `model` stays without `serde`: a change to the contract changes the protocol only
where `protocol` says so, and the window does not compile JSON code it does not use. Rejected: `serde` on the types of
`model` (every rename in `model` would change the protocol silently); a JSON written by hand with `crates/json` (every
type twice, by hand, for some 150 types).

## D43 — The extension sends the settings; the host answers what only it has

The extension sends the settings at `initialize` and again whenever one changes, resolved (the workspace's over the
user's, defaults, the `git.*` fallbacks of [D31](#d31--settings-are-gitardo-and-vs-codes-git-settings-are-read-when-gitardos-are-not-set)),
under the names of the desktop's `settings.json`, which are the extension's without `gitardo.`. The engine reads no
settings file while it runs under the extension, and a feature that writes a setting asks the extension to write it.
The engine asks the extension, as host questions, what only VS Code has: the clipboard, a GitHub token from VS Code's
sign-in, an answer of a language model, the dialogs of files, the secrets. Under the extension,
[D10](#d10--the-ai-provider-is-configured-not-discovered) and [D11](#d11--github-through-gits-credentials) give way to
VS Code's language models and sign-in. Rejected: the engine asking for each setting when it needs it (a round trip in
the middle of every feature, and a `Context` that changes while a feature runs); the engine reading VS Code's
`settings.json` (it cannot see the user's profile, the remote, or the defaults).

## D44 — One catalog, the desktop's, with a status for each app

The catalog is `docs/features/`, with a column for each app in its index. The extension's 184 cards stay in
`docs/features/extension/` as the source of each area until the stage of the roadmap that moves the area merges them
into the desktop's cards; their identifiers become aliases, listed at the end of the index. Rejected: the extension's
catalog as the base (181 cards, written after the code, against 415 written before it); merging every card now (the
merge is the work of each stage, with the code of the area in front of it).

## D45 — Where the two apps differ, the engine wins, but for what is decided otherwise

Each difference of [transition/04-differences.md](transition/04-differences.md) is a bug, a choice, or a line of the
CHANGELOG. A bug is fixed on whichever side it is, in the engine when both have it. A choice is decided case by case,
with an option of the engine where the host must differ. Otherwise the engine's behavior is the one both apps get, and
each difference the extension's users will see is a line of its CHANGELOG in the release that moves the area.

## D46 — `cargo xtask check` checks the catalog of both apps

The checks of the catalog are xtask's: it reads `docs/` at the root, the cards of both apps and their statuses, and
fails when an extension status is ahead of the desktop's ([D39](#d39--desktop-first-and-a-status-for-each-app)).
`npm run check:docs` calls it. `docs/catalog.py` checks the extension's cards until the parts of it that xtask lacks
(the lines a card's kind needs, the words of the glossary) are ported, then it is removed. Rejected: two checkers for
one catalog.

## D47 — A README and a CHANGELOG for each app, and a short one at the root

`extension/README.md` is the page of the Marketplace and stays as it is, links and images included, with `vsce
package --baseContentUrl` and `--baseImagesUrl` pointing into `extension/`; `extension/CHANGELOG.md` is the
extension's, `rust/CHANGELOG.md` the desktop's. The root `README.md` is short: the two apps and where each lives.
`LICENSE` stays at the root and `npm run package` copies it into `extension/` for `vsce`, which takes it only from
there.

## D48 — macOS on GitHub Actions

The engine and the desktop are built and checked on macOS (`macos-14`, both targets) by GitHub Actions, which closes M11
of the desktop's roadmap, needing no Mac at hand. Until stage 10 the extension on a platform with no binary used its
TypeScript code for everything; since then it says that the engine is not there
([D49](#d49--when-the-engines-binary-is-missing-proposed)).

## D49 — When the engine's binary is missing (proposed)

*Proposed by the agent that wrote the transition's documents; the maintainer had no preference.*

While `extension/src/git` is there, every operation runs in TypeScript when the binary is missing or does not start,
those already moved included: their `GitOp` is kept as the fallback until `src/git` is removed. The output channel
says once **Gitardo's engine is not available on this system, so Gitardo uses its older code.** That is what keeps
macOS working until [D48](#d48--macos-on-github-actions) gives it a binary. `src/git` is removed only once every target
has its binary (stage 10 of the roadmap, after the pipeline of stage 9); from then on, every view says **Gitardo's
engine is not available on this system.** with **Show the log**, and nothing else. The extension never downloads a
binary. Rejected: an operation already moved refusing at once when the binary is missing (it would take features away
from macOS for the whole transition).

Since stage 10 `extension/src/git` is gone, and the fallback with it: when the binary is missing or does not start,
every view says **Gitardo's engine is not available on this system.** with a **Show the log** button, and every
command that needs the engine shows the same sentence with **Show the log**; the extension reads and runs nothing.
There is no universal vsix any more: one vsix per target, each with its engine, and a release waits for all of them.

## D50 — Repository tabs, and what each repository keeps

*Asked by the maintainer, who works on eight repositories of one workspace at once; the details proposed by the agent
and approved.*

A window of Gitardo Desktop keeps several repositories open, each in a tab of an island of its own above the header,
and shows one at a time ([the cards of the tabs](features/01-repositories.md#repository-tabs)). A tab is opened for
each repository the user opens: a workspace with several asks which of them to open, all checked, so that the eight
can be opened at once or only some. A worktree and a submodule are in the tab of their repository, chosen with the
**▾** of the tab, not in tabs of their own. Everything below the island is the tab's and is kept while another tab is
shown, behind the setting `repositories.keepOpen`, on by default; with it off, the tabs stay and a repository left is
forgotten, as choosing a repository did before. The repository menu of the header is gone. The tabs not shown stay
watched, and are read again once they are shown; a window still runs one operation at a time, and tabs can be switched
while it runs. The island fits a narrow window by narrowing its tabs, then listing those that do not fit in **… N**,
then becoming one button. A `.code-workspace` file of VS Code can be opened, for its folders.

The extension keeps its list of repositories and gets no tabs: it gets the same keeping, behind
`gitardo.repositories.keepOpen`, off by default there until
[D92](#d92--a-repository-chosen-is-shown-at-once-and-read-behind-what-it-shows-proposed) turned it on, and its list
groups the worktrees and the submodules under their repository. Desktop first ([D39](#d39--desktop-first-and-a-status-for-each-app)), in milestone M12 of
[the roadmap](desktop/07-roadmap.md#m12--repository-tabs-done).

Rejected: an island for each repository (it does not fit a narrow window); a tab for each repository found, submodules
included (too many, and not the ones the user chose); tabs for worktrees and submodules (they are the same project,
and would crowd the island); tabs in the extension (VS Code has the list and the Repositories view for that); keeping
the repository menu of the header beside the tabs (two ways to do one thing); operations in several tabs at once (one
at a time keeps the log, the undo and the questions in one order; see Q409).

## D51 — The branch rail has a filter of its own

*Asked by the maintainer: a click on a branch of the rail hid every other branch of it; the details proposed by the
agent.*

The branch rail lists what its own filter says, never what the timeline is narrowed to. A click on a branch narrows
the timeline to its history and selects its tip, as before, and the rail keeps listing every branch it listed, the ones
the timeline leaves out dimmed, each with the eye that adds its history to the timeline. The rail's filter is a button
of its own at the top of the rail, with the picker of the timeline's branch filter (the presets, the branches ticked one
by one, the kinds of references) over the rail alone: the two filters never change each other, and each is remembered
per repository apart from the other. `branches.followGraphFilter`, and `gitardo.branches.followGraphFilter` in the
extension, are no longer read, and **Filter the list of branches too** leaves the timeline's branch filter. The line at
the top of the rail says what the rail's own filter lists. Desktop first, then the extension, in milestone M13 of
[the roadmap](desktop/07-roadmap.md#m13--the-branch-rails-own-filter-done).

Rejected: keeping `branches.followGraphFilter` with `false` as its default (two ways to do one thing, and a click still
hides branches for whoever had it on); one filter shared by the rail and the timeline (what the maintainer asked
against); a rail that follows the timeline until its own filter is used (the rail would still change under a click).

## D52 — A tag publishes the release, once the maintainer approves

*The maintainer's decision, 2026-11-16: publishing by hand meant seven vsix to upload one by one, and the tokens of
Azure DevOps that `vsce publish` used stop working on 2026-12-01. Replaces
[D36](#d36--the-maintainer-publishes-by-hand).*

No agent pushes, tags or publishes, as before. The two apps have one version, from 1.0.0, so that one tag releases
both: `extension/package.json` and the workspace's `rust/Cargo.toml` always name the same. A release is a commit on
`main` with that version in both and its section in both CHANGELOGs, and a tag `vX.Y.Z` of that version, which the
maintainer pushes. The tag runs `.github/workflows/release.yml`: it checks that the tag, the two versions and the two
CHANGELOGs agree and that the commit is on `main`, runs the whole of `check.yml` on it, and once that is green:

- the seven vsix wait for the maintainer's approval in the GitHub environment `marketplace`, then are published on the
  Marketplace by its trusted publishing (`vsce publish --oidc`), with no token stored anywhere: the Marketplace's
  policy names the repository, the workflow and the environment;
- a draft release on GitHub, on the tag, gets the seven vsix, the desktop of Windows x64, Linux x64 and macOS on Apple
  silicon in an archive each, not signed, and the section of the version of each CHANGELOG as notes; the maintainer
  reads it and publishes it.

The workflow can be run again from the Actions tab on the same tag: what is already on the Marketplace is skipped, and
the files of the draft are replaced. A push of a branch runs `check.yml` alone and publishes nothing, as before. A
version may hold changes of one app only; its section in the other CHANGELOG then says so.

Rejected: publishing on every push of `main` (a release is the maintainer's choice, not every commit's); a run started
by hand only (a tag is made for every release anyway, and the approval already asks); a token of Azure DevOps in a
secret (they stop working on 2026-12-01, and a stored token can leak); an application of Microsoft Entra ID with a
federated credential (it works, but needs Azure for what trusted publishing does alone); a release on GitHub published
at once (the desktop is not signed, and the maintainer reads the notes first); a version of its own for the desktop
(two numbers to keep apart for builds made from one commit, and tags that would have to say which app).

## D53 — Pages beside the inspector, a bottom panel, the icons of Lucide, islands in the extension

*Asked by the maintainer for milestone M14; the details proposed by the agent, the four choices below answered by the
maintainer.*

Five changes to how the window looks and keeps its parts, and one to the extension
([the roadmap](desktop/07-roadmap.md#m14--the-window-keeps-its-sides)):

- **The selected commit dims whole rows.** While a history is brought out, by a label under the pointer
  (`graph.hover-history`) or by the commit selected (`graph.trace-selected`), the rows it leaves out are dimmed whole,
  their message, labels, author, date and hash, and not only their lines and dots, as the extension does. The
  extension does it already; the window catches up.
- **A file opens beside the inspector.** A file of the commit or of the comparison in the inspector opens its Diff page
  in place of the timeline only: the inspector stays on the right, marks the file shown, and another of its files
  replaces the diff in the same page, so that every file of a commit can be read one after the other without the
  inspector closing (`diff.beside-inspector`). The same for the Files page: a file opens on the right of its tree, which
  stays (`file-view.beside-files`). The other ways to a Diff or File page still open it in place of the timeline and
  the inspector, as before.
- **A bottom panel.** An island under the timeline and the inspector, or the page shown, above the status bar, with the
  **Terminal** and the **Command log** in tabs (`panel.bottom`). The terminal is a real shell, in the folder of the
  repository shown, interactive, with the colors and the keys of a terminal, several at once (`terminal.view`). The
  Command log leaves the Activity drawer for the panel: whatever opened it there opens it here. The drawer keeps what is
  running and the Tasks. The terminal is built on a library of terminal emulation and pseudo-terminals, weighed as D22
  says; `alacritty_terminal` (Apache-2.0, ConPTY on Windows, a pty on Linux and macOS, its grid and scrollback) is the
  first candidate ([Q417](#of-milestone-m14-from-q417)).
- **The icons of Lucide.** Every icon of the window is one of [Lucide](https://lucide.dev)'s (ISC licence), drawn from
  its outlines, in place of the ones drawn here; each meaning has one icon and each icon one meaning, as the table of
  `graph.icons` says, so that the same action looks the same everywhere and as it does in other applications. The
  outlines are kept in the repository with the licence, and the icons are drawn as before, in the color and the size
  asked.
- **Islands in the extension.** The setting `gitardo.graph.islands`, off by default, draws the references, the commits
  and the details of the Graph view each as a rounded card on a ground one step darker, with the gap between them as
  the line that is dragged, as the window does since D21 (`graph.islands`). The other views keep their look.

The maintainer chose: in the panel the Command log only, beside the terminal (the drawer keeps the rest); a real shell
rather than a line that runs one command; Lucide among Lucide, the codicons of VS Code and Material Symbols; the islands
in the Graph view of the extension only.

Rejected: the whole Activity drawer in the panel (the maintainer's choice); a line that runs one command and shows its
output (no program that asks, no colors, no prompt of its own); the codicons (the CC-BY licence asks for attribution in
the application, and the window would look like VS Code again, which D16 left); a new Diff page for each file clicked
in the inspector (they would pile up in `Ctrl+Tab`); islands in every webview of the extension (the side bar views are
too narrow for the gaps).

## D54 — The timeline is read by one git log, as it prints

*Asked by the maintainer for milestone M15, after the reads of the graph were timed; the details proposed by the agent.*

Every page of the timeline was a `git log` of its own, from the newest commit, with `--skip` for the commits loaded:
git walks the history from the top for each page, so loading all of it costs one walk per page. Timed on 2026-11-17
on a clone of GIMP (73,581 commits, 468 references, Windows, git alone, no engine): its 74 pages took 61.1 s, 37.7 s
with a commit-graph file; one `git log` of the whole history took 1.4 s, with or without one, and its first 1,000
commits came in 0.97 s, 0.45 s with one, as soon as the first page does today. The layout of the timeline is made
again over every row at each page, which grows the same way.

So the history shown is read by one `git log -z --date-order`, without `--max-count` or `--skip`, read as git prints
it (`graph.read-commits`):

- **The rows come in pages as they are printed.** The first `graph.pageSize` commits go to the timeline as soon as
  they are read, as the first page does today; the next ones follow, a page at a time, while git goes on, without
  waiting for the list to be scrolled. The setting keeps its name and meaning: how many commits the timeline gets at a
  time.
- **The read goes to the end of the history, up to 100,000 commits** ([Q435](#of-milestone-m15-from-q435)). There it
  stops, and its git with it; the next commits are read as they are today, by a read from the last commit loaded with
  `--skip`, once the last row drawn is 500 rows from the end (`graph.load-more`), and that read goes on the same way.
  A history of less than 100,000 commits is walked once.
- **The layout goes on from the last row** (`graph.lanes`): the lanes as they stand under the last row laid out are
  kept, and the rows of a new page are laid out from them, which gives the cells a layout of every row gives.
- **Another history starts again.** Another filter, branches, search or narrowing, a reference moved by a fetch, a
  commit or any operation: the read running is cancelled, its git killed, and a new one starts. The rows listed stay,
  dimmed, until the first page of the new read, as they do today; a read that finds the same commits as those listed
  changes none of the rows.
- **The extension gets the pages as they are read**, in version 1.8 of [the protocol](transition/02-protocol.md):
  `read/graph.read-commits` sends each page as a notification while it reads and answers when its read ends
  ([Q436](#of-milestone-m15-from-q435)); the webview gets only the new rows, as it does since `ac28e4c`, and lays them
  out from its last row (`src/shared/graph.ts`).

This answers [Q56](#open-questions): the pages after the first no longer need `--skip` below 100,000 commits. Desktop
first, then the extension, in milestone M15 of [the roadmap](desktop/07-roadmap.md#m15--the-whole-history-in-one-read).

Rejected: reading the whole history before showing any of it (the first rows would wait for the last, and on a
history of a million commits for tens of seconds and hundreds of megabytes); keeping one `git log` open and stopped by
the pipe while the list is not scrolled (a process held open for each tab, while a read past 100,000 commits that
starts again with `--skip` costs one walk more, and is rare); writing a commit-graph file without asking (it is the
user's repository; it may be proposed apart); a cache of the rows on disk (another stored file, for a read that now
takes a second or two).

## D55 — The settings page in sections, in the middle of the window

*Asked by the maintainer for milestone M16: the settings page is one long list against the left edge, and should be in
sections, in the middle, with the sections beside it as buttons; the details proposed by the agent and accepted by the
maintainer as proposed.*

The settings page of Gitardo Desktop (`settings.edit`) changes in five ways
([the roadmap](desktop/07-roadmap.md#m16--the-settings-in-sections-and-a-side-column)):

- **In the middle, in sections.** The page is centered in the place of the timeline and the inspector, at most 960
  logical pixels wide. On its left a column of buttons, one for each section, with its icon and its name; on its right
  the settings of every section, one after the other under the name of each, in one list that scrolls. A click on a
  section scrolls the list to it; the button of the section at the top of the list is marked as the list scrolls. The
  sections are **General**, **Appearance**, **Timeline**, **Branches**, **Pull and commits**, **Worktrees**, **Files and
  blame**, **AI and conflicts** and **Terminal and tools**, which hold the settings as the table of
  [18-settings.md](features/18-settings.md#the-list) says (`settings.sections`). Under them, apart, **Changed** lists
  only the settings a file sets, and **Experimental** only the experimental ones. Beside each section, how many of its
  settings a file sets, and a mark when one of them has a value that was not taken. Narrower than 640 logical pixels,
  the column becomes a menu at the top of the page that names the section shown.
- **A title for each setting.** Each setting has a title in sentence case, the first line of its row (**Commits read at
  a time**), with its description under it, as long as it needs to be, and its key in small under that, with the file
  that sets it. A setting a file sets has a bar on its left and a button that takes it back to its default
  (`settings.reset`).
- **Every value can be changed on the page.** A number in a field that refuses a value out of its range; a string in a
  field that says the `${…}` it can hold; a list as rows to add, change and take out, with `identities` as a table of
  name, email and signing key; a color as a swatch and its hexadecimal value; a font from the fonts that come with the
  program and those of the system. A field is written to the file when it loses the focus or `Enter` is pressed,
  never at each key.
- **User and Repository as two tabs.** The choice of the file written moves from the row of radio buttons to two tabs at
  the top of the page, **User** and **Repository**. **Repository** lists only the settings marked **Repository**, and is
  not there while no repository is shown. In **User**, a setting the repository's file also sets says so, `Set by the
  repository: 500`, since that value is the one in force.
- **A search, and a way in from Quick search.** A field at the top of the page, with the focus when the page opens,
  finds settings by title, key, description and value, and the sections with nothing found are dimmed
  (`settings.search`). **Open Settings: <section>** and **Open Settings: <title of a setting>** in Quick search open the
  page scrolled to that section or that setting (`settings.reveal`).

In the extension the settings are VS Code's, in its Settings editor: `contributes.configuration` becomes a list of
categories, the same sections with the same names and order, which the Settings editor shows in the column on its left.
Nothing else changes there.

Rejected: one section shown at a time, the others hidden (a search would have to say in which section each result is,
and settings near each other could not be read one after the other); a dialog or a window of its own for the settings
(the pages are where the window shows a whole thing, and `Ctrl+Tab` reaches them); the key as the title of a row, as
before (it reads as code, and the title says what the setting does); writing a field at each key (a file read again at
each key, and the window drawn again with half a value); a separate section for the experimental settings (each stays
with the feature it changes; **Experimental** lists them all).

## D56 — A side column of repositories and branches, what was said in the status bar, diffs beside what opened them

*Asked by the maintainer for milestone M16, with the settings page of D55; the details proposed by the agent, the
choices the maintainer left to it said below.*

Seven changes to the window of Gitardo Desktop
([the roadmap](desktop/07-roadmap.md#m16--the-settings-in-sections-and-a-side-column)):

- **All commits on one line.** A switch of the **…** menu, **Show all commits on one line** (`graph.oneLane`, off by
  default), draws every dot of the timeline on one line, in the order listed, with the line straight from one to the
  next: no lanes, no lines between lanes, one color. A merge is a ring rather than a dot, so that it is still told
  apart. The labels, the folds of the rows and the selection are as before; **Fold all merges** is not offered while it
  is on (`graph.one-lane`).
- **A side column, the whole height under the header.** The island of tabs above the header goes. On the left of the
  window, from under the header to the status bar, one island holds two sections, one above the other: **Repositories**
  and **Branches**, which is the branch rail as it was. Each section folds and unfolds by its heading, and the line
  between them is dragged to share the height; both are remembered for the workspace (`repo.side-column`).
  **Repositories** has a row for each repository open, in place of its tab: its name, and under it, small, the branch
  checked out in what it shows, how many files are changed there and how many commits are to pull and to push; its **▾**
  lists its worktrees, each with the same three, and its submodules, and shows the one chosen (`repo.tabs`,
  `repo.group-tabs`, `repo.worktree-summary`). The side column stays beside the timeline and beside every page, since
  the repositories must be reachable from all of them, as the tabs were; the Diff pages of a commit and of a comparison
  put it away, below. The button that puts it away and brings it back is the first of the top row of the timeline,
  beside the branch filter; in the narrow layout it is put away, and that button opens it over the timeline.
- **The header, a bar across the top of the window.** The header is no longer an island: it is a bar on the ground
  of the window, across its whole width on the right of the bar of views, above the side column, the timeline and the
  pages, always shown whatever is under it, so that one always sees where one is. It says, from its left, the
  repository shown, the worktree or the submodule shown when it is not the repository's own folder, and the branch
  checked out, as `gitardo › login › feature/login-page`; the repository opens the list of the repositories open, and
  the worktree the **▾** of its row. Then **Search**, **Sync** and **…**. The branch is named without how far it is from
  its upstream: **Sync** says it, `↓3 ↑2`, and only **Sync** (`graph.toolbar`). The button that put the branch rail
  away leaves it for the top row of the timeline (`graph.toggle-references`).
- **What was said, in the status bar.** What an operation said when it ended, with **Undo** and what it offers next,
  and the notices, leave their bars under the header for the status bar, which keeps its height: after what is
  running, the icon of its tone, its words cut with `…` when they are long and whole in its tooltip, its actions as
  links in the text of the status bar, and **×**. What succeeded leaves after ten seconds unless the pointer is on it;
  a warning or an error stays until **×** or the next operation (`activity.said`).
- **A diff beside its commit.** A file of the inspector opens its Diff page as M14 made it, beside the inspector, and
  now the side column is put away while it is shown, and the inspector becomes the column of the commit's files: the
  commit in one line at its top, and its files as the tree of the Files page has them, the file shown marked, its
  folders kept open or closed (`diff.beside-inspector`). The timeline brings everything back as it was.
- **A comparison beside its diffs.** A file of the comparison page opens its diff on the left, and the comparison stays
  on the right as a column: its two sides with the arrows that swap them, how far apart they are in one line, its
  commits folded, and its files as a tree, the file shown marked (`compare.beside-diff`). On the right, where the
  inspector is, so that the files of a commit and of a comparison are always in the same place.
- **The comparison chooser.** The two questions one after the other of `compare.choose` become one dialog: **From**
  and **To** side by side with the arrows that swap them, the list of what the side being chosen can be, in groups,
  with a bar to scroll it, filtered by what is typed, a revision typed taken as it is when git knows it, the comparisons
  opened before at its foot, what `compare.summary` says once both are chosen, and **Compare** (`compare.chooser`).
- **Menus and pickers longer than the window.** A menu under a button opens below it and never moves above it; when it
  is taller than the room under it, it ends at the foot of the window and scrolls, with the wheel, a bar, and the arrows
  keeping the item lit in view (`ui.menu-scroll`). The pickers get the same bar and keep the row lit in view
  (`ui.picker-scroll`).

The maintainer left two choices to the agent: a long menu scrolls rather than splitting in two columns, and the
comparison stays on the right of its diffs. The chooser is the agent's proposal, asked for since the picker of the
sides did not scroll as one expects.

In the extension, the Graph view gets the switch of one line (`gitardo.graph.oneLane`); the rest is VS Code's there
(its Source Control repositories, its notifications, its diff editor and Quick Pick), and nothing changes.

Rejected: a menu in two columns when it is too long (the arrows would have to cross from one column to the other, a
submenu would open over the second column, and a menu twice as wide covers the timeline); the comparison on the left of
its diffs (the files of a commit and those of a comparison would be on opposite sides); keeping the island of tabs above
the side column (two lists of the repositories); how far the branch is from its upstream both beside its name and on
**Sync** (the maintainer's choice: once, on **Sync**); a status bar taller when something was said (the maintainer's
choice); what was said as a card over the timeline (it covers the rows being read, and is one more thing to put away);
the header as an island over the timeline and the inspector only (the maintainer's choice: a bar over everything,
always shown, so that the repository, the worktree and the branch are always seen); the two questions of
`compare.choose` kept with a better picker (the first side is not seen while the second is chosen,
and changing one side asks both again).

## D57 — Worktrees in the side column, pages that keep what opened them, the way back in the title

*Asked by the maintainer for milestone M16 after trying the window its first twelve phases built; the details
proposed by the agent, as the maintainer left them to it.*

Five changes to the window of Gitardo Desktop
([the roadmap](desktop/07-roadmap.md#m16--the-settings-in-sections-and-a-side-column)):

- **Worktrees in the side column, not in a menu.** The worktrees and the submodules of a repository are rows under its
  row in **Repositories**, folded out by a chevron at its left and indented, each with its branch, its files changed and
  `↓ ↑`; the one shown is marked, and a click shows it. The **▾** menu of D56 goes, since one had to open it to see
  what each worktree is on (`repo.group-tabs`, `repo.worktree-summary`).
- **A side column that takes less room.** Its rows on one line where they fit, smaller gaps, the heading of
  **Branches** and its buttons on one line, so that more repositories and branches are seen at once
  (`repo.side-column`).
- **The side column put away from every page.** The button that puts it away is in the title row of every page, at the
  same place as in the top row of the timeline, since the pages need the room as much as the timeline
  (`repo.side-column`).
- **The Changes page beside what it opens.** A file of the Changes page opens its diff or the file on the right of the
  list of changes, which stays as a column, as the Files page keeps its tree since M14, so that a review goes from file
  to file without coming back to the list (`changes.beside-file`).
- **The way back, in the title of a page.** The title row of a page names the pages it was reached through, each a way
  back to that page as it was left, rather than always `Timeline › <page>`. Its limits: the way is the chain of pages
  each opened from the one before; a page opened from the bar of views, Quick search, the side column or a key starts
  the way again from the timeline; going back to a name drops what came after it; a page already on the way is gone
  back to rather than added again, so the way has no loops; at most four names are shown, those in between folded into
  **…**; `Alt+Left` goes back one (`ui.page-trail`).

In the extension nothing changes: VS Code has its own Source Control repositories, its editors beside the Changes view
and its own way back.

## D58 — The window draws its own title bar, with the logo and the name of Gitardo

*Asked by the maintainer for the milestone after M16; the details proposed by the agent.*

The title bar of the system takes a row of the height of the window for a title that the header bar under it says
better, and the window has no mark of the program it is. So, for milestone M17
([the roadmap](desktop/07-roadmap.md#m17--the-window-draws-its-own-title-bar)):

- **The logo and the name.** The logo of Gitardo, the one the extension has (`extension/media/gitardo.svg`), at the top
  left of the window above the bar of views, and the name **Gitardo** at the start of the header bar, before the
  repository, the worktree and the branch (`window.brand`).
- **The header bar is the title bar.** The window has no title bar of the system. The parts of the header bar that are
  not a button or a field are its caption, which moves the window, maximizes and restores it with a double click, and
  opens the system's menu of the window with a right click or `Alt+Space`; **Minimize**, **Maximize** or **Restore**
  and **Close** are at its right end on Windows and Linux; the edges and corners of the window resize it
  (`window.title-bar`, `window.caption-buttons`).
- **What the system does for its windows is kept.** On Windows that is the shadow, the rounded corners, Snap Layouts
  on the maximize button, Aero Snap, the keys of the window and the dimmed bar of a window without the focus. A window
  opened without decorations loses most of it, so on Windows the window keeps its frame for the system and draws over
  its title bar: `platform` answers what Windows asks of the frame and of where the pointer is (`WM_NCCALCSIZE`,
  `WM_NCHITTEST`), which is `unsafe` and stays in `platform` (rule R5.1). Where the header bar is caption, button or
  edge is one pure function the tests reach. On macOS the system's title bar becomes transparent and keeps its three
  buttons; on Linux the compositor is asked to move, resize and show the menu.

Rejected: a thin title bar of the system kept above the header bar (the row the maintainer wants back); a window with
no decorations at all on Windows (no Snap Layouts, no shadow, no rounded corners); the buttons of the window drawn on
the left on Windows (not where Windows puts them).

In the extension nothing changes: VS Code draws its own title bar, and the extension already has its logo.

## D59 — Markdown files shown as they read

*Asked by the maintainer for milestone M17; the details proposed by the agent.*

A Markdown file is mostly read, not edited, in Gitardo: a README, a CHANGELOG, the documents of a repository. So the
File page can show it as a preview, laid out as it reads, with **Preview** and **Source** in its title row to switch,
and the setting **Open Markdown as a preview** (`markdown.openAsPreview`, off by default) opens every Markdown file in
its preview (`file-view.markdown-preview`). It is CommonMark with the tables, the task lists and the strikethrough of
GitHub, parsed by a library chosen as D22 says, laid out with the text and the colors of the code of the window; a link
to a web page opens in the browser, a link to a file of the repository opens that file, an image of the repository is
drawn, an image from the web is not fetched and shows its text. Nothing in the preview runs: no HTML is rendered, it is
shown as text.

The Diff page of a Markdown file stays a diff of its text, since what changed is what a review reads; whether it gets a
switch to the two sides as previews, side by side, is left to the maintainer.

In the extension, `gitardo.markdown.openAsPreview` opens the Markdown files Gitardo opens in VS Code's own preview.

## D60 — Mermaid diagrams drawn in the preview of Markdown

*Asked by the maintainer for milestone M17; the details proposed by the agent.*

The documents of a repository often explain with a diagram written in Mermaid: a block of code fenced as
```` ```mermaid ````, which GitHub draws as its diagram. Read as code it says little, so the preview of D59 draws it
as its diagram, where the block was (`file-view.mermaid`): in the colors of the window, following its theme, with its
labels in Inter, as wide as it is or as the page when it is wider. **Source** still shows its text.

Mermaid is laid out by a library chosen as D22 says, `merman`, which reads Mermaid as Mermaid 12 does and writes an
SVG with no browser and no JavaScript; the SVG is drawn into pixels by `resvg`, which draws with `tiny-skia` as the
window does and is given the fonts the program comes with. The SVG is written by `text`, pure, which the engine of the
extension uses too, and drawn by `render`; both run on a worker, as the images of the preview are read, and a diagram
drawn is kept for its text and its theme. `merman` brings `serde_json` with it, used inside the library: no type of it
reaches the code of Gitardo, which keeps rule R1.7.

Nothing in a diagram runs or is fetched: a link or a `click` of it is not followed, a label written in HTML is drawn as
its text, an image it names is not read. A diagram with an error, or of a kind the library does not draw, shows its
code with one line under it saying why, so that what is written is never lost.

In the extension, VS Code's preview of Markdown does not draw Mermaid. The engine draws it there too (D37): Gitardo adds
a plugin to the Markdown of VS Code (`markdown.markdownItPlugins`) that puts the SVG the engine wrote for the kind of
VS Code's theme in place of the block, shown as an image, so that nothing in it runs there either.

Rejected: mermaid.js in the extension (a second way to draw the same diagram, and JavaScript run in the preview); a
Mermaid layout written for Gitardo (years of work a library has done); a diagram drawn by a web view in the desktop
(WebKitGTK on Linux, [D16](#d16--libraries-for-the-window-the-text-and-the-pixels)).

## D61 — The tree of the Files page shows what differs from the last commit

*Asked by the maintainer for milestone M17; the details proposed by the agent.*

The Files page lists the files of the working tree shown, but said nothing of which ones were changed: to see it, one
went to the Changes page. Now the tree marks them as the Changes page does, with the same letters, colors and words:
each file that differs from `HEAD` has its name in the color of its state and its letter at the right end of its row,
staged and unstaged changes taken together, a conflict over everything; the screen reader hears the state after the
name, `app.rs, modified` (`file-view.files-changes`). A renamed file is at its new path, its tooltip naming the old one.
A deleted file is listed at its place even when its deletion is staged, dimmed and struck through, and a click opens
its Diff page, there being no file on disk to open. A folder holding a changed file, at any depth, has a dot in the
color of the most important state under it, a conflict over a deletion over a modification over a new file, so that a
folded folder still tells. The marks come from the read of the repository the Changes page lists from, with no other
git command, and follow every read without folding or unfolding anything. Ignored files stay unlisted.

The extension has no Files view, and VS Code's Explorer marks the changes of git itself: the card is Host only there.

## D62 — The icons of files and folders are those of Symbols, in the colors of the theme

*Asked by the maintainer for milestone M17, who chose the set and its colors; the details proposed by the agent.*

The window drew one icon for every file and none for folders, where VS Code shows the icon of each kind of file from
its file icon theme. Now each file and folder of the repository has the icon of its kind (`file-view.file-icons`), from
[Symbols](https://github.com/miguelsolorio/vscode-symbols), by Miguel Solorio, under the MIT licence: chosen among the
sets of file icons for its plain drawings, which sit well beside the icons of Lucide, and because it draws folders too,
by their names. Its SVG files and what its theme maps to them are kept in `rust/crates/render/icons/symbols/`, with the
licence and the commit they were copied from; no code of it is copied. A file is named as the theme names it in
VS Code: by its name, then its extensions from the longest, then its language, which Gitardo knows from a table of its
own of the languages of VS Code by extension and name.

The SVG files are drawn into pixels by `resvg`, already used for the diagrams of Mermaid (D60), once for each size,
scale of the screen and colors, and kept. Their colors are not drawn as written: Symbols draws with about twenty colors
of Tailwind, which read well on a dark ground and less on others; each color is taken to a family of hues, and the
family to a color of the theme, chosen to read on its ground, the strong colors in the high contrast themes, the gray of
the folders to the muted text. A shade lighter or darker than the family's own stays as much lighter or darker, so that
an icon keeps its parts.

The setting `fileIcons` (in **Appearance**, `symbols` by default) draws them in the colors of the theme, in the color of
the text (`monochrome`), or as the plain file and folder of Lucide they replace (`simple`). Its name is one word, as
`theme` and `commandPreview` are, since it is about every list of files of the window and not one area of it.

In the extension the views already show the file icon theme of VS Code, which the user can set to Symbols there.

Rejected: icons drawn for Gitardo (a set of hundreds is years of work); the colors of the set as written (they do not
read on the light and high contrast grounds); a set with icons of files only (folders would stay plain).

## D63 — The icon of each action in the menus

*Asked by the maintainer for milestone M17; the details proposed by the agent.*

The menus of the window said their actions in words alone, while the same actions on the buttons of the header, the
side column and the title rows of the pages had an icon: the eye had to read every line of a long menu to find
**Delete** or **Copy hash**. Now every item of every context menu and of every menu under a button that does something
has the icon of its action at the left of its words, the icon a button of the same action draws, so that one meaning
is one icon across the window, as D53 asked of the buttons (`ui.menu-icons`):

- **The same icon wherever the action is.** Every **Copy …** item draws the copy icon, every **Delete …**, **Remove …**,
  **Drop** and **Prune** the bin, **Show in the timeline** the Timeline's `git-graph`, **Compare with…** the icon of
  Compare, **Merge**, **Cherry-pick**, **Fetch**, **Pull** and **Push** the icons the table of `graph.icons` already had
  for them. An item that runs an operation of the catalog gets its icon from one table, by the identifier of the
  operation, so that the menu of a branch, the menu of its label in the timeline and the menu of a drop say it alike.
- **Eight icons more, all Lucide's.** Copy (`copy`), cut (`scissors`), paste (`clipboard-paste`), rename and edit a
  message (`pen-line`), check out (`log-in`), open in a new window (`app-window`), reveal in the file manager
  (`folder-open`) and unfold the commits of a merge (`unfold-vertical`); folding them takes the `fold-vertical` of the
  lines that did not change, the same act. Each is a line of the table of `graph.icons`.
- **What has no icon.** An item that no icon says clearly has none, and its words still start where those of the other
  items do, the toolkit keeping the column of the icons in every menu: the operations that rewrite the history
  (rebase, reset, squash, split, fixup, the interactive rebase page), **Apply patch…**, **Switch identity…**,
  **Synchronize URLs from .gitmodules**, **Go to line**, and the menus that list values rather than actions (the
  action of a step of a rebase, the value of a setting, a font, a page of the way back). A test goes through every menu
  the views make and fails on an item without an icon that is not on this list.
- **The check stays where it is.** An item that switches something on and off, or chooses one of a list (the switches
  of the **…** menu, the kinds of references shown, the order of a list, the mode of the search box, the repository and
  the worktree of the header), keeps its check in the column of the icons while it is on, and has no icon of its own.
- **The color of the words.** The icon is drawn in the color of the words of its item: lit with them under the pointer,
  dimmed with them when the item cannot be chosen. No item is red, and no icon is.

Rejected: an icon on every item, the switches and the values included (a check and an icon in one column cannot be
told apart, and two columns make every menu wider for a few items); icons in color (the menu would draw the eye to
**Delete** rather than to what is read); one icon for each kind of thing rather than for each action (the icon of a
branch on **Check out**, **Rename** and **Delete** of a branch says nothing of what each does).

In the extension the menus of the webviews are drawn by the extension itself (`ContextMenu.tsx`), and could take the
same icons from the codicons it has; they are left as they are for now, desktop first ([Q619](#of-the-icons-of-the-menus-from-q610)).
VS Code's own menus show no icons.

## D64 — Activity, a tab of the bottom panel, whose list holds still

*Asked by the maintainer for milestone M18, who found the drawer in the way and its list unsteady; the details
proposed by the agent.*

The Activity drawer (`activity.what-is-running`) is a card drawn over the bottom of the timeline and the inspector, above
the bottom panel: it hides what it opens over, and since M14 the bottom panel is where the window keeps what it shows
under its work, the terminals and the Command log, which the drawer already sends to. Now **Activity** is a tab of the
bottom panel, after **Terminal** and before **Command log**, with the panel's height, its gap and its **Hide the
panel**; nothing of the window is drawn over another to say what runs. The indicator of the status bar, **Activity** in
the bar of views and **Show What Is Running** show the panel at that tab, or hide the panel when it is shown with the
focus, as `` Ctrl+` `` does for **Terminal**. The commands of new worktrees keep their column at the right of the tab
until M19 runs them as tasks ([D65](#d65--tasks-a-tab-of-the-bottom-panel-with-the-tasks-of-the-repository-and-their-groups)).

The list jumps. Reading the code of `app/src/desktop/running.rs` and of the drawer points at five causes, which the test
of phase 1 is to confirm or set aside before anything is changed:

- **What runs a moment is listed.** The indicator leaves out what has run less than half a second, the drawer does not:
  each of the reads that a burst of changes asks for comes and goes as a row.
- **What ran goes too soon.** The drawer keeps the last five things that ran, for thirty seconds: while reads come one
  after the other, a row read a moment ago is pushed out by the next.
- **Times counted from when the window saw it.** An activity is timed from the frame that first drew it, not from when
  the engine started it, so an activity seen late starts at nought and its time does not match the log.
- **The same read many times.** Each read of the same repository is a row of its own, all named `Reading <name>`, so
  that the rows move down at each one though nothing new is said; the engine counts them (`in_a_row`), the list does
  not.
- **More rows than room.** The rows are not in a list that scrolls: with more than fit, the last are cut under the
  button, and come back as others end.

What the test of phase 1 found. The test (`activity_replay` among the tests of the places of `app`) gives the clock of
the window what the engine says at each frame of a burst: a fetch of twelve seconds, first drawn 0.85 s after it
started; forty reads of one repository in ten seconds, each over in a fifth of a second; and a read of each of two
other repositories, which end within the same frame. It draws the window, 1000 by 640 pixels, at each of the 160 frames,
ten a second while the burst lasts and one a second after it, until fifty seconds, and writes the list of every frame
in `target/tmp/activity-replay.txt`. Against the drawer as it was, it confirms the five, sees the fourth otherwise than
the code let think, and finds a sixth:

- **What runs a moment is listed: confirmed.** Each of the forty reads, over in 200 ms, is a row of what runs for the
  two frames that see it.
- **What ran goes too soon: confirmed.** All 43 rows of what ran go while the test looks: a read is pushed out by the
  five after it within a second and a half, the reads of the two other repositories in less, and the fetch thirty
  seconds after it ended.
- **Times counted from when the window saw it: confirmed.** The fetch says `0 s` when it has run 1.05 s, and is a second
  behind in 88 of its frames, until it ends.
- **The same read many times: confirmed, and it is not seen as rows that move.** Up to six rows are titled
  `Reading app` at once. They would move down at each read, but all of them except the first are out of sight (the
  cause below): what is seen is the second row of the drawer changing four times a second between the read that runs,
  with its spinner, and the read that just ran, with its check, each with another file after **Because**, and the row
  that ran pushed out of sight at each read.
- **More rows than room: confirmed, and sooner than thought.** In a window 640 pixels high the drawer has room for two
  rows under its title: from the third on, the rows are drawn with no height at the foot of the list, one over the
  other, and the wheel does not reach them. The fetch that ended is so the only row of what ran that is ever read.
- **Found beside the five: what ends within the same frame is listed in an order that changes.** The activities that
  ended are taken from a hash map, so the two reads that end within the same frame are listed one way or the other: of
  16 replays of the same burst, 12 to 14 list what ran in another order than the first.

So in phase 3 the list is laid out from these rules: an activity is listed once it has run half a second, as the
indicator shows it, and timed from its start; a row stays where it is while it runs; once it ended it goes under
**Ran**, with the time it ended and how long it took, the latest first, the last 50 of the session kept; reads of the
same repository one after the other are one row that counts them (`Reading app ×4`); the list scrolls.

What phase 3 settled, building them. The engine says of each activity the moment it started and whether it is a read,
and gives once, with what runs, what ended since it was last asked, each with the moment it ended
(`Activities::report`): the list is kept from what happened and not from what each frame saw, so a read over between
two frames is counted, and what ended within the same frame is listed by when it ended (the sixth cause). A read joins
the row of the reads of the same words while that row runs, or within half a second of its last read, as long as
something runs before it is listed; meanwhile the row is among what runs, its time stopped at the end of its last
read. The cost is that a read alone is shown half a second longer than it ran (Q682): the other ways, a row that
leaves and comes back at each read, or one taken back from **Ran**, are the jumps this decision is about. Under
**Ran**, reads of the same words that end one after the other, with nothing else ending between them, are one row too,
so that reads a second apart do not fill the last 50. A row is two lines high whether it has a detail or not, and
**Nothing is running now** is as high as a row, so that the first thing listed takes its place. Against the tab so
laid out, the replay of phase 1 finds no fault in its 160 frames: the fetch says `0 s` in its first frame and counts
from its start, the forty reads are the one row `Reading app ×40`, second from 1.5 s until it goes under **Ran**
half a second after its last read, and nothing listed goes in the fifty seconds.

Rejected: keeping the drawer and making it a card that pushes the timeline up (two places for the same height, and the
panel already has one); a window of its own for Activity (it is looked at for a moment, beside what it is about);
dropping **Ran** (what failed a moment ago is what is looked for).

## D65 — Tasks, a tab of the bottom panel with the tasks of the repository and their groups

*Asked by the maintainer for milestone M19, who wants the extension Run My Tasks, of their own, inside Gitardo
Desktop, its groups kept in the git folder, and nothing changed in VS Code; the details proposed by the agent.*

Run My Tasks lists in VS Code the tasks of a workspace and the configurations of `launch.json`, in a view of its own,
with groups that run several at once, a picker on `Ctrl+Shift+T` and terminals in the panel or the editor. Gitardo
Desktop has a terminal since M14 but nothing that runs what a repository says it runs: `npm run build`, a server, the
watcher of the tests. Now the bottom panel has a tab **Tasks** after **Terminal**, with the tasks on the left and, on
the right, the terminal of the task selected, as the two sides of one place (`tasks.view`):

- **What a task is.** The tasks of `.vscode/tasks.json` of the worktree shown, of `type` `shell` and `process`, and the
  scripts of each `package.json`, as VS Code finds them without an extension (`tasks.read`): what most repositories
  already have, read where they are, so that nothing is written twice. Tasks of the other types are those of VS Code's
  extensions, which Gitardo cannot run; they are listed dimmed so that a group that names one is understood. The
  launch configurations are left out: Gitardo has no debugger.
- **How it runs.** Each task in a pseudo-terminal of its own, as those of `terminal.view`, so that its colors, its
  questions and `Ctrl+C` work, kept with what it printed once it ended, until it runs again (`tasks.run`). `dependsOn`
  and the background tasks are read as VS Code reads them, enough for a task that waits for a server to be ready
  (its `endsPattern`); the problem matchers are not, since Gitardo has no list of problems to fill. **Stop** ends the
  task and what it started, the job object on Windows and the process group elsewhere, which an interrupt alone does
  not (`tasks.stop`).
- **Groups in the git folder.** Run My Tasks keeps its groups in VS Code's global state, by the git folder of the
  repository; Gitardo cannot read it. The groups are kept in `gitardo/task-groups.json` in the common git folder, which
  every worktree shares and no commit takes (`tasks.edit-groups`). **Import groups…** reads the file **Export
  Groups...** of Run My Tasks saves, and **Export groups…** writes one it reads, so that a user moves their groups by
  hand once (`tasks.import-groups`, `tasks.export-groups`).
- **The picker and its key.** **Run Task…** in Quick search and on `Ctrl+Shift+T`, the key of Run My Tasks, free in the
  window (`tasks.quick-run`).
- **Trust.** A task runs what the repository says, so nothing runs in a folder not trusted (`trust.is-trusted`); the
  tab says so with **Trust this folder**, as the commands of new worktrees do.
- **The commands of new worktrees.** They are tasks already, run one after the other in a column of the drawer called
  **Tasks**. In phase 7 they run in the Tasks tab, as tasks of a source of their own, **New worktrees**, each with its
  terminal, rather than in a column of Activity: one place for what runs in a terminal, the same word for the same
  thing.

In the extension nothing changes: VS Code runs its own tasks and Run My Tasks stays an extension of its own. Every card
of the area is *Host only* there.

Rejected: a file of tasks of Gitardo's own (repositories already have `tasks.json` and `package.json`); the groups in
`.gitardo/settings.json` of the repository (it can be committed, and groups are one person's way of working); the
groups in Gitardo's `state.json` (each worktree and each machine would have its own); a terminal under the list rather
than beside it (the panel is wide and low); the terminals of tasks in the tab **Terminal** (the shells typed in and the
tasks run would be one list).

## D66 — The labels of a commit first on its row, the rest under the pointer

*Asked by the maintainer for milestone M20; the details proposed by the agent.*

The labels of a commit followed its message, so that the eye found the branches at a different place on each row, and
a commit with many labels lost them past the edge or in a count whose names were only in a tooltip. Now the labels
come first on the row, right after the cell of the graph, where they line up from row to row, and the message after
them. They take at most a part of the row, so that the message is always seen; those that do not fit are one label
`+N`. The pointer resting on `+N`, or on a label of the row, opens the list of all the labels of the commit under it,
and each label of the list does what it does on the row: a click, a double click, its menu, its history brought out.

## D67 — Compact rows: each commit on one line

*Asked by the maintainer for milestone M20; the details proposed by the agent.*

A row of the timeline has two lines, the labels and the message, then the author and the date. To see more commits at
once the timeline can show each on one line, as a table: the labels, the message, then the author, the date and the
hash at the right end, in columns that line up. It is a setting, `graph.compactRows`, off by default, switched from the
menu of the view (D68). The graph follows the lower rows; nothing else of the timeline changes.

## D68 — Two menus in the header: the view of the timeline, and its actions

*Asked by the maintainer for milestone M20; the details proposed by the agent.*

The **…** menu of the header held seven groups: the actions of the repository and the switches of what the timeline
shows, so that a switch was looked for among actions and the other way around. Now they are two menus side by side at
the end of the header: the menu of the view, with every switch of the timeline (what it shows, how it draws it, its
columns, **Compact rows**), each checked while it is on; and **…**, with the actions alone. Each switch still writes its
setting in the user's settings file.

## D69 — What is selected is tinted with the accent of the theme

*Asked by the maintainer for milestone M21; the details proposed by the agent.*

The look of the window is one accent on a calm ground (D17), amber in the dark and in the light theme. The selected
rows of a list and selected text were tinted teal there, the color of information, which nothing else of the window
wears: a selected commit looked as if it belonged to another program. Now what is selected is tinted with the accent:
the ground of the selected rows of a list that has the focus is the accent mixed into the ground of the page, enough
to be told from the row under the pointer and from the selection of a list without the focus, both of which stay
neutral, and little enough for the text on it to be read as before. Teal stays where it means something: information,
the incoming side of a merge, the labels of a stash. The high contrast themes keep their blue selection, since blue is
their accent. The extension is not touched: its selection is that of VS Code's theme.

## D70 — The extension has a Repositories view of its own

*Asked by the maintainer for milestone M22; the details proposed by the agent.*

When the side column was planned (D56), the list of repositories was left to VS Code in the extension: its Source
Control side bar has a Repositories view, and `repo.tabs`, `repo.side-column` and `repo.worktree-summary` were *Host
only*. But that view lists what VS Code's Git extension opened, not what Gitardo found: it leaves out the worktrees
VS Code keeps to itself, shows a worktree apart from its repository, says neither the files changed nor the commits to
pull and to push of the ones not shown, and Gitardo can select in it only while it lists one repository at a time
(`repo.follow-source-control`). So the extension gets the list the desktop has: **Repositories**, a view of Gitardo in
the Source Control side bar, with the same rows, read by the same engine (`repo.worktree-summary`), drawn by the
webview. `repo.tabs` and `repo.worktree-summary` become *Planned* in the extension, then *Built*; `repo.side-column`
stays *Host only*, since VS Code's side bar is the column and Gitardo's views are its sections.

What VS Code decides stays VS Code's: which folders are in the workspace, so the view has neither **+** nor **×**
(Q721), and no tabs to keep. Its own Repositories view is left where it is, and the two follow each other.

Rejected: filling VS Code's Repositories view (an extension cannot add rows or text to it); a tree view of VS Code
rather than a webview (a row could not put the counts at its right in their colors, nor fold as the desktop's does);
putting the list inside the Branches view (two lists with two scrolls in one view, which VS Code already splits
better).

## D71 — Changes, a section of the side column, whose files open their diffs

*Asked by the maintainer for milestone M24; the details proposed by the agent.*

The changes were a page: to see what was not committed one left the timeline, and the list of the files came back
only as a column of that page while one of them was open. The side column already holds what one keeps an eye on, the
repositories and the branches, so the changes go there too, and a file opens where the timeline is.

- **Changes, the section in the middle.** The side column has three sections: **Repositories**, **Changes** and
  **Branches**, in that order (`changes.section`, `repo.side-column`). The heading of **Changes** says how many files
  are changed, `CHANGES 3`, and folds the section as the other two fold. The section shows what the Changes page
  showed as a column beside a file: the banners of an operation that stopped, the commit box with its message,
  **Commit** or **Amend**, the sparkle and the identity (Q761), **Conflicts**, and the list of the changed files with
  their boxes. With no repository shown it is its heading alone over an empty room. In the narrow layout it is in the
  side column opened over the timeline, as the other sections are.
- **The three share the height.** A folded section is its heading; the open ones share what is left: each but the
  last open one has the height it was dragged to, or the one it starts at (**Repositories** 160 logical pixels,
  **Changes** 280, each as tall as what it shows when that is less), and the last open one takes the rest. The line
  under an open section that has another open section under it is dragged, and moves with the arrows (Q767). What is
  folded and the two heights are remembered for the workspace, under keys added to those the side column has:
  `changesFolded`, and `changesSection` among the sizes; no key changes its name or its meaning.
- **Every heading but the first is under a line, always.** The line between two sections was drawn only while both
  were open, so that two folded sections, or a folded one under an open one, ran into each other. Now the line above
  the heading of **Changes** and the one above the heading of **Branches** are drawn whatever is folded; only the
  lines that can be dragged take the pointer.
- **A row has no buttons, and its actions are in its menu.** A row of a changed file was a name squeezed between a
  box and up to five buttons, which a narrow column cannot hold. The row keeps its box, which is the state of the
  file, and loses its buttons; what they did is in the context menu of the row (`changes.row-menu`), by the right
  button and by the menu key on a row that has the keyboard, each item with the icon its button drew (D63): **Open
  changes**, **Open file**, **Stage** or **Unstage**, **Discard changes**, **Stash this file…**, **Save** on a file
  not saved, **Compare with the saved file**; for a file in conflict, the two ways of resolving it after looking at
  what is proposed, **Mark as resolved** and the two sides. The same rows are in the section and in the Changes page.
  The buttons of the heading of the list act on every file and stay where the width holds them; those it does not
  hold go into a **…** menu at the right of the heading (Q762).
- **A click on a file shows its diff.** `changes.openOnClick` is `diff` by default in Gitardo Desktop: the question a
  changed file answers is what changed. The key and its two values mean what they meant, and **Open file** is in the
  menu of the row. The extension keeps `gitardo.changes.openOnClick` at `file` until the maintainer says (Q763).
- **A file opens in the middle of the window.** A file of the section opens where the timeline or the page is, the
  side column staying where it is, with the row of the file marked in the section; `Alt+Down` and `Alt+Up` show the
  next and the previous file. It is what the Changes page beside a file was (`changes.beside-file`), with the section
  as its list: while the side column shows **Changes** open, the page draws the file alone; with the side column put
  away, or the section folded, it draws its own column of the list as before.
- **The Changes page stays**, for now: the Changes view of the bar of views, **Review** in the draft of the timeline
  and **Show changes** in Quick search still open it whole (Q760).

In the extension VS Code's Source Control side bar is the column, and **Gitardo Changes** a view of it: the section
is *Host only* there. The rows of that view keep their buttons and a click still opens the file; whether they follow
the desktop is asked (Q763, Q764), and nothing of the extension is built in this milestone.

Rejected: a tab of the bottom panel for the changes (a list of files wants height, and the panel is wide and low);
the section under **Branches** (the changes are looked at more often than the branches, and would be the first
thing a long list of branches pushes out of sight); buttons that show only on the row under the pointer (they still
cover the end of the name when it matters, and the keyboard never reaches them); taking the Changes page
away in the same milestone (three ways lead to it, and the commit box is wider there: asked first, Q760); opening the
file in place of the side column (the list would go the moment one looks at a file).

## D72 — The list of commits keeps its length while its commits are read again (proposed)

*Proposed by the agent for milestone M25, after the maintainer reported that the graph of the extension loads badly, or
in blocks; the maintainer has not answered it yet.*

Since [D54](#d54--the-timeline-is-read-by-one-git-log-as-it-prints) a read of another history starts again from its
first page, and the pages after it follow as git prints them. When the history is the one listed with something moved
in it (a commit made, a fetch, **Refresh** in the extension), the list is cut to that first page for the second or two
the others take: a list scrolled to row 28,000 of 56,000 is left at row 992, the end of the first page, and stays
there once every commit is back (measured in the extension on 2026-11-18, read in the code of the desktop,
[Q780](#of-how-the-graph-of-the-extension-loads-from-q780)).

So, while the commits of the same history are read again (the same repository, branches shown, filter, search and
parents followed), the list keeps the length it had until the read reaches it or ends: where it is scrolled to does not
move, and under the last commit read the rows the list had before stay where they were, dimmed, without their labels
and taking no click, until the read reaches them; where the list had no row, the row that says **Loading more
commits…** is drawn where the list is scrolled to. The graph keeps the width it had, rather than getting narrower with
the first page and wider again. A read that ends with fewer commits leaves the list as long as they are; another
history (another filter, other branches, another repository) starts from its top as before.

**In the extension first**, against [D39](#d39--desktop-first-and-a-status-for-each-app): until version 1.8 of the
protocol the extension read again as many commits as it listed, at once, so that its list kept its length; it lost
that with the pages of D54, and it is in the extension that it was reported. The desktop got it right after, in phase
7 of [milestone M25](desktop/07-roadmap.md#m25--the-graph-of-the-extension-loads-without-stopping): its timeline keeps
the rows listed before aside, with their layout, and draws them under the rows read until the read reaches them.

Rejected: reading again as many commits as are listed before showing any (the first page would wait for the last, which
D54 undid); leaving the rows not read yet empty (a list scrolled far down would show nothing but the row that says
more are loading for the second or two the read takes, and its commits again after: one more thing that moves; asked
in Q782); keeping the commit at the top of what is in sight rather than the row (the list would move by itself while
it is being scrolled; asked in Q783).

## D73 — Search, a page that finds files, folders and text in the worktree shown

*Asked by the maintainer for milestone M26, who wants the extension Search Here, of their own, inside Gitardo Desktop,
so that the window has a search across the files of a repository; the details proposed by the agent.*

Search Here finds in VS Code the text, the files, the folders and the symbols of a workspace in one view, with a
preview of the code beside the results, filters, scopes and saved scopes. Gitardo Desktop has Quick search, which
finds commands, commits and branches; the search of commits; **Find**, inside one file (`file-view.find`); and the
tree of the Files page. It had nothing that finds a text across the files of a repository. Now it has a page for it,
**Search** (`file-search.page`):

- **A page of its own**, reached from **Search in files** in the bar of views, from `Ctrl+Shift+F`, from **Search in
  files…** of Quick search, and from **Search here** in the context menu of a file or a folder of the Files page,
  which narrows the search to it (`file-search.open`). Text selected in the File page or the Diff page in front
  becomes what is looked for. A page, as the other places that show files are: it has the width for results and a
  preview side by side, and the way back to it in the title row of the File page it opens. The page is named
  **Search**; its button of the bar is named **Search in files**, since the header has a button **Search** already,
  that of Quick search.
- **What it finds.** The modes of Search Here but symbols: **All**, with the folders, the files and the lines of text
  in sections, **Text**, **Files** and **Folders**, on `Alt+1` to `Alt+4`; the switches **Match case**, **Whole word**
  and **Regular expression** for the text, on `Alt+C`, `Alt+W` and `Alt+R`. For those keys to reach the page while
  its box has the keyboard, `Alt` with a key types nothing on Windows and Linux, in any box or editor: both systems
  gave its letter as text, so that `Alt+B` of the blame typed a `b` too. With `Ctrl` too a key types, as `AltGr` does.
  On macOS, where `Option` with a key types a character, the keys of the page are with `Ctrl` too, as those of the
  blame are (Q819). Names are matched as Search Here matches them: every term separated by a
  space must match, its letters together or in order with others between, so that `usock` finds `useSocket.ts`
  (`file-search.rank-names`).
- **Where.** The scopes are tabs: **Repository**, the worktree shown; **Changes**, the files that differ from the last
  commit; and the folder or the file **Search here** named. **Include** and **Exclude** take the patterns of Search
  Here (`src`, `./src`, `dist/`, globs), and the switches **.gitignore** and **Hidden** say whether what git ignores
  and the names that start with a dot are searched (`file-search.pathspecs`).
- **Results and preview.** The results on the left, the lines of text under their files with their numbers and the
  matches marked (`file-search.list-results`); on the right the file of the result under the keyboard, drawn as the
  File page draws it, the line of the result lit and every match marked (`file-search.preview`). `↑` and `↓` move
  through the results, `Enter` opens the File page at the line, a double click on a line of the preview too.
- **Git lists the files and searches them.** The names come from one `git ls-files` of the worktree, tracked and
  untracked, the ignored ones left out unless **.gitignore** is off (`file-search.read-names`), and are matched in
  memory at each key. The text is searched by `git grep`, read as it prints, stopped and started again when what is
  looked for changes, and stopped at 5,000 lines with the count said (`file-search.read-text`). **Include**,
  **Exclude** and **Hidden** are pathspecs given to both, so that one program, git, says which files are searched. Git
  marks every match of a line itself when it is asked for its colors with the color of a match set to one of
  Gitardo's own, the only form in which it says more than the first.
- **Remembered.** What is typed, the mode, the scope, the filters and the switches are kept for each repository of the
  workspace under a new key of `state.json`, `fileSearches` (`file-search.remember`); no key there is renamed or
  changed.

**`git grep`, not the libraries of ripgrep.** Weighed as [D22](#d22--libraries-with-judgment) says. The libraries
(`grep`, `ignore`, and what they bring: `globset`, `walkdir`, `crossbeam`, `bstr`, some twenty packages) would search
in the process and give the bytes of every match; they would also decide by themselves what is ignored, a second
reading of `.gitignore`, of `.git/info/exclude` and of the user's excludes beside git's own, which the Files page and
the Changes page already follow. Git is there already, searches with as many threads as the machine has, knows what is
tracked, untracked and ignored, and takes the pathspecs Gitardo gives it everywhere else. Measured on the working tree
of GIMP (5,282 tracked files, 112 MB of text) on Windows 11 with 24 threads, git 2.53 against ripgrep 15.0, the
program built from those libraries, the best of five runs each: a name on 81 lines, 173 ms with `git grep` and 194 ms
with ripgrep; `static void`, on 16,796 lines, 210 ms and 213 ms; `the`, on 246,790 lines, 233 ms and 327 ms; a regular
expression on 2,009 lines, 262 ms and 253 ms; the same name with the ignored files searched too, 240 ms and 217 ms; the
list of the files, 84 ms with `git ls-files` and 73 ms with ripgrep. Nothing to gain in time, so no library is added.
What `git grep` costs: a process for each search, started in some 20 ms; regular expressions in the form git has,
Perl's where git was built with PCRE, as Git for Windows is, and POSIX extended elsewhere (Q807), where Search Here has
those of ripgrep; no limit on the size of a file searched; and the files named one by one, for **Changes**, given on
the command line, in several runs when they are many.

**Built differently from Search Here, and why**: a pattern that is a path from the top (`./src`, `src/app`) is from
the top of what is searched, so from the folder **Search here** named and not from the top of the worktree, since git
is run in that folder (Q808); the search is remembered for each repository, not once for the workspace, since each
repository open has its own page and its own folders (Q817); a search starts at each key without waiting, the one
before stopped (Q818).

Desktop only. In VS Code, Search Here and VS Code's own search do it: every card of the area is *Host only* in the
extension, and nothing changes there. The two reads and the derivations are features of the engine's crates all the
same, so that the protocol can serve them later.

**Left out**, each with its question: symbols, since Gitardo runs no language server (Q800); saved scopes and scopes
shared in a file (Q801); the project selector, since the repositories and the worktrees are chosen in the side column,
and a search across every repository open with it (Q802); replacing what is found (Q803); the search as a tab of the
bottom panel or as a dialog (Q804); the scope of the open files (Q805); **Include in search**, **Exclude from search**
and the permanent exclusions of a setting (Q811, Q814).

Rejected: the libraries of ripgrep, for what is said above; a searcher written here over the `regex` library the
`text` crate already has, reading the files git lists on threads of its own (one syntax of regular expressions for the
whole window and the bytes of every match, but a walker, the detection of binary files and of encodings and a pool of
threads to write and to keep, where git has them); a search in the bottom panel (too low for a preview) or in the
side column (too narrow for lines of code); searching while typing in Quick search (its picker has no room for a
preview, and its entries are commands); matching the names in git with a pathspec at each key (a process for each
letter, and no ranking).

## D74 — Images are drawn where their files are shown

*Asked by the maintainer for milestone M27, who wants SVG files and images seen in both apps; the details proposed by
the agent.*

An image in a repository was a wall in Gitardo. The File page said *This file is not text.*; the Diff page refused it
with *This file looks binary.*; the page of a commit and a comparison said **Binary file.**; an SVG opened as its XML;
the preview of Markdown drew the PNG files of the repository alone (Q581). In the extension, VS Code shows an image of
the working tree itself, but a file at a revision or a side of a diff reaches it through a provider of text, so an
image opened from Gitardo shows its bytes as text. Now an image is drawn wherever its file is shown:

- **Which files.** A file is an image by its contents, for PNG, JPEG, GIF, WebP, BMP and ICO, which start with bytes
  of their own; and by its name for SVG, which is text: `.svg`. A file that says it is an image and cannot be read
  says why, in place of the picture. One function reads them all, `file-view.read-image`, on a worker, with the most
  pixels an image may have that the window has already (64 million).
- **The File page** draws an image in place of its text (`file-view.image`): as large as it is, smaller to fit the
  page, never larger until it is zoomed; on a ground of squares that shows what is transparent; with a line under it
  that says its size in pixels, its format and its weight. An SVG has **Preview** and **Source**, as a Markdown file
  has, and opens in **Preview**.
- **The Diff page** shows the two versions of an image side by side, each in its column, at one scale for both so that
  a change of size shows, **Empty** where a side has none, and what changed between them (`diff.image`). An SVG has
  **Image** and **Text**: its pictures, or the diff of its lines that it has now.
- **The page of a commit and a comparison** show the two versions in place of **Binary file.**, smaller, each read
  when its diff is shown (`commit-page.images`).
- **The preview of Markdown** draws every image `file-view.read-image` reads, not PNG alone; Q581 is answered.

**PNG and SVG first, with what the window has.** `tiny-skia` reads PNG and `resvg` draws SVG already, for the preview
of Markdown and for Mermaid (D60). SVG is drawn as D60 draws a diagram: with the fonts of the program, no font of the
system looked for, and nothing outside the file read, neither an image it names nor a stylesheet. JPEG, GIF, WebP,
BMP and ICO need a library; whoever builds the phase that reads them weighs it as
[D22](#d22--libraries-with-judgment) says, the `image` library with only these decoders being the first to weigh.
A GIF shows its first frame (Q841).

**The extension shows them through VS Code.** The File page and the Diff page are VS Code's editors there, and VS Code
has a preview of images that draws in its diff editor too. What it lacks is the bytes: the files of the scheme
`gitardo` are given as text by a `TextDocumentContentProvider`. They are given as bytes instead, by a
`FileSystemProvider` of the same scheme that can only be read, with the bytes the engine reads already
(`read/file-view.read-revision`, `read/diff.read-sides`); a text file opens as before, an image in VS Code's preview of
images. The URIs keep their form, so nothing that makes them changes. The page of a commit and the tab of a comparison
are Gitardo's webview: they draw the two versions as images of `data:` URIs, which the webview may then show; an SVG
there is an `<img>`, in which nothing runs and nothing is fetched. No message of the protocol is added.

What is left for later, each a question: playing an animated GIF (Q841); the ways to compare two images other than side
by side, as a slider over both or one drawn over the other (Q842); the color of the ground behind a transparent image
(Q843); editing an SVG beside its picture (Q844).

Rejected: drawing an image in the window by asking the system to decode it (a third way to read images, and one for
each system, where one library serves all three); drawing SVG with the fonts of the system (a file would look different
on each machine, and the fonts of the system would be read for it); showing an image of the extension's commit page through a
URI of the webview's resources (it serves files of the disk, and the versions of a commit are not on it); a custom
editor of Gitardo in VS Code for images (VS Code has one, which the user knows).

## D75 — Gitardo by its name, Wayland of its own, GitHub Copilot as a provider

*The maintainer's answers to Q1 to Q5, 2026-11-19; the details proposed by the agent. Built in milestones M28, M29 and
M30.*

- **The name (Q1).** The application is **Gitardo**, and its program is `gitardo`. *Gitardo Desktop* was a working name:
  the title of the window, the taskbar, the archives of a release and the notes of a release say **Gitardo** from
  milestone M28. The documents and the comments of the code still write *Gitardo Desktop* where they must tell the
  window from the extension (Q860). What Gitardo keeps on disk keeps its name: the folder of the settings and the names
  of the secrets in the credential store of each system (Q861).
- **Linux, X11 and Wayland (Q2).** Both, in the first Linux release. `winit` already opens the window on either, so
  what milestone M29 adds is what runs on Wayland through XWayland or not at all: the clipboard of Wayland itself, the
  menu of the window asked of the compositor (Q570), and a check of the window under a compositor of Wayland in the
  pipeline and by hand before a release. Where Wayland does not let a program do a thing, Gitardo does not try: the
  place of the window is not kept there (Q569).
- **The AI providers (Q3).** `anthropic`, `openai-compatible` and **GitHub Copilot**, the one the maintainer uses most.
  The extension has Copilot already, among the language models of VS Code. Gitardo Desktop asks it through the GitHub
  Copilot CLI, the program GitHub gives other applications to reach Copilot with: `ai.provider` set to `copilot` starts
  the `copilot` program in its server mode and speaks to it as the Copilot SDK does, with the user's own sign-in and
  subscription (`ai.copilot`). No tool is allowed to it: everything it asks to read or run is refused, so it answers
  with text alone, as the other providers do. The CLI is installed by the user, not by Gitardo (Q862).
- **The journal of Undo (Q4)** is kept in memory only, as in the extension. After a restart the repository may have
  changed outside Gitardo, and undoing an operation of before is then a guess; the reflog is there for what is older.
- **Screen readers (Q5)** are answered by [D16](#d16--libraries-for-the-window-the-text-and-the-pixels): `accesskit` tells the system what is on
  screen, on all three systems, and the views give it their tree already. Hearing it with a real screen reader is a
  question of its own (Q863).

Rejected: asking Copilot over the HTTP interface VS Code's Copilot uses, with a token taken from it (not offered to
other programs, and against the terms of Copilot); GitHub Models as the way to Copilot (another product, with its own
limits, which `openai-compatible` with a token reaches already); keeping the journal of Undo in `.git` (an undo that
outlives what it knew of the repository); renaming the folder of the settings with the name (every user's settings and
secrets left behind, or a move of them to write and test, for a name only Gitardo reads).

## D76 — Ask Gitardo: how to do something, answered from the catalog

*Asked by the maintainer for milestone M31, who wants a place where the user asks the AI how to do something with
Gitardo's interface; the details proposed by the agent, and the choices it recommended taken: a page in the window,
the Chat of VS Code in the extension, **Show me** in the milestone, nothing of the repository sent.*

Gitardo has more than four hundred features, and a user who knows what they want of git does not always know where
Gitardo keeps it: squashing is in the selection bar and the menu of a commit, a fast-forward of a branch checked out in
another worktree is in the menu of its label, a file's history is in the Files page. Quick search finds a command by
its name, not by what the user means. Now the user can ask, in their own words and in their own language, and the
answer says where to click, with the words on screen:

- **The Ask page.** In Gitardo Desktop, a page like the others (D53), titled **Ask Gitardo**: the questions and the
  answers of the conversation above, the box to type the next one at its foot, **Ask** and `Enter` to send, **Stop**
  while an answer comes, **New conversation** in its header (`help.page`). It is opened by **Ask Gitardo…** in Quick
  search and in the Help menu; and when what is typed in Quick search finds no command, the last entry of the picker is
  **Ask Gitardo: "\<what was typed\>"**, which opens the page with that question asked.
- **The answer** is short Markdown, drawn as the preview of Markdown draws it: the steps in order, each control named
  in bold with its words as they are on screen and the place it is in, with the names of the places of
  [the product](desktop/01-product.md#the-names-of-the-places). Each feature it names becomes a link with the title of
  its card; when nothing Gitardo has does what was asked, it says so, and may say how git does it (`help.read-answer`).
- **Show me.** Under an answer, a button for each feature it named that can be done from there (`help.show-me`): an
  operation Quick search runs is run as Quick search runs it, with its questions, its preview and its confirmation; a
  page is opened; a feature that needs something chosen first, as a branch or a commit, opens the place where it is
  (the timeline, the branch rail, the Files page) and says what to choose. The model itself runs nothing.

**The answer comes from the catalog, not from what the model knows.** A model knows git, not Gitardo: asked alone, it
would invent menus. The cards of [features/](features/README.md) say where each feature is, in the words on screen
(**Entry points**, **Offered when**, **Refuses**, and the **Extension** line for VS Code); they are the guide the model
is given (`help.guide`). Only the cards **Built** or **Seen** in the app that asks are in it: a card Specified is a
feature the user does not have yet. A card *Host only* in the extension is in the extension's guide by its title, as
something VS Code does.

The guide is made by `cargo xtask guide` from the catalog into `crates/model/src/help/guide.txt`, which the engine holds
with `include_str!`; `cargo xtask check` fails when the file differs from what the catalog makes now, as it fails when a
card has no function. Rule R1.2 allows no `build.rs`, and R1.1 nothing read from outside the workspace, so the file is
made and committed, not made at each build. A card that changes its entry points changes the guide in the same commit.

**Two requests, so that a question in any language finds its cards.** The guide is tens of thousands of words, too
much to send with each question; ranking the cards by the words of the question would find them only for a question in
English. So the first request sends the index of the guide, the identifier and the title of each card, one a line,
with the conversation so far and the question, and asks for the identifiers of at most 12 cards that answer it
(`help.choose-cards`). The second sends those cards whole, the names of the places of the app that asks, the
conversation and the question, and asks for the answer (`help.question`). The answer shows as it is written; the
first request's does not. Both are asked of the provider of `ai.provider`, GitHub Copilot among them once M30 is
built (D75), with the model and the effort of `ai.model` and `ai.effort` (D10).

**What is sent is the question, the conversation of the page and the guide: nothing of the repository.** No path, no
name of a branch, no message of a commit, no diff. Nothing is sent until the user asks. With no `ai.provider` set, the
page says *Set up an AI provider to ask how to do something.* with **Open the settings**, at `ai.provider`. Since an
answer changes nothing and runs nothing, Ask Gitardo is not behind a setting, as resolving conflicts with AI is (D29).
The conversation lives while the page is open, and is not written anywhere: closing the page, or **New conversation**,
forgets it. Only the last 6 questions and answers are sent again with a new question.

**The extension asks in the Chat of VS Code.** VS Code has a Chat view, with its models, its history and a box that
knows participants: the extension adds the participant `@gitardo`, described as *Ask how to do something with
Gitardo*, and the command **Gitardo: Ask How To…**, which opens the Chat with `@gitardo ` typed. The engine writes the
two requests and reads the answer with the guide of the extension (`read/help.ask`, version 1.11 of the protocol); it
asks them with `host/languageModel`, `purpose` `help`, of the model chosen in the Chat for that question, whose text
the extension writes in the Chat as it comes (`stream.markdown`), with a button for each feature named that has a
command of the extension (`stream.button`). The justification VS Code shows is *Gitardo sends your question and a guide
to its features to the model, nothing of your repository.* The conversation is the Chat's: its history is sent as the
earlier questions and answers.

What is left for later, each a question: a key that opens the page (Q866); a button in the header (Q867); sending what
the repository is in, on request, so that an answer can say "your rebase stopped at…" (Q868); keeping conversations
(Q869); a model of its own for these questions (Q870); lighting the control itself in the window (Q871).

Rejected: answering from what the model knows (it does not know Gitardo, and would invent where things are); sending
the whole catalog with each question (too long and too slow, and the acceptance lists and the functions are of no use
to a user); ranking the cards by the words of the question in the window (it finds them only for questions in
English); a model that runs features itself, through tools (an operation is asked for by the user, who sees its
questions and its preview); a small window over the timeline (what Gitardo shows is in pages, D53, and a window apart
is one more thing to lose behind the others); a webview of Gitardo's own for the conversation in the extension (VS
Code's Chat has the models, the history and the box, and users know it).

## D77 — Clone and create a repository, and the history of a shallow clone (proposed)

*Asked by the maintainer on 2026-11-19 for milestone M32; the details proposed while planning.*

Gitardo Desktop is a window of its own, and its Welcome page opens a folder or a recent workspace (`repo.open-folder`,
`repo.open-recent`): a repository that is not on disk yet has to be cloned or created in a terminal first. And a
shallow clone, which many continuous integrations and some guides make, lists its last commits as if the first of them
were the first commit of the project.

- **Clone** (`repo.clone`): the URL, or a path on disk; the folder that holds the clone, in the system's dialog,
  remembered as `cloneFolder`, a new key of `state.json`; the name of its folder, by default the name of the
  repository (`repo.folder-from-url`); then a pick of many for what is not every day: another branch than the
  remote's default, a shallow clone of some commits, and the submodules, which are ticked. One `git clone`, run in the
  folder that holds the clone, so that the command preview and the log say it whole.
- **Create** (`repo.init`): `git init` in a folder, with the first branch that `init.defaultBranch` names, and the one
  typed, `main` by default, when git's configuration names none. A folder that is a repository is refused; one inside a
  repository is asked about.
- **Opened after.** The clone or the new repository opens in a tab of its own and is shown, its folder added to the
  workspace; with no workspace open, it is the workspace.
- **Where.** The Welcome page, beside **Open folder…**; the menu of **+** in the heading of **Repositories**, which is
  where the window opens what it shows, since it has no menu bar and the title bar it draws has none
  ([D58](#d58--the-window-draws-its-own-title-bar-with-the-logo-and-the-name-of-gitardo)); Quick
  search; and the timeline of a workspace with no repository (`repo.no-repository`), with **Create a repository here**.
- **Progress, new to the engine.** A clone can take minutes, and a row that says only how long it has run tells nothing
  of how much is left. The engine reads what git prints on its standard error while a step runs, for the steps that
  ask git for its progress (`--progress`), and the last line of it is the detail of the row of the operation in the
  **Activity** tab and in the tooltip of the activity indicator (`activity.describe-task`).
- **Credentials are git's** ([D1](#d1--the-git-executable-not-a-library)): git runs with `GIT_TERMINAL_PROMPT=0`, as
  for every fetch, and a credential helper may open its own window. Gitardo never asks for a password.
- **A shallow clone says so.** `repo.read-shallow` reads, with the state, whether the repository is shallow and which
  commits have parents that were not fetched (the file `shallow` of the common git folder). In the timeline the line of
  such a commit goes on under its dot, dashed, where the line of a first commit ends; the last row says **The history
  ends here: this is a shallow clone.** (`graph.shallow-end`).
- **More history, or all of it.** **Load more history** asks how many commits further back, 100 by default, and runs
  `git fetch --deepen=<n>` (`sync.deepen`); **Load the whole history** runs `git fetch --unshallow`
  (`sync.unshallow`), each from the remote of the upstream, or the default remote.

The extension: cloning and creating a repository are VS Code's own, **Git: Clone** and **Git: Initialize Repository**,
so `repo.clone`, `repo.folder-from-url` and `repo.init` are *Host only* there. VS Code shows nothing of a shallow
clone, and the graph is Gitardo's: the four cards of the shallow history are *Planned* there, for a later milestone.

Rejected: a dialog of its own with every field of the clone at once (the questions of the contract are asked one after
another everywhere else, and the options that are not every day stay out of the way in one pick); the clone as a page,
as some clients have (one URL and a folder do not need one); a menu bar for **File** (the window draws its own title
bar without one, D58, and **+** opens what the window shows); asking for credentials in Gitardo (D1, and git's helpers
already do it); the shallow commits read from `%d` of `git log`, which decorates them `grafted` (every page of the
timeline would pay for a decoration that a handful of repositories need, where one file, read with the state, says
it); `--shallow-since` and `--shallow-exclude` (asked, Q1064).

## D78 — Stage, unstage and revert the lines selected in a diff (proposed)

*Asked by the maintainer on 2026-11-19 for milestone M33; the details proposed while planning.*

The Diff page stages, unstages and reverts one change at a time, from the buttons of its gutter (`diff.stage-change`,
`diff.unstage-change`, `diff.revert-change`): a change that mixes a fix and a debug line is staged whole, or not at
all, or by `git add -p` in a terminal.

- **A selection of rows.** Lines are selected on either side, by dragging over them or over their numbers, by `Shift`
  with a click or the arrows from the line chosen, and by text selected in the side that is edited
  (`diff.select-lines`). What is selected is the rows `diff.align` lays out, from the first to the last, filler rows
  included, so that a line changed into another, which faces it on its row, is taken whole from either side.
- **Stage lines**, **Unstage lines**, **Revert lines**, in the context menu of either side, and on `Alt+S`, `Alt+U`
  and `Alt+R` (`Ctrl+Option` with them on macOS, as the keys of the blame).
- **The patch of the lines** (`diff.lines-patch`) is built as the patch of a change is (`diff.change-patch`): the
  differences between the index and the other text, the lines whose rows are selected taken, an added line not
  selected left out, a removed line not selected left in place, no line of context, so that a line left splits a run
  into two hunks, and the header of each hunk counted from what it keeps; a line added after a last line with no line
  break takes the change of that line with it; added lines take the line endings of the index; an untracked file is
  created in the index with the lines taken alone.
- **Staged and unstaged by `git apply --cached --unidiff-zero`**, as a change is: to stage, the patch goes from the
  index towards the working tree; to unstage, from the index towards `HEAD`, forward from the index as it is, so that
  the line numbers are those of the index whatever else of the file is staged.
- **Reverted in the editor**, as a change is: the lines of the rows selected replaced in the side of the working tree
  by those the left side has, one edit that `Ctrl+Z` takes back, then saved. It works against `HEAD`, the index or a
  commit alike.
- **Where it is not offered**, as for a change: a renamed file (Q1073), a diff between two commits; a binary file is
  not shown by the Diff page.

The extension: diffs open in VS Code's diff editor, whose Git already has **Stage Selected Ranges**, **Unstage
Selected Ranges** and **Revert Selected Ranges**, and in the Flow Diff, which is Gitardo's own and stages a change
through the engine (`diff.stage-change`). The cards are *Planned* there for the Flow Diff, the patch made by the
engine as for a change, the revert by VS Code's document as
[A5](transition/04-differences.md#a5-revert-one-change-in-a-diff) says, in a later milestone.

Rejected: `git apply --cached --reverse` of a patch from `HEAD` to unstage, and `git apply --reverse` on the working
tree to revert, as first asked (the index may have more of the file staged than the lines selected, so a patch made
against another text than the one it applies to has line numbers that are not those of the file; going forward from
the index, as `diff.unstage-change` does, has none of that, and the revert of the editor keeps what is typed and not
saved, and its `Ctrl+Z`); lines of context in the patch (the patch of a change has none, and `--unidiff-zero` applies
both alike); a selection on one side alone, which takes the new line of a change without its old one (the index would
have both lines, which nobody wants from a line changed); staging the whole changes the selection touches, as a first
step (it is what the buttons do already); an interactive `git add -p` in a terminal of the bottom panel (it is there
already, and is not a selection).

## D79 — The signature of a commit shown, and the options of the commit box (proposed)

*Asked by the maintainer on 2026-11-19 for milestone M34; the details proposed while planning.*

Signing works through git's configuration alone (D1), and nothing in the window says whether a commit is signed, or
whether its signature holds. The `Co-authored-by` and `Signed-off-by` lines of a message are shown as written, but the
commit box never adds them, and its commits always run the hooks.

- **The signature, read where it is shown.** `git show --format=%G?…` checks the signature with gpg, gpgsm or
  ssh-keygen, which can take a tenth of a second or more for each commit: it is read for the commit selected alone,
  after its details are drawn (`details.read-signature`), and said by a line **Signature** in the inspector and in the
  tab of a commit (`details.signature`): good and by whom, good but doubted, bad, or not checked. A commit signed with
  SSH while `gpg.ssh.allowedSignersFile` is not set is one git says nothing of: its object is read for its signature
  header, and it is **Signed, not checked**. A commit not signed has no line.
- **Nothing in the timeline for now.** A mark on each signed commit would check the signature of every commit of a
  page; asked (Q1092).
- **The options of the commit box** (`commit.options`), in a menu beside **Commit** or **Amend**: **Sign this commit**,
  starting as git's configuration signs (`commit.gpgSign`, read by `commit.read-signing`), which adds `--gpg-sign` or
  `--no-gpg-sign` only when it differs; **Add Signed-off-by**, `--signoff`; **Co-authors…**, a `--trailer` of
  `Co-authored-by` for each person chosen among the authors of the history or typed (`commit.read-authors`,
  `commit.co-authors`); **Skip the hooks**, `--no-verify` (`commit.option-arguments`). They apply to `commit.create`
  and `commit.amend` alike.
- **Held for one commit.** A tick changed holds until the commit is made; then each box goes back to where it starts,
  and the co-authors are emptied. A hook skipped once and forgotten would be skipped on every commit after, and a
  co-author kept would be named on commits they had no part in.
- **One new setting, no key renamed.** `commit.signOff`, of the user and of the repository, `false` by default,
  starts **Add Signed-off-by** ticked, for the projects that ask for it on every commit (`gitardo.commit.signOff` in
  the extension). Signing every commit stays git's own `commit.gpgSign`, which Gitardo reads and does not write.
- **The key is the identity's.** When git signs with SSH or X.509 and no `user.signingKey` is set, **Sign this commit**
  cannot be ticked and says to set one with **Switch identity…**, whose profiles already carry a signing key.

The extension: the details of the graph and its tab of a commit are the engine's, and **Gitardo Changes** has its own
commit box, so every card is *Planned* there, for a later milestone; VS Code's **Commit (Signed Off)** and **Commit
(No Verify)** are of its own Source Control.

Rejected: reading `%G?` with the commits of the timeline (it checks every signature of every page); remembering the
options until unticked (above); a setting for signing (git has one, and two places that say whether commits are
signed would disagree); `Signed-off-by` written into the message box by Gitardo (`--signoff` adds it as git writes
it, once, at the end); trailers other than `Co-authored-by` (asked, Q1097); co-authors from GitHub's users (the
authors of the history know the emails that repository uses, and no request leaves the machine).

## D80 — Upstreams set and taken away, the tags of a remote checked, branches with no history (proposed)

*Asked by the maintainer on 2026-11-19 for milestone M35; the details proposed while planning.*

A branch gets an upstream only from its first push (`sync.push`, `git push --set-upstream`): one that should follow a
branch of another remote, or a remote branch renamed, cannot be pointed at it without a terminal, and one whose
upstream is gone keeps saying `gone`. A tag is deleted only here (`tag.delete`: "A remote that has it keeps it."),
pushed one at a time (`tag.push`), and nothing says which tags a remote lacks. And no branch can be started with no
history, as the branch of the pages of a site is. So:

- **The upstream set, changed and taken away.** **Set upstream…**, **Change upstream…** and **Stop tracking
  `<upstream>`** in the context menu of a local branch, in the branch rail and on its label, and in Quick search for
  the branch checked out. The upstream is picked among the remote branches as of the last fetch, those of the
  branch's name first, and set with `git branch --set-upstream-to=<remote branch> <branch>` (`branch.set-upstream`);
  `git branch --unset-upstream <branch>` takes it away (`branch.unset-upstream`). Neither is taken back by Undo: they
  change the configuration of the branch alone, as `branch.rename` does (Q1112).
- **What a remote has of the tags is asked of the remote.** `git ls-remote --tags --refs <remote>`
  (`tag.read-remote-tags`), compared object by object with the tags here (`tag.compare-remote`): a tag is pushed,
  different there, not pushed, or only on the remote. It reaches the network, so it runs only when asked: by **Check
  tags on `<remote>`** in the **…** of the **Tags** list, and by the operations that need it; never with the reads of
  the repository, nor after a fetch (Q1114).
- **A mark on the tags a remote lacks**, proposed, as the maintainer asked (`tag.remote-marks`): once a remote was
  checked, the Lucide icon `cloud-off` after the name of a tag it lacks, in the branch rail and on the label,
  `cloud-alert` on a tag it has under another object, and the count in the title of the list,
  `Tags 24 · 2 not on origin`. The marks are those of the last check, kept while the window is open, and Gitardo's own
  operations on tags update them without asking the remote again (Q1113).
- **The tags a remote lacks, pushed in one go** (`tag.push-all`): **Push tags…** lists them, ticked; every one is
  `git push <remote> --tags`, some are each named in full. `--tags` already sends only what the remote lacks, so "all
  the tags" and "those not on the remote" are one command: the pick is there for a tag made here that should stay
  here. A tag the remote has under another object is listed and cannot be ticked: nothing is forced (Q1116).
- **A tag deleted from a remote** (`tag.delete-remote`): **Delete from `<remote>`** and **Delete here and from
  `<remote>`** beside **Delete** in the menu of a tag, `git push <remote> --delete refs/tags/<name>`, then `git tag -d
  <name>` for the second, after the push so that a refused push leaves the tag here. Destructive, as
  `remote.delete-branch` is. `tag.delete` is unchanged (Q1117).
- **A branch with no history** (`branch.create-orphan`): the name, then what the working tree keeps: **Start with no
  files**, `git switch --orphan <name>`, which takes the tracked files out of the working tree and the index and
  leaves the untracked ones, refused before git runs while a tracked file has changes, as git would refuse it; or
  **Keep the files, staged**, `git checkout --orphan <name>`. Git writes no line in the reflog of `HEAD` for the move
  to a branch with no commit, so Undo takes it back from the journal. Until its first commit the timeline shows the
  other branches with nothing checked out, and the header names the branch with **No commits yet** (Q1126).

In the extension every card is the engine's: the extension adds the entries to its menus (`branchMenu`, `tagMenu` in
`src/webview/menus.ts`), to the Command Palette and to the **…** of the Tags list of the references, and draws the
marks in `RefsTree`. The cards are *Planned* there, and brought in the last phase of M35.

Rejected: an upstream typed as text (git tracks only a remote branch that a fetch made, and one not pushed yet gets
its upstream from its first push, `sync.push`; Q1110); local branches among the upstreams to pick (git takes them, with
`.` as the remote, but a **Pull** and a **Push** that stay in the repository surprise more than they help; Q1111);
asking a remote for its tags at each fetch or each read (one more connection to each remote, and credentials asked
again where the fetch asked them already; Q1114); `git fetch --prune-tags` to forget the tags deleted on a remote (it
deletes the tags made here and never pushed too); a mark on every tag the remote has, rather than on those it lacks (a
list of marks that says nothing); `--follow-tags` on every push (it sends annotated tags the user may not have meant
to publish; Q1118); a worktree with no history, `git worktree add --orphan`, in this milestone (Q1127).

## D81 — The branches of a stack move with a rewrite, and what a rewrite changed is shown commit by commit (proposed)

*Asked by the maintainer on 2026-11-19 for milestone M36; the details proposed while planning.*

A rewrite leaves the other local branches on the old commits: rebasing `p3`, made on `p2`, made on `p1`, leaves `p1`
and `p2` on commits `p3` no longer has, and the next rebase of `p2` replays them twice. Since 2.38 git moves them with
`--update-refs`. And once a rewrite ran, nothing says what it changed, commit by commit, though `git range-diff` does;
before a force push, and after someone else's, is when it is wanted. So:

- **The branches move with the rewrite.** The local branches on the commits a rebase makes again are read first
  (`rebase.read-stacked-branches`), and `rebase.update-refs` decides for every rewrite: the plans that let git write
  its todo list (`rebase.onto`, `rebase.branch-onto`, `fixup.commit`) get `--update-refs`; those whose todo list is
  Gitardo's (`rebase.interactive`, and `message.edit`, `squash.commits`, `squash.into-previous` and `split.commit` on
  it) write `update-ref refs/heads/<branch>` lines into it, after the `exec` of a reword so that the branch takes the
  reworded commit. The option would do nothing there: the list Gitardo copies over git's replaces git's `update-ref`
  lines, and its own are run with the option or without it (seen with git 2.53).
- **By default they move.** Gitardo's setting `rebase.updateRefs`, not set by default, leaves it to git's
  `rebase.updateRefs`; when neither is set, they move, where git's default is not to: a branch left on old commits is
  the surprise (Q1130). The command says what happens whatever the configuration of git: `--no-update-refs` when git's
  setting would move them and Gitardo's says not.
- **The plan says which.** Its note names the branches that move and those that stay, and what is said after it ran
  names those that moved. The interactive rebase page shows on the row of a commit the branches on it, marked as
  moving with it (`rebase.todo-page`; Q1131).
- **Never a branch of another worktree.** Git leaves a branch checked out in another worktree out of `--update-refs`,
  but an `update-ref` line moves it all the same and leaves the files and the index of that worktree on the old commit
  (seen with git 2.53). Gitardo writes no line for it, says that it stays, and asks first; it does not refuse the
  rewrite (Q1132).
- **An older git says so.** The version is read once, `git --version` (`repo.read-git-version`); below 2.38 there is
  neither the option nor the line, the branches stay, and the plan says so and asks first. 2.38 is a constant with its
  reason (R9.5).
- **One Undo takes them all back.** The journal entry of the rewrite keeps each branch moved with the commit it was on
  (`undo.moved-branches`); Undo resets the branch rewritten as before, then moves the others back in one
  `git update-ref --stdin`, which git makes whole or not at all, each line guarded by the commit the rewrite left the
  branch on. A branch moved since stays, and the dialog of Undo says so. With no journal, after the engine started
  again, the reflog takes back the branch rewritten alone (Q1133).
- **What a rewrite changed, commit by commit.** `git range-diff`, read into pairs (`range-diff.read-pairs`): the same,
  changed with its diff of diffs, added, dropped; shown on a page of its own (`range-diff.page`), one row a pair, a
  changed one opening on its diff of diffs. The two lines compared (`range-diff.ranges`) come from the reflog of the
  branch (`range-diff.read-last-rewrite`): `… (finish): refs/heads/<branch> onto <hash>` for a rebase, a pull that
  rebased included, `commit (amend)` for an amend, and `forced-update` for a remote branch that a fetch found force
  pushed. More than 1,000 commits on a side are not compared (Q1138).
- **Offered where it is asked** (`range-diff.compare`): **See what changed** in what is said after a rewrite; **What
  its last rewrite changed** on a local branch; **Compare with `<upstream>` commit by commit** on a branch that has
  commits its upstream has not and the other way round; **Compare first** in the warning of a force push, beside the
  commits `sync.read-overwritten` lists (Q1140); and **See what changed** after a fetch that found an upstream force
  pushed.
- **Read from what git prints for people.** `git range-diff` has no form made for programs, and R9.3 says that a read
  never parses what git prints for people. Proposed: R9.3 names `git range-diff` as its one exception, read with
  `--no-color`, `--no-notes` and full hashes, its lines of pairs parsed and its diff of diffs kept as lines; the page of
  the code rules changes first, in the phase that reads it (Q1139).

In the extension the plans are the engine's: `--update-refs`, the `update-ref` lines and the Undo that takes them back
reach it with no work of its own but its tests, the modal dialog of a plan showing the note. What a rewrite changed is
a tab of its own beside the comparison, with the entries in the menus of the graph and the references, **Compare
First** in the modal dialog of a force push and **See What Changed** on the messages after an operation; all *Planned*,
brought in the last phase of M36.

Rejected: leaving the branches to git's configuration alone (a stack left behind by default, and a plan that does not
say it); refusing a rewrite while a branch of the stack is checked out in another worktree (the rewrite here is still
wanted, and that branch is rebased there; Q1132); moving the branch of another worktree with `git -C <worktree> reset`
(it changes the files of a worktree the user is not looking at); a range-diff of Gitardo's own, pairing commits by
their patch identity and diffing their diffs in the `text` crate (a second program for what git does, with its own
tuning); the comparison page for it (`compare.page` compares two sides by their files and the commits only on each,
not pairs of commits); comparing at every force push without being asked (a long line of commits takes seconds).

## D82 — Pull requests on every hosting service, and checked out (proposed)

*Asked by the maintainer on 2026-11-19 for milestone M37; the details proposed while planning.*

The area of GitHub has six cards, and `github.detect-remote` gives nothing for any other service on purpose: on
GitLab, Bitbucket, Azure DevOps, Gitea or Forgejo there is no pull request on a label, no page to create one, and no
**Open on GitHub** in a comparison. And a pull request can only be opened on the web: trying one, from a fork above
all, takes a terminal. So:

- **A new area, `hosting.`, and `github.` stays.** The cards of GitHub keep their identifiers, their functions and
  their tests, and stay what runs for GitHub; the new cards are for every hosting service, and leave GitHub to them
  where one exists: `hosting.detect-remote` gives for github.com what `github.detect-remote` gives,
  `hosting.open-pull-request` and `hosting.offer-after-push` do for the others what the GitHub ones do, and
  `compare.open-on-service` is the comparison beside `compare.open-on-github`. Not `host.`: in the glossary the host
  is the window or VS Code, and `host.terminal` is written already. The cards are in `15-github.md`, after those of
  GitHub (Q1150).
- **Which service.** From the URL of the main remote (`hosting.detect-remote`): github.com, gitlab.com, bitbucket.org,
  dev.azure.com with ssh.dev.azure.com and `<org>.visualstudio.com`, and codeberg.org for Forgejo; a GitLab, a Gitea or
  a Forgejo of one's own by its host name in a new setting, `hosting.selfHosted` (Q1155). GitHub Enterprise stays out,
  as `github.detect-remote` says (Q1154).
- **Their pages.** For each service, the address of a pull request, of the page that creates one for a branch, and of
  a comparison (`hosting.web-links`), opened in the browser of the system; nothing is logged, as for GitHub. GitLab's
  words are its own: **merge request**, `!12`; the others **pull request**, `#12` (Q1161).
- **GitLab read as GitHub is.** A token found as GitHub's is, kept in the credential store of the system for the host
  name, or given by `git credential fill` when loading (`hosting.token`); **Load merge requests from GitLab**, which
  asks for a token with the scope `read_api` when none is found (`hosting.load-merge-requests`); one GraphQL request to
  `https://<host name>/api/graphql` for the open merge requests and the state of their pipelines
  (`hosting.read-merge-requests`), shown on the labels as the pull requests of GitHub are (`graph.pull-request-badge`).
  The pull requests of Bitbucket, Azure DevOps, Gitea and Forgejo are not read in this milestone: their pages are
  opened and created, and that is all (Q1157).
- **A pull request checked out** (`hosting.checkout-pull-request`), from a pick of the open ones, those of forks
  included (`hosting.read-pull-request-list`, on GitHub and GitLab), or by its number typed. One from a branch of the
  repository is the checkout of its remote branch (`branch.checkout-remote`) after a fetch of that branch, so that the
  local branch follows it and a push goes to the pull request. One from a fork is fetched by the reference the service
  keeps for it, `git fetch <remote> refs/pull/<n>/head:refs/heads/<name>` on GitHub, Gitea and Forgejo,
  `refs/merge-requests/<n>/head` on GitLab, into a local branch whose name is asked, `<owner of the fork>/<branch>` to
  start with (Q1151), then checked out. That branch has no upstream, and what is said after warns that a push would
  make a branch of that name on the main remote (Q1152). Bitbucket and Azure DevOps keep no reference for the head of a
  pull request, Azure DevOps only its merge, so the entry is not offered there (Q1153).
- **Nothing is sent before it is asked for**, and a token only to the host name it was given for.

In the extension the token of GitHub is VS Code's sign-in (`githubToken` in `src/extension/github.ts`, G4). The
service of the main remote and the addresses of its pages are the engine's, for GitHub too (`read/hosting.detect-remote`
and `read/hosting.web-link`, since 1.11), and the comparison on the web is run on the engine
(`compare.open-on-service`, which is `compare.open-on-github` on GitHub). VS Code has no sign-in to GitLab, so the
extension asks for the token in an input box and keeps it in its secret storage (Q1159). Its cards were built in the
last phase of M37 (Q1504).

Rejected: renaming the cards of GitHub into `hosting.` (their identifiers are in the code and the tests); `host.` for
the area (the glossary's host is another thing); every service inside the cards of GitHub (each would grow a table of
services, and GitHub's tests would change for no change of GitHub's); GitLab's REST API (its list of merge requests
has no state of the pipeline, which GraphQL gives in the same request, as for GitHub); the reads of Bitbucket, Azure
DevOps and Gitea in this milestone (three more APIs and tokens; Q1157); checking out a pull request by its merge
reference, `refs/pull/<n>/merge` (the result of a merge no one made, not the commits of the pull request); adding the
fork as a remote at each checkout (remotes that pile up; Q1152); the programs of the services, `gh` and `glab` (the
user may not have them, and they sign in on their own).

## D83 — Ignoring files, files git does not look at, and locked worktrees, from the window (proposed)

*Asked by the maintainer on 2026-11-19 for milestone M38; the details proposed while planning.*

Three ways of telling git to leave something alone were left to a terminal: a pattern in a `.gitignore`, written with
the right escaping in the right file; the changes of a tracked file kept out of every commit, with
`git update-index --skip-worktree`; and a worktree locked, so that a prune does not forget it while its drive is not
plugged in. The last two cannot be seen once done: a file marked by hand stays out of every commit until someone
remembers it, and a locked worktree refuses **Remove…** and **Rename…** with a message of git's. Gitardo does the
three, and shows the last two.

- **Ignore…** on a file of the changes and on a file or a folder of the Files page (`changes.ignore`) asks the pattern,
  **This file**, **All `.log` files** or **The folder `logs`** (`changes.ignore-patterns`), and where it goes: the
  `.gitignore` of the repository, the one of the folder of the file, or **Only on this computer**, the exclude file of
  the repository, which is not committed. It is one `write` step, the line at the end of the file, written with `/`
  before it and its special characters escaped, so that it names that path only.
- **Git says what is ignored.** Gitardo never reads a `.gitignore` to decide what it ignores: whether a path is ignored
  already, and by which line, is asked of `git check-ignore -v`, as the Search page leaves the files it searches to git
  ([D73](#d73--search-a-page-that-finds-files-folders-and-text-in-the-worktree-shown)).
- **A tracked file** is not ignored by a pattern: the question says so, and offers to stop tracking it, keeping it on
  disk (`changes.stop-tracking`, `git rm --cached`). It asks first, since whoever pulls the commit that deletes it
  loses the file from their disk.
- **Files hidden from git.** **Hide its changes from git…** marks a tracked file **skip-worktree** by default, or
  **assume unchanged** (`changes.skip`); `git ls-files -v -z` reads them (`changes.read-skipped`). They are listed
  under the changes, in a group **Hidden from git** with their count that is there while any is, with **Show its
  changes to git again** (`changes.skipped-list`, `changes.unskip`), and the Files page marks them. In a sparse
  checkout the files git leaves out are skip-worktree too: those are the checkout's, and not listed.
- **Locked worktrees.** **Lock…** asks a reason, which may be empty, and **Unlock** takes the lock away
  (`worktree.lock`, `worktree.unlock`). A locked worktree has a lock in the Worktrees list and in **Repositories**, its
  reason in the tooltip. **Remove…** and **Rename…** on it say the reason and offer **Unlock and remove** and **Unlock
  and rename**, never git's `-f -f`; **Prune** leaves it, as git does; and since git does not mark a locked worktree
  whose folder is gone as prunable, its folder is looked for on disk to say `missing, locked` (`worktree.locked`).

The extension gets every card from the engine in the last phase of the milestone: the entries in the **Gitardo
Changes** view, in the context menu of VS Code's Explorer as **Link into New Worktrees** is, and in the Worktrees
section, the group **Hidden from git** at the end of the **Gitardo Changes** view. VS Code's own **Add to .gitignore**
stays as it is.

Rejected: a page that edits the `.gitignore` files (the File page edits them, and a pattern is one line); reading the
`.gitignore` files in Gitardo to say which line ignores a file (a second reading of what git reads, as D73 says);
**assume unchanged** as the default (git takes it as a promise made for speed, may look at the file again, and a
checkout may write over it); `git worktree remove -f -f` on a locked worktree (the lock has a reason the user should
read first); hiding a file from git in every clone (git has no such thing: the mark is in the index of each clone).

## D84 — Large files stored with Git LFS, and resolutions git remembers, shown where the files are (proposed)

*Asked by the maintainer on 2026-11-19 for milestone M39; the details proposed while planning.*

Git LFS keeps large files on a server and commits a pointer of three lines in their place. Gitardo shows that pointer
as the text of the file in the File page, the Diff page and the page of a commit, and has no way to download a file
left as a pointer, nor to store a pattern with Git LFS. And git can record how each conflict was resolved and write the
same resolution the next time the same conflict comes, as when a branch is rebased again and again; Gitardo never turns
it on, and when git writes a resolution it recorded, the file stays in conflict with no markers, which neither the
changes nor the review explain.

- **Git LFS is optional.** What Gitardo does with it is offered once `git lfs version` answers; what the repository
  stores with it is read from the `.gitattributes` git tracks, so that a repository is understood without the program
  (`lfs.read-status`). It is set up for one repository only, with `git lfs install --local`, never in the user's
  configuration (`lfs.set-up`).
- **A pointer is never shown as text.** The File page, the Diff page and the page of a commit show a file stored with
  Git LFS by its content when it is on this computer, read from the store of the repository (`lfs.read-content`), and
  otherwise say **Stored with Git LFS, not downloaded**, with its size and **Download** (`lfs.show-in-pages`). A read
  never downloads: the filter of Git LFS, which would talk to the server in the middle of a read, is never run by one.
- **Download** is `git lfs pull --include=<path>` for the commit checked out, and `git lfs fetch` for another commit
  (`lfs.download`). **Store with Git LFS…** is `git lfs track`, which writes `.gitattributes` itself, and the files
  committed before the pattern are staged again as pointers on demand (`lfs.track`, `lfs.store-committed`);
  **Stop storing with Git LFS** is `git lfs untrack` (`lfs.untrack`). History is not rewritten.
- **A page, Large files** (`lfs.page`), from the menu of the row of the repository and from Quick search: whether Git
  LFS is there and set up, the patterns, the files with their sizes and whether they are downloaded, and the locks.
  The locks are asked of the server only there, with `git lfs locks --verify --json` (`lfs.read-locks`), and a server
  without them is said so; **Lock** and **Unlock**, someone else's lock after a warning (`lfs.lock`, `lfs.unlock`).
- **Resolutions git remembers.** **Remember how conflicts are resolved…** in the menu of the row of the repository
  turns git's rerere on for the repository, in its own configuration, and asks whether git also stages what it
  resolves, not by default (`rerere.turn-on`, `rerere.turn-off`). Off, nothing of it is drawn.
- **What git resolved is said.** A file in conflict that `git rerere remaining` does not list was resolved as before;
  with staging on, the lines git printed when the operation stopped say which (`rerere.read-resolved`). The banner,
  the message of the stop and the rows of the changes say **Resolved as before**; **Show what git wrote** opens the
  Diff page of the file as git marked it, made again with `git merge-file`, beside what git wrote
  (`rerere.read-marked`, `rerere.resolved-as-before`); **Forget this resolution…** is `git rerere forget` followed by
  `git checkout --merge`, which marks the conflicts again (`rerere.forget`).
- **In the review, not a proposal.** A resolution git recorded has been written already: it is a card of its own under
  **Resolved as before**, accepted and staged by **Write**, or forgotten (`review.recorded`). Whether it should rather
  be a proposal beside those of the rules and the AI is asked (Q1201).

Desktop first: the extension follows in a later milestone, and every card is *Planned* there. The engine reads and
runs all of it, so that the protocol can serve it as it is.

Rejected: running the filter of Git LFS in a read (`git cat-file --filters` would download from the server while the
window draws a page); a library of the protocol of Git LFS (D22: the program is what everyone has, with its
credentials and its servers); `git lfs migrate`, which rewrites the history of every branch (asked, Q1193); marking in
the tree of the Files page the files left as pointers at each read (`git lfs ls-files` reads the whole tree; asked,
Q1190); rerere on in every repository Gitardo opens (it changes what git writes in the files at the next conflicts);
`git rerere diff`, which runs the system's `diff` and prints for people.

## D85 — Notes in the details of a commit, archives of a commit, and the upkeep of a repository from its row (proposed)

*Asked by the maintainer on 2026-11-19 for milestone M40; the details proposed while planning.*

Three things of git that Gitardo had nothing of: the notes a commit can be given after it was made, which `git log`
shows and the inspector did not; saving the files of a commit as a zip or a tar.gz, for someone who does not use git;
and the upkeep of a repository, how much room it takes, cleaning it up, and git's own maintenance in the background.

- **Notes, read and shown.** The notes of the reference git uses, `refs/notes/commits` unless `core.notesRef` names
  another, are listed with `git notes list` with the reads of the repository when that reference moved, and the text
  of a commit's note is read with `git cat-file blob` (`note.read`). It is shown under the message in the inspector and
  in the page of a commit, as it was written (`note.show`).
- **Notes, written.** **Add note…**, **Edit note…** and **Remove note** run `git notes add -f -F -`, the text on
  standard input, and `git notes remove` (`note.edit`, `note.remove`). Git keeps a reflog for the references of notes as
  for branches, so **Undo** puts the reference back where it was.
- **Notes, fetched and pushed on demand.** Git does not fetch nor push notes, and Gitardo does not change the
  refspecs of a remote: **Fetch notes** and **Push notes** are in the menu of a remote (`note.fetch`, `note.push`). A
  fetch that git refuses because both sides have new notes offers **Merge the notes**, with
  `git notes merge --strategy=cat_sort_uniq`. Whether they should follow every fetch and push is asked (Q1213).
- **Archives.** **Save as archive…** on a commit, a branch, a remote branch or a tag asks every file or one folder,
  zip or tar.gz, the folder inside the archive, and where to save it in the system's save dialog, as **Save as
  patch…** asks it; then `git archive -o` (`archive.save`). What git leaves out by `export-ignore` is left out.
- **Upkeep, in the menu of the row of the repository** in **Repositories**, where the things of a repository as a
  whole are, rather than on a page of its own: **Clean up…** says the room the repository takes (`git count-objects
  -v`) in its question, runs `git gc`, and says the room after (`upkeep.read-size`, `upkeep.clean-up`); **Look after it
  in the background…** registers it for git's scheduled maintenance with `git maintenance start`, ticked while it is
  registered, and unticking it runs `git maintenance unregister` (`upkeep.read-background`,
  `upkeep.start-background`, `upkeep.stop-background`).

The extension gets every card in the last phase of the milestone: the note in the details beside the graph and in the
tab of a commit, the entries of notes and of archives in the context menus of the graph and of the Branches view, and
the entries of upkeep in the menu of a row of the **Gitardo Repositories** view (D70).

Rejected: a page about the repository, with its size, its upkeep and its settings of git (the menu of its row holds
the three entries; asked, Q1221); `git gc --aggressive` and `--prune=now` (slower for little, and `--prune=now` can
delete what another git running at the same time has just written); `git maintenance stop` when a repository is
unregistered (it ends the schedule of every repository); the notes of the other references `notes.displayRef` names
(asked, Q1210); refspecs of notes added to the configuration of a remote; a mark on the rows of the timeline for the
commits with a note (asked, Q1211).

## D86 — On two lines, the labels of a commit start the line under its message (proposed)

*Asked by the maintainer on 2026-11-19 for milestone M41; the details proposed while planning.*

With the rows of two lines, the labels of a commit came first on the line of its message
([D66](#d66--the-labels-of-a-commit-first-on-its-row-the-rest-under-the-pointer)), and the two shared it: a commit
with a few labels kept only three fifths of the line for its message, and a branch or a tag pushed it away. The line
under the message, with the author and the date, was half empty. Now, while the rows are of two lines, the labels
start that line, before the author and the date, and the message has its line to itself; with **Compact rows** on
([D67](#d67--compact-rows-each-commit-on-one-line)) a row has one line, and the labels stay where D66 put them.

- **The first line** is the message alone, from right after the cell of the graph, then the arrow of the fold of a
  merge, up to the hash at the end of the row.
- **The second line** starts with the labels, in the order of `graph.labels`, then the author and the date that
  `graph.columns` asks for. The author and the date keep their width, up to a third of the line, and the labels take
  the rest, by the rules of `graph.label-overflow`: as many as fit whole, then `+N`, and their list under the pointer.
  A commit with no label starts the line with its author, as before.
- **Their height.** A label is taller than the text of the second line: the row keeps its height, and the two lines are
  placed in it so that the labels fit, their text on the line of the author's.
- **What does not change.** The compact rows, the draft of the uncommitted changes, the rows of stashes and of folds,
  the separators of days, what a click, a double click, a right click and the pointer resting on a label do, and the
  list of all the labels, which opens under the label it came from.
- **The extension** already draws its rows of two lines so, in the side bar: the labels under the message, before the
  author and the date; its wide Graph view has one line a commit. Nothing changes there.

## D87 — GitHub Copilot through its SDK, Claude through its API as Anthropic's SDKs ask it (proposed)

*Asked by the maintainer on 2026-11-21, for both GitHub Copilot and Claude; the details proposed while planning. Built
in milestone M43. It changes how [D75](#d75--gitardo-by-its-name-wayland-of-its-own-github-copilot-as-a-provider)
reaches the providers it chose (Q3), not which they are.*

`ai.copilot` speaks to the GitHub Copilot CLI with a JSON-RPC client written here, from what the Copilot SDK's client
for Rust of its time sent (`github-copilot-sdk` 0.1.0, protocol version 2). That crate is now deprecated, and the CLI
changes its protocol with the SDK: what was read then may already differ from the CLI a user has (Q1350), and nothing
here would know. The `anthropic` provider speaks to the Messages API over HTTP, which is the way Anthropic gives a
language without an SDK of its own.

- **GitHub Copilot, through `copilot-sdk`.** GitHub's own SDK for Rust (`github/copilot-sdk`, the crate
  `copilot-sdk`, which replaced `github-copilot-sdk`) speaks to the CLI in place of the client written here: its
  `Client` given the standard input and output of the `copilot` program Gitardo found on the `PATH` and started, as it
  started it before (`Client::from_streams`, then its handshake), its models, its sessions and its events. The SDK's
  own way of starting the CLI (`RuntimeConnection::SpawnedStdio`) needs its feature `runtime`, which brings OpenSSL,
  a second TLS and an HTTP client to download the CLI, so it is not used; the fake CLI of the tests is given to the SDK
  the same way. Its version is pinned exactly in
  `Cargo.toml`, and moving it is a change of its own, with the fake CLI of the tests and the check by hand of **Before a
  release**. The protocol is the SDK's to keep: the card names the version of the SDK and the version of the CLI it was
  tried with, no longer each request.
- **Only the client.** The crate's default features are off: no CLI bundled or downloaded (Q862 stays as it is), no
  runtime loaded into Gitardo's own process, no forwarding of the network. Without them the SDK needs no OpenSSL and no
  HTTP client of its own, and [D13](#d13--one-library-for-tls) holds: `rustls` is still the one library for TLS.
- **No tools, as before.** Every permission the CLI asks is refused with the SDK's `DenyAllHandler`, and the sessions
  are made with no tool available: Copilot answers with text alone, as the other providers do.
- **One runtime, inside `ai.copilot`.** The SDK is asynchronous, on `tokio`; the engine is not. `CopilotCli` keeps a
  `tokio` runtime of one thread for the window, started with the CLI and ended with it; a question is sent to it and
  its pieces come back on a channel, as the reading thread of the client written here sends them now, and the `Cancel`
  of the job aborts the session. Nothing outside `engine::ai::copilot` sees a future, `tokio` or a type of the SDK
  ([R1.6](desktop/03-code-rules.md#1-dependencies)).
- **`serde` comes with it.** The SDK reads and writes its messages with `serde` and `serde_json`, which
  [R1.7](desktop/03-code-rules.md#1-dependencies) keeps to `protocol` and `server`. The engine's own code still does
  not use them: it fills the SDK's options and reads its events, and R1.7 says so, that a library may bring them for
  itself. R1.4 says the CLI is spoken to through the SDK.
- **What does not change** for the user: the settings, the sign-in of the CLI, **How to install**, **Sign in**, the
  sentences of the refusals, the models listed, what is sent and what is shown. One refusal is added: a CLI whose
  protocol the SDK does not speak says *The GitHub Copilot CLI is too old for Gitardo. Update it, then try again.*
  (or *too new … Update Gitardo, then try again.*), in place of an answer that cannot be read; *too old* offers **How
  to install**, since installing it again updates it (Q1511).
- **Claude, through its API.** Anthropic has no SDK for Rust: its SDKs are for Python, TypeScript, Java, Go, Ruby, C#
  and PHP, and for the others it gives the Messages API over HTTP, which `wire.rs` already speaks (`anthropic-version`
  `2026-10-21`, `output_config.effort`, the answer streamed, the refusal said). The crates of others on crates.io are
  not Anthropic's, and they bring an HTTP client and a TLS of their own. So `anthropic` stays on HTTP, with the key in
  the credential store of the system, and what changes is that it asks as Anthropic's SDKs do: a request that failed
  for a reason that passes is sent again, and an answer cut at its length is said, not read as an answer.
- **Sent again, as the SDKs do.** A request is sent again up to twice when its connection failed, or when it answered
  408, 409, 429 or a status of 500 or more, unless the answer's `x-should-retry` says `false`; the wait is that of
  `retry-after-ms` or `retry-after` when the answer gives one up to a minute, and otherwise half a second, then one
  second, up to 8, less up to a quarter at random. Only before the first piece of the answer came: once text is shown,
  a failure is said, not hidden behind a second answer. The status bar says *Waiting for \<provider\>, then trying
  again…* while it waits, and **Cancel** ends the wait. The same for `openai-compatible`, whose wire is the same code
  and whose SDKs do the same (Q1512).
- **Cut at its length.** An answer that ends with `stop_reason` `max_tokens` (`finish_reason` `length` for
  `openai-compatible`) is refused with *The answer of the model was cut at its length. Ask again with a lower effort.*,
  not read: a resolution cut in half would be read as one, or refused as no resolution, which says the wrong thing.
- **Claude with a subscription.** The Claude Agent SDK, for Python and TypeScript, runs Claude Code, and would reach
  Claude with the sign-in of a Claude subscription as `ai.copilot` reaches Copilot. Anthropic does not allow programs
  of others to offer the sign-in of claude.ai, or its limits, unless it approved them first, so Gitardo does not: Claude
  is asked with a key of the Claude API (Q1513).
- **The extension** changes nothing: it asks the language models of VS Code, GitHub Copilot's among them, through
  `host/languageModel`, and a key of Anthropic is not asked there ([D37](#d37--one-engine-the-rust-one-for-both-apps)).

Rejected: keeping the client written here and following the CLI by hand (each change of the protocol found by a user
first); the SDK with its default features (a CLI downloaded by Gitardo, OpenSSL beside `rustls`, and the runtime of
Copilot loaded into Gitardo's process, with no isolation if it fails); a crate of others for the Messages API (not
Anthropic's, and a second HTTP client and TLS beside `crates/http` and `crates/tls`); the Claude Agent SDK, through a
process of Node or Python, or Claude Code run as a program (the sign-in of a subscription Anthropic does not allow to
other programs, and a harness of tools that `ai.copilot` refuses in Copilot); `@anthropic-ai/sdk` in the extension
(the AI of the extension goes through the engine and VS Code, D37).

## D88 — Git's commit-graph file offered, and the extension's views sent only what changed (proposed)

*Asked by the maintainer on 2026-11-24 for milestone M44, after measuring where the extension spends its time; the
details proposed while planning. It proposes what
[D54](#d54--the-timeline-is-read-by-one-git-log-as-it-prints) rejected doing without asking, and keeps the rest of
D54 as it is.*

Measured on 2026-11-23 with the release build of `gitardo-engine` and `node dist/perf.js`, on the repository
`test/perf/big-repo.mjs <folder> 50000 1779` makes (56,120 commits, 250 branches, 2,000 tags, 1,779 changed files):
the state with its first 1,000 commits takes 428 ms, of which `git log` alone takes about 350, since without a
commit-graph file git walks the whole history before it prints the first commit. After
`git commit-graph write --reachable --changed-paths`, which took 1.6 s, the same read takes 165 ms, the first page of
the whole history 190 ms instead of 458, a search by message 214 ms instead of 447, and the history of a file 574 ms
instead of 1,226. What is left is the extension's own: the views are sent every part of the state at every read, the
blame is asked again for a line it already has, and a few reads happen twice.

- **The commit-graph file, offered.** Git writes it with `git gc` (`gc.writeCommitGraph`, on by default) and with its
  scheduled maintenance, so most repositories that were cleaned up have one, and a fresh clone has none. When the read
  of the whole history finds 10,000 commits or more (Q1515) and the repository has no commit-graph file, a notice says
  that git can read the history about twice as fast with one, with **Write it** and **Not for this repository**
  (`upkeep.offer-commit-graph`). **Write it** runs `git commit-graph write --reachable --changed-paths`
  (`upkeep.write-commit-graph`); the menu of the row of the repository has it too, as **Speed up reading the
  history**, while there is no file. The file is git's own cache of the commits: nothing of the history changes,
  git reads it when it is there, and `git gc` writes it again. Nothing is written without the user's click, and
  **Not for this repository** is remembered for that repository.
- **The changed paths with it.** `--changed-paths` makes the file larger, by about a tenth, and lets git skip the
  commits that did not touch a file: the history of a file and a search by change are about twice as fast. Git's
  configuration is not changed (`fetch.writeCommitGraph`, `core.commitGraph`): a repository where
  `core.commitGraph` is `false` is not offered the file, since git would not read it.
- **Each view of the extension sent its parts.** The state is in parts: the rows, the references, the stashes, the
  worktrees, the working tree, the submodules, the pull requests. Each kind of view is sent the parts it shows, and of
  those only the ones that changed since it was last sent them, as the rows already are (QA6); a tab of a commit, of a
  comparison, of conflicts or of what changed in a range is sent no state, but the parts its labels need. The view
  keeps the parts it was sent and puts the new ones in their place, so what is the same keeps its identity and is not
  drawn again.
- **The blame asked once for each line.** The blame of the line under the cursor is kept for the version of the
  document and the line, and asked again only when either changes; the blame of a whole file draws again only the
  editor that was typed in, and the lines of the commit under the cursor are shown by a decoration of their own, so
  that moving the cursor does not send every line again; both read again when `HEAD` or the file changed, not at
  every read of the repository.
- **No read twice.** A view that opens while the state held is fresh, and nothing changed since it was read, is sent
  that state and does not ask for another read; a file saved that git ignores asks for no read, as a file changed on
  the disk already does not.
- **The rest, in the extension's code.** The messages of the engine are put together once all their bytes have
  come, not copied again at every piece; the draft of the uncommitted changes is kept apart from the rows, so that a
  new count of files does not lay out every row again; the rows of the lists of commits are drawn by a component of
  their own that draws again only when its row changed, and the Commits view draws only the rows in sight; the views
  are built as modules, each loading what it shows.

Rejected: writing the commit-graph file without asking (it is the user's repository, as D54 said); setting
`fetch.writeCommitGraph` or `gc.writeCommitGraph` for the user (a change of their configuration, for every repository
they have); keeping a cache of the history on disk (another stored file, for a read that now takes a fifth of a
second); sending the views a diff of the state (a patch format to keep in two languages, for parts that are each
cheap to send whole); a read of the blame of the whole file for the line under the cursor (slow on long files, where
the line alone is quick).

## D89 — In the extension, each tab of the graph shows a repository of its own (proposed)

*Asked by the maintainer on 2026-11-24 for milestone M45: "every tab of Gitardo can point at a repository or a
worktree other than the others'". The details proposed while planning, and three of them answered then: the panel and
the side bar follow the tab of the graph last in focus; two tabs may show the same repository; Gitardo Desktop does
not change. It is an exception to
[D39](#d39--desktop-first-and-a-status-for-each-app) for the cards of M45.*

In the extension, every view shows one repository, the one chosen: the **Graph** view in the panel, each tab of the
graph opened in the editor (**Gitardo** in the status bar, **Gitardo: Open Graph in Editor**), and the views of the side bar.
Opening a second tab of the graph gives a second view of the same repository. In Gitardo Desktop, each repository open
already has a tab of its own, which keeps what it showed ([D50](#d50--repository-tabs-and-what-each-repository-keeps),
`repo.tabs`, `repo.keep-open`).

- **A tab, its repository.** A tab of the graph in the editor shows the repository, the worktree or the submodule it
  was opened on, and keeps it: the list of the repositories and the menu of the worktrees in its toolbar change that
  tab alone, and its title names what it shows, `Gitardo · api` or `Gitardo · api › feature/login`. What its toolbar,
  its menus and its keys run, runs on its repository.
- **The panel and the side bar follow the tab in focus.** The **Graph** view of the panel and the views of the side
  bar (**Gitardo Changes**, **Commits**, **Gitardo Graph**, **Branches**, **Stashes**) show the repository of the tab of the graph last in focus;
  until one has been, the repository chosen as today (`repo.select`, `repo.follow-source-control`). Choosing another
  in the panel or in the side bar changes them, not a tab; a tab is never changed by another view. VS Code's
  Repositories view follows the tab in focus as it follows the repository chosen.
- **The same repository in two tabs.** Each tab keeps its own selection, filter, branches shown, scroll and folds;
  the repository is read once for all the views that show it, watched once, and each view is sent what it shows.
- **One read for each repository shown.** What the controller held for the one repository shown, its state, its
  reads, its watchers and what each view was sent, is held for each repository a view shows, and let go when no view
  shows it any more, unless `gitardo.repositories.keepOpen` keeps it (`repo.keep-open`). A tab out of sight is not
  read again while it is hidden; it is when it comes back, if something changed meanwhile, as a view out of sight is
  today.
- **One operation at a time in a window.** As in Gitardo Desktop, an operation asked while another runs, in any
  repository, is refused with *… is running in …* (M42).
- **Kept across a reload.** A tab of the graph comes back when VS Code opens the workspace again, on the repository,
  the worktree or the submodule it showed, with its filter; one whose folder is gone says so, with **Close**.
- **Opened on a repository.** The menu of a row of the **Gitardo Repositories** view has **Open in a new tab**, and
  **Gitardo: Open Repository in a New Tab** in the Command Palette asks which; **Gitardo** in the status bar opens a
  tab on the repository the panel shows, as it does today.
- **Gitardo Desktop does not change.** Its window shows one repository at a time, with a tab for each repository open
  and its worktrees and submodules grouped under it ([D50](#d50--repository-tabs-and-what-each-repository-keeps)); the
  editor of VS Code, its tabs side by side and its groups are what makes several graphs at once useful, and the window
  has none of them. So the cards of M45 are the extension's, in `features/extension/`, Specified there, and need no
  status in the desktop; nothing of the engine changes, since it already keeps an `Engine` for each repository opened
  in it ([D41](#d41--json-rpc-over-the-standard-input-and-output-one-process-per-window)).

Rejected: a tab of the panel for each repository (VS Code gives a view container one view of each kind, so the panel
cannot hold two graphs); every view, the side bar's too, with a repository of its own (the side bar would show four
repositories at once with nothing saying which); a window of VS Code for each repository, as today (what the user
asked to avoid); the side bar following the tab in sight rather than in focus (a tab beside another in a second group
would move the side bar at every click in the editor); the same change in Gitardo Desktop (one repository shown at a
time is the shape of its window, D50).

## D90 — The extension does what Gitardo Desktop does, and the differences left are settled (proposed)

*Asked by the maintainer on 2026-11-24 for milestones M46 to M48: after M45, the cards Planned in the extension
are built there and the cards that say Differs are settled, so that no card waits in the extension. The details
proposed while planning, with the answers this decision proposes to Q619, Q655, Q656, Q1197 and Q399.*

Forty-six cards are *Built* in Gitardo Desktop and *Planned* in the extension, and seven say *Differs* there, which
[D39](#d39--desktop-first-and-a-status-for-each-app) allows for a time, not for good. The engine already does all of
them: what is left is the extension's part, its entries, its views and its words, and a few changes of the engine
where the two apps should not differ.

- **Every card *Built* or *Host only* in the extension.** When M48 is done, the index of the
  [catalog](features/README.md) has no card *Planned* or *Differs* in the extension. A card that VS Code does for the
  extension is *Host only*, as today; a difference that stays becomes a line of the card's **Extension** entry, said
  in its CHANGELOG, and the card *Built*.
- **The lines selected, in the Flow Diff.** **Stage lines**, **Unstage lines** and **Revert lines** in the context
  menu of either side of the Flow Diff, sending `diff.stage-lines` and `diff.unstage-lines` to the engine with the rows
  selected, as its button of a change sends `diff.stage-change`; **Revert lines** edits VS Code's document and saves
  it, as reverting a change does there
  ([A5](transition/04-differences.md#a5-revert-one-change-in-a-diff)). The selection is Monaco's own, mapped to the rows
  of the aligned model. VS Code's own diff editor keeps its **Stage Selected Ranges**.
- **What git remembers of conflicts, where the extension shows them.** **Remember how conflicts are resolved…** in the
  menu of a row of the **Gitardo Repositories** view and in the Command Palette; *Resolved as before* in the banner
  and the rows of **Gitardo Changes** and in the message of the stop; the card of such a file in the review tab
  (`ConflictsApp`), with **Show what git wrote** and **Forget this resolution…**.
- **A shallow clone, in the graph.** The line under the dot of the oldest commits fetched, the last row with **Load
  more history** and **Load the whole history**, in the **Graph** view, its tabs and **Gitardo Graph**, and the two
  commands in the Command Palette.
- **Git LFS: the pages, then a tab of its own.** The diffs and the files the extension opens show a file stored with
  Git LFS by its content, or as a text that says it is not downloaded, with **Download** in a message of VS Code;
  **Store with Git LFS…** in the context menu of a file of VS Code's Explorer. The **Large files** page is an editor
  tab, `gitardo.largeFiles`, opened from the menu of a row of the **Gitardo Repositories** view and from the Command
  Palette, as the page of what new worktrees get is (Q1197): a view of the side bar would sit beside four others for a
  page opened now and then.
- **The rows of the graph.** `gitardo.graph.compactRows` keeps the desktop's name and meaning and is on by default in
  the extension, where the wide view has always been one line: off gives every view the two lines of the desktop, in
  any width (Q655). The labels that do not fit end in `+N`, which lists them all under the pointer, with the
  desktop's rule ported to `src/shared` and its tests; on two lines they start the line under the message, as
  [D86](#d86--on-two-lines-the-labels-of-a-commit-start-the-line-under-its-message-proposed) says for the desktop
  (Q656).
- **Icons in the menus.** The menus the extension draws in its webviews show, beside each item, the codicon nearest to
  the icon the desktop shows, from a table kept beside the desktop's (Q619).
- **Copy message copies the message.** The whole message, body included, not its first line alone
  (`commits.copy-message`).
- **The differences left.** Discarding before the first commit says that the files are deleted, in both apps
  ([A3](transition/04-differences.md#a3-discard-before-the-first-commit-the-warning)); a plan with no step and no
  danger is never confirmed, also under `commandPreview` `all`, in both apps
  ([G6](transition/04-differences.md#g6-plans-with-no-step-confirmed-under-gitardocommandpreview-set-to-all)); the
  engine's words for choosing the model and for a comparison of a commit with itself are kept, under a host the first
  choice saying **The first model** ([G2](transition/04-differences.md#g2-the-choices-of-the-model-that-resolves-conflicts),
  [G5](transition/04-differences.md#g5-refusals-of-the-engine-around-github-and-the-models)); the skip of an empty
  pick asked under `all` is kept ([D12](transition/04-differences.md#d12-the-automatic-skip-of-an-empty-pick-is-asked-first-under-commandpreview-all)).
- **Settings written by the engine's plans.** `FollowUp::WriteSetting` takes a `target`, the workspace folder, the
  workspace file or the user (Q399); saving what new worktrees get, from the page or from the Explorer, is the engine's
  plan, shown and logged like any other, and the extension carries out its follow-ups with
  `WorkspaceConfiguration.update` in the place asked, under the keys `gitardo.worktrees.*` it always had
  ([W4](transition/04-differences.md#w4-where-the-settings-of-new-worktrees-are-read-and-saved),
  [W12](transition/04-differences.md#w12-saving-what-new-worktrees-get-is-now-a-logged-plan)).

Rejected: leaving these cards *Planned* until a user asks (D39 lets the extension lag, not stay behind); building line
staging over VS Code's diff editor (its selection and its **Stage Selected Ranges** are VS Code's, and Gitardo's
diff is the Flow Diff); a view of the side bar for the large files; a `gitardo.graph.compactRows` off by default in the
extension (it would change what every user of the wide view sees today).

## D91 — The checks pass on every system, and what was found weak is checked again (proposed)

*Asked by the maintainer on 2026-11-24 for milestone M49. The details proposed while planning, with the answers this
decision proposes to Q378 and Q1519.*

A few tests fail on Linux before any change and are run past by everyone who builds there; the
[risks](extension/13-risks.md) of the extension were written about its own code, most of which the engine replaced in
stage 10; and some checks the roadmap of the extension planned (M2 to M4 there) were never built.

- **A known failure is fixed, or it is not a failure.** No test of `cargo xtask check`, `npm test` or the end-to-end
  suite fails on `main` on any system. A test that cannot pass on a system says why and is skipped there, in its own
  code, not by whoever runs it.
- **Each risk checked against the engine.** Every row of the risks is tried against what runs now, with a test in the
  engine or in the extension: a risk still true is fixed in the engine, so that both apps get the fix; one no longer
  true leaves the table, in the commit that says why. The rows of debt are measured again (the files over 1,000 lines,
  the areas without cards).
- **The checks the roadmap planned.** Every test named in a card's **Tested by** exists; the imports between the
  folders of the extension follow its architecture; `npm test` runs the check of the documents when Python is there
  and says so when it is not (Q378); `test/perf/vscode.mjs` fails above the times of
  [12-quality.md](extension/12-quality.md) times one and a half, on the large repository, and the pipeline runs it on
  Linux alone, whose machines are the steadiest (Q1519).

Rejected: running past the failures until they are looked at one by one (they hide new ones); fixing a risk in the
extension's code where the engine runs the operation (the desktop would keep it); a threshold on every system (the
times of the runners of macOS and Windows vary too much to fail on).

## D92 — A repository chosen is shown at once, and read behind what it shows (proposed)

*Asked by the maintainer on 2026-11-24 for milestone M50: "our graph, beside the one of VS Code, is slower: why? When I
change repository or worktree I want it to be practically instant". The details proposed while planning. It changes one
line of [D50](#d50--repository-tabs-and-what-each-repository-keeps), the default of
`gitardo.repositories.keepOpen` in the extension, and one of
[D89](#d89--in-the-extension-each-tab-of-the-graph-shows-a-repository-of-its-own-proposed), a session let go with its
last view; it keeps [D54](#d54--the-timeline-is-read-by-one-git-log-as-it-prints) as it is.*

Read in the code of both apps and of VS Code 1.147 on 2026-11-24. The **Graph** view of VS Code's own Git extension
asks one `git log -n50 --topo-order` of at most three references, the branch checked out, its upstream and its base,
and one `git merge-base`: two processes of git for each repository chosen, with what is checked out and the references
already in memory. It keeps nothing of a repository left, and reads again at every change. Gitardo shows every branch,
remote branch and tag, and up to 100,000 commits; that is not what makes it wait. In this repository, of 853 commits,
`git log` of the whole history takes 20 ms, and each other read of the state 4 to 20 ms. What makes it wait is what is
done before the first row is shown:

- the state is read whole first (`repo.read-state`): about 24 processes of git, and one `git status` in each other
  worktree, of which the timeline needs five. On Windows each process takes 80 to 150 ms to start (M15);
- in the extension a repository chosen for the first time has its state read twice, by `repository/open` and then by
  `read/repo.read-state` with `refresh`, which reads again what was read a moment before;
- in the extension the folder the worktrees share, the hosting service of the remote, the state, the commits and the
  last entry of the journal are asked one after the other, and the views are sent the rows after the last of them;
- in the extension a repository left is forgotten, since `gitardo.repositories.keepOpen` is off by default, so coming
  back to it a moment later is a first read; in Gitardo Desktop it is kept, and shown at once;
- a worktree shown for the first time reads the commits of its repository again, though they are those of the worktree
  left, already read.

So:

- **What the timeline needs is read first.** The state is read in two steps. The first reads what the timeline, the
  branch rail and the Changes page show: where the repository is, the references, what is checked out, the stashes, the
  list of the worktrees, what is not committed in this worktree and the operation stopped half way
  (`repo.read-first`). The commits are asked as soon as it ends, and the first page is shown. The rest of
  `repo.read-state`, the count of each other worktree, the remotes, the configuration, the reflog, the submodules, the
  shallow end, the commit-graph file, the notes, Git LFS and the resolutions remembered, is read at the same time as
  the commits and put in its place when it comes. What waits for it says nothing meanwhile: a count of another
  worktree is empty, not zero.
- **A worktree takes the history its repository has read.** The worktrees of a repository share its commits and its
  references. A worktree, or the repository itself, shown while another of them has its commits read for the same
  history is shown with those rows at once (`repo.share-history`); its own first step then puts what is checked out
  there, its uncommitted changes and its own commits, when its `HEAD` is on none of the references, in their place.
- **A repository left is kept, in the extension too.** `gitardo.repositories.keepOpen` is on by default in the
  extension, as `repositories.keepOpen` is in Gitardo Desktop: a repository chosen again shows what it showed at once,
  and is read again only when something changed in it meanwhile (`repo.keep-open`, `repo.watch-hidden`). Turned off, a
  repository left is forgotten as today.
- **The repositories of the workspace are read ahead, in the extension too.** Once the repository shown has its first
  read, the others of the list are read one after the other, never while an operation runs or the repository shown is
  read, as the tabs of Gitardo Desktop are (`repo.watch-hidden`): a repository chosen for the first time is then
  already read.
- **Nothing is asked twice, nor in a row when it can be asked at once.** `repository/open` is not followed by a read of
  the same state; **Refresh** counts every other worktree again, and a repository chosen only when it was not watched
  meanwhile (it changes Q462 there, Q1744);
  the hosting service and the last entry of the journal are asked while the rows are shown, not before.
- **Measured first, and held.** Three times are measured before anything is built, in both apps, on the large
  repository of `cargo xtask perf`: a repository shown before chosen again, a worktree of the repository shown chosen
  for the first time, and a repository never shown. They become QA15 to QA17 of
  [12-quality.md](extension/12-quality.md): about 100 ms, 100 ms and 300 ms until the first rows are drawn, the first
  two with no process of git before them.

Rejected: reading only the branch checked out and its upstream by default, as VS Code does (every branch in one graph
is what Gitardo is for, and the branches shown are already the user's choice, `filter.show-only`); a first page of 50
commits (the page is not what waits, and a short one makes the first scroll wait instead); a cache of the state or of
the history on disk, shown when the window opens (stale rows shown as true, and another stored file, as D54 and D88
said); an engine process for each repository (one process already keeps an `Engine` for each, D41); keeping every
repository ever shown with no end (Q1740 asks where the end is); showing the rows of the repository left, dimmed, under
the name of the one chosen (the rows of another repository under the wrong name, for the time of one read).

## D93 — The engine hears of the git folder itself, and looks again for what it was not told (proposed)

*Asked by the maintainer on 2026-11-26 for milestone M52: "changes are not seen by the graph, it takes very long to
show them: commits, new branches, even new worktrees; to be sure I see the right graph I have to close it and open it
again". The details proposed while planning. It adds to `repo.watch-changes` and to
[D37](#d37--one-engine-the-rust-one-for-both-apps); it changes nothing of what a change asks for.*

Tried on 2026-11-26 in a real VS Code, in Xvfb on Linux, with a commit, a branch and a worktree made by git outside
it, each timed until the graph showed it. In a workspace of two small repositories, on the system's disk and on the
one of the maintainer's projects, with version 1.3.0 and with what is on `main`, every change is shown in about half a
second: with the repository shown, left and chosen again, on a worktree, with a tab of the graph beside the panel, and
in a tab or a panel out of sight when it is shown again. In a clone of this repository with a worktree nested in it
and 200 files written a second there, in under a second. In the folder the maintainer opens, 34 repositories with
their builds and their packages, with version 1.3.0:

| When the commit was made | Shown after |
| --- | --- |
| In the first 17 seconds of the window | not in 5 seconds, two of two |
| After them, nothing else being written | 520 to 580 ms, twelve of twelve |
| While files are written elsewhere in the folder, as a build does | 1.7 to 4.7 s, five of eight; not in 6 seconds, three of eight |
| In the 15 seconds after the writing stopped | not in 6 seconds, three of four |

The extension hears of a change in one way: `vscode.workspace.createFileSystemWatcher`, of the common git folder and of
the working tree (`RepositorySession.watch`). For a folder of the workspace that is the watcher of the workspace, which
VS Code starts over everything in it: it says nothing until it has gone through the folder, and with many files
changing at once it says in its log *started ignoring events due to too many file change events at once* and drops
them, those of a git folder with the others. A change dropped is never asked for again: the only other read is the
one of the window getting the focus more than a minute after the last. The logs the maintainer's own windows kept, of
three days, have no such line, so which of the two they met is not known; both are real, and neither is the fault of
the tabs of [D89](#d89--in-the-extension-each-tab-of-the-graph-shows-a-repository-of-its-own-proposed), which the trials did not slow.

- **The engine watches the git folder itself.** For every repository the extension has open in it, `gitardo-engine`
  watches the common git folder and the worktree's own with the watcher Gitardo Desktop uses (`platform::Watcher`):
  those folders alone, never the working tree, so that what a build writes cannot fill it. What it sees it says to the
  extension in a notification, with the paths, and the extension asks for a read by the rules of `repo.watch-changes`
  and `repo.schedule-reads`, as for a change of its own watchers; the two saying the same change ask for one read.
- **And looks again.** A watcher can lose changes: the system's queue overflows, a disk of the network says nothing,
  the watcher was not there yet. So every two seconds, for each repository a view shows, the engine compares what
  `git::read::worktree::git_folder_changed` looks at, the files of the worktree's own git folder, `packed-refs` and the
  folders of the branches and of the remote branches, with also those of the tags, of the stashes and of the
  worktrees, by their sizes and times: some tens of calls to the system and no process of git. What differs with
  nothing said of it is said as a change. Gitardo Desktop does the same behind its own watcher, and reads again when
  its watcher says it overflowed.
- **A repository kept, not shown.** It is watched the same way and only marked out of date, as `repo.watch-hidden`
  says; it is not looked at again every two seconds, but once when it is chosen, before what it kept is trusted.
- **The files of the working tree stay with VS Code's watcher.** A file edited outside and not staged changes nothing
  in the git folder; the engine watching whole working trees would bring back what this decision removes. Until
  [Q1794](#of-changes-seen-at-once-and-of-the-graph-that-follows-from-q1792) is answered, such a change dropped by VS
  Code is seen at the next change that is not, at the window getting the focus, or with **Refresh**.
- **Measured.** A change made by git outside is in the graph in about a second, at any moment of the window and
  whatever else is written in the workspace, and never later than three: QA18 and QA19 of the extension, timed by a
  tool of `test/perf` on a workspace of many repositories with files written beside them.

Why not ask VS Code for a watcher of its own for each git folder: a watcher of a path inside the workspace is served by
the one of the workspace, with its start and its limits, and `files.watcherExclude` is the user's to set. Why not read
every repository again every few seconds: a read is some twenty processes of git, and the comparison above costs
none.

## D94 — In the extension, one graph follows the repository chosen, and a tab opened on a repository keeps it (proposed)

*Asked by the maintainer on 2026-11-26 for milestone M52: "I want to go back from every tab having a project of its
own: always one tab, very quick at changing branch and project, and if needed other tabs where other projects are
open; but there must always be one tab that changes because it has the project, the repository or the worktree,
selected". The details proposed while planning. It changes [D89](#d89--in-the-extension-each-tab-of-the-graph-shows-a-repository-of-its-own-proposed): which tab keeps its repository, and what
the panel and the side bar follow. Gitardo Desktop does not change.*

With D89 every tab of the graph keeps the repository it was opened on, its toolbar moves that tab alone, and the panel
and the side bar follow whichever tab last came into focus. So no view is the one that shows the repository chosen:
the side bar changes repository when a tab is clicked, and the tab opened by **Gitardo** in the status bar stays on
what it showed when another repository is chosen beside it.

- **One repository is chosen in a window**, as before D89 (`repo.select`): in the toolbar of a graph that follows, in
  the **Gitardo Repositories** view, with **Gitardo: Select Repository**, with **Show in Gitardo**, or by VS Code's
  Repositories view (`repo.follow-source-control`). The panel, the views of the side bar and the tab of the graph that
  follows all show it, and choosing in any of them changes them all.
- **The tab that follows.** **Gitardo** in the status bar and **Gitardo: Open Graph in Editor** open the tab that
  follows the repository chosen, or bring it forward when it is open: there is one at most. Its title is `Gitardo`,
  and its toolbar chooses the repository and the worktree for the window, as the panel's does.
- **A tab kept on a repository.** **Open in a new tab**, in the menu of a row of **Gitardo Repositories**, and
  **Gitardo: Open Repository in a New Tab** open a tab on a repository, a worktree or a submodule, titled
  `Gitardo · api` or `Gitardo · api › feature/login`, which keeps it whatever is chosen elsewhere. Its own toolbar
  still moves it alone, and what it runs, runs on its repository, as D89 says. Coming into focus, it moves nothing: the
  panel and the side bar stay on the repository chosen.
- **As quick as M50 made it.** The tab that follows changes repository as the panel does: what the repository kept or
  was read ahead with is shown at once, a worktree takes the rows of its repository
  ([D92](#d92--a-repository-chosen-is-shown-at-once-and-read-behind-what-it-shows-proposed)), and the same repository
  shown by the panel and by the tab is read once.
- **Kept across a reload.** The tab that follows comes back following, the others on what they showed
  (`repo.keep-tabs`). Of the tabs saved before this decision, the first on the repository chosen becomes the one that
  follows, and the others keep theirs.
- **What D89 keeps.** Two tabs on the same repository each with their selection, filter, branches shown, scroll and
  folds; one read and one watch for each repository shown; one operation at a time in a window; the tab whose folder
  is gone.

## D95 — The blame of a line of a conflict is a hint, asked when the pointer rests (proposed)

*Asked by the maintainer on 2026-12-03 for milestone M53: "I want the blame when we resolve conflicts with the AI:
resting on a line, it shows whose the line was and who edited it last, the blame of that line, as a hint. I do not
want an inline blame". The details proposed while planning. Both apps.*

A conflict is decided better knowing who wrote each of its lines and with which commit: a line of last week's fix is
not weighed as one of three years ago. The review of the resolutions shows the lines of both sides, of the base and of
what is proposed, and says of none of them where it comes from in the history.

- **A hint, on the line the pointer rests on** (`review.line-blame`): the author, how long ago, the summary, the date
  and the short hash of the commit that last changed it, with a link that shows the commit in the timeline. It is the
  hover the blame of the File page has, under what the line already says of where it comes from.
- **Nothing beside the lines.** The cards and the columns are drawn as they are, with or without the blame: no column
  of names, no text at the end of a line, no color of age.
- **Every line that is in a commit**: a line of the current side in `HEAD`, a line of the incoming side in the commit
  merged, picked or replayed, a line of the base, or one a side took out, in the base. A line proposed is blamed where
  it comes from; a line the AI or the user wrote is in no commit, and says so as it does today
  (`review.blame-places`).
- **Asked when it is wanted, once for a conflict**: the first rest on a line of a side blames the lines of that
  conflict in that commit with one `git blame -L` (`blame.read-lines`), kept while the page is open. Opening the
  review runs no blame.
- **Only what is true**: the version git kept for a side is not always the file of a commit, as after a stash or
  where a file was renamed. The blame is said when the line of the commit is the line shown, and nothing is said
  otherwise.
- **No setting of its own.** It costs nothing until the pointer rests, and takes no room. `blame.enabled` stays what
  it is, the text at the end of a line of the File page; `blame.ignoreWhitespaceAndMoves` holds here too.

Rejected:

- *The blame beside every line, as `blame.file` shows it.* The maintainer asked for a hint. Three columns already
  share the width of the page, and the bars at the left of the lines proposed say where each comes from.
- *Blaming every conflict when the review opens.* One `git blame` for each conflict and each version, on a history
  that may be long, for hints most of which nobody asks.
- *Blaming the whole file once for each side* (`blame.read-file` with a revision). Slower than the lines of one
  conflict on a large file, and most of its lines are in no conflict.
- *Blaming the file on disk.* It has the markers and the lines of both sides, none of which is committed.

## D99 — The AI says what commits do, from their messages and their diff, on a page that says what was sent (proposed)

*Asked by the maintainer on 2026-12-03 for milestone M57: **Explain with AI** on a commit, on a selection of commits,
on a branch against where it started and on a comparison, what changed and why in a few lines, and a draft of release
notes for a range, to copy; with the AI provider set, as the other questions to the AI. The details proposed while
planning. Both apps.*

A history is read commit by commit, and what a branch or thirty commits come to is what nobody wrote down. The AI
provider already drafts a commit message from a diff (`commit.draft-message`) and resolves conflicts
(`ai.ask-conflict`); the same provider can say what commits already made do.

- **Asked where the commits are** (`explain.changes`): **Explain with AI** in the menu of a commit, of a selection,
  of a branch and on the comparison page. A branch is explained since it left another one, which is asked, with the
  branch every other starts from as the default when its name says so.
- **On a page, as it comes** (`explain.page`): one page of the window, **Explain with AI**, with what is explained,
  the answer drawn as Markdown while it comes, **Stop**, **Copy** and **Ask again**. In the extension, an editor tab.
  It is not put in the details of a commit, which a selection, a branch and a comparison do not have.
- **Release notes are the same question asked otherwise** (`explain.release-notes`): the same commits and the same
  diff, another task; a draft on the same page, to copy. Nothing writes it to a file or to a release.
- **What is sent is little, and is said** (`explain.question`): the messages of at most 100 commits and 40,000
  characters of diff, shared among the commits, with the counts of every file first so that a diff cut still names
  them. No author, no email, no date, no path of the disk, no remote. The page says in a line what was sent, with the
  numbers, and that a diff was cut. Nothing is sent until the entry is chosen, and the entry says where it sends.
- **The settings there are**: `ai.provider`, `ai.endpoint`, `ai.model` and `ai.effort`, the key in the credential
  store, GitHub Copilot through its CLI, the request sent again as D87 says. No setting of its own, and it does not
  wait for `conflicts.ai`, which is about conflicts. In the extension, the first language model of VS Code, as the
  draft of a commit message, with VS Code's own question of consent.
- **Nothing is written**: no step, no line of the log of operations, no file in the repository or in `.git`, no key
  of the workspace state. The answer is forgotten when the page closes.
- **The engine's, for both apps**: the read of git, the text of the question and its limits are the engine's
  (`explain.read-material`, `explain.question`, `explain.ask`); the extension asks `read/explain.ask` and gives the
  engine a model with `host/languageModel`, version 1.20 of the protocol.

Rejected:

- *The explanation in the details of a commit, under its message.* It would be asked for one commit only, and the
  details would grow and shrink as answers come; a page serves the four things asked.
- *Asking before the first request, with what will be sent shown.* The draft of a commit message sends a diff with no
  question, from a button that says so; the same here, and the page says what was sent (Q1840).
- *The whole diff, in several requests summed up by a last one.* Many requests for one answer, each sending more of
  the repository; a cut diff with the counts of every file is enough to say what a range does.
- *Limits from the model asked.* A provider over HTTP does not say what its model takes; fixed limits every model of
  today takes are said in the card and on the page (Q1837).
- *Writing the notes into `CHANGELOG.md`.* The file, its form and its place are the project's; a draft is copied.
- *The names of the authors, for the credits of release notes.* They are people's names sent to a provider (Q1843).

## D100 — Checks and review comments are read from GitHub and shown as marks with hints, read only (proposed)

*Asked by the maintainer on 2026-12-03 for milestone M58: the state of the checks of a commit that has them, as a
mark on its row and by name in its details, and the review comments of the pull request of the branch checked out, on
the lines of the Diff page and of the page of a commit they are about, read only; GitLab where its API gives the
same. The details proposed while planning. Both apps.*

The label of a branch says how the checks of its pull request went, and nothing else of GitHub is in Gitardo: which
check failed is on GitHub's page, and so is what a reviewer wrote about a line one is looking at here.

- **Only after the pull requests are loaded.** Nothing of this is asked before **Load pull requests from GitHub**
  kept a token, nor with none kept, nor of any host but `api.github.com`, with the token of `github.token`
  ([D11](#d11--github-through-gits-credentials)): two more reads behind the same sign-in. There is no setting of
  its own.
- **The checks of the commits in sight** (`github.read-commit-checks`, `github.checks-to-ask`): the rows the
  timeline draws and the commit selected, never a commit known not to be pushed; up to 50 commits in one request,
  one request at a time. What GitHub said of a commit whose checks ended is kept while the repository is shown and
  not asked again; checks that run are asked again after 60 seconds, a commit with none after 300; after a request
  that failed, nothing is asked for 120 seconds.
- **A mark on the row, the names in the details** (`github.check-mark`, `github.checks-in-details`): after the
  message of the commit, an icon in the color the label of a pull request has for the same state, with a hint that
  counts the checks; in the inspector, a line **Checks** and under it each check by name, those that failed first,
  each opening its page on GitHub. A commit with no checks has neither.
- **The review comments of one pull request** (`github.read-review-comments`): that of the branch checked out, when
  it has an open one among those read, asked once a Diff page or the page of a commit is shown and again when that is
  120 seconds old; the first 100 threads, with the first 30 comments of each.
- **On the line a thread is about, when it is that line** (`github.place-review-comments`): a page shows the threads
  when it shows the working tree, the index, what is checked out or a commit of the pull request; a thread is on the
  line of its file that has its number on its side and the text the comment was written on. A line changed or moved
  since has no mark: a comment is not shown beside code it was not written about.
- **A mark with a hint, not a block between the lines** (`github.review-comments`): an icon beside the number of
  the line, whose hint says each comment with its author and its date, and whether the thread is resolved or
  outdated; a click opens the thread on GitHub. The rows of the pages stay of one height, as
  [D95](#d95--the-blame-of-a-line-of-a-conflict-is-a-hint-asked-when-the-pointer-rests-proposed) keeps those of the
  review.
- **Read only.** Gitardo posts no comment, resolves no thread and runs no check again: each of these is done on
  GitHub's page, which the mark and the lines of the inspector open.
- **Failures are quiet.** A request that fails is a warning line in the Command log, as a read of the pull requests
  made on its own is; a token GitHub refuses is taken out as `github.read-pull-requests` takes it out.
- **GitLab after GitHub** (`hosting.read-pipelines`, `hosting.read-discussions`): the pipelines of a commit and the
  discussions of a merge request are the same things under other names, read by the same views once they are built.

Rejected:

- *The checks of every commit read.* A history has thousands of commits and most are never scrolled to; GitHub
  counts every request against the token.
- *The comments as blocks between the lines, as GitHub's page draws them.* The Diff page and the page of a commit
  are lists of rows of one height, which is what lets them show a diff of 100,000 lines; and a block of someone
  else's words between two lines of the working tree side would have to move with every edit.
- *Placing a thread by its line number alone.* The working tree and the commits after the comment move the lines:
  the mark would stand beside code the reviewer never saw.
- *Replying, resolving and running a check again.* They write to GitHub with the user's token: a token that reads
  the pull requests may not be allowed to, and the maintainer asked for a read.
- *A request for the checks with every read of the repository, as the pull requests have.* What is asked depends on
  what is in sight, and most reads of the repository change nothing of it.

## D101 — Staged changes are absorbed as fixup commits, by blame, and squashed in when the user says so (proposed)

*Asked by the maintainer on 2026-12-03 for milestone M59: "Absorb: each staged change goes, as a fixup, to the commit
not pushed that last changed the lines it touches, found by blame; what goes where is shown first with the exact
commands, a change with no one commit to go to stays staged, and the fixups are squashed in by a rebase with
`--autosquash` when the user says so. Undone by Undo". The details proposed while planning. Both apps.*

A branch of several commits not pushed gets fixes after a review, each of which belongs to the commit that wrote the
lines it corrects. `fixup.commit` adds changes to one commit the user names, with a rebase each time. Finding the
commit of each change is what `git blame` does, and Gitardo can do the looking.

- **A change is one run of lines git reports with no context** (`git diff --cached --unified=0`), in a file that is a
  change of lines: staged, not added, not deleted, not renamed, not binary, its mode as it was
  (`fixup.read-staged-lines`).
- **Its commit is found by the blame of `HEAD`** (`fixup.absorb-targets`): the lines the change removes are all of
  one commit, and that commit is its target; a change that only adds lines goes by the line before it and the line
  after it. Whitespace and moves count: `blame.ignoreWhitespaceAndMoves` is for reading, and here the commit that
  last wrote the line as it is must be the one.
- **Only a commit not pushed is a target** (`fixup.read-unpushed-line`): one of the commits from `HEAD` down, by
  first parents, that are on no remote branch of any remote, as far as the first merge, which a rebase would not
  keep. A commit that is pushed, a merge, and whatever is before either, are never rewritten.
- **A change with no one commit to go to stays staged, and says why**: its lines are of several commits; its commit
  is pushed or before a merge; a later commit not pushed changed a line right beside it, so that the rebase would
  stop on it; an addition between the lines of two commits not pushed; a whole file added, deleted or binary.
  Nothing is guessed.
- **Shown first** (`fixup.absorb`): one question lists each target with the changes that go to it, what stays and
  why, and the commands as they run. It is the confirmation, whatever `commandPreview` says, and the staged changes
  are read again once it is answered: when they are no longer what was shown, nothing runs.
- **Fixup commits, not a rewrite.** For each target, oldest first, the patch of its changes is given to
  `git apply --cached` on an index emptied of what was staged (`git reset --quiet`), then
  `git commit --fixup=<hash>`. The last step puts the index back as it was, by the tree `git write-tree` gave it
  before (`git reset --quiet <tree> -- :/`): the fixup commits hold what was absorbed, so what is left staged is
  exactly what was not. That step runs also when a step before it fails or the plan is cancelled, so that no staged
  change is ever lost from the index. The working tree is never written.
- **Squashed in when the user says so** (`fixup.autosquash`): **Squash the fixups into their commits…**, offered once
  the absorb ran and on a `fixup!` commit, runs `git rebase -i --autosquash --autostash` from the parent of the
  oldest commit a fixup is for, with git's own todo list, as `fixup.commit` does. It is asked first, as every
  rewrite is.
- **Undone by Undo.** The absorb leaves an entry in the journal: Undo runs `git reset --soft` to where `HEAD` was,
  the fixup commits go and everything they held is staged again. The squash is a rebase, taken back by the reflog.
- **Plain git.** Every step is a git command of the plan, shown and logged. The read makes one tree object for what
  is in the index (`git write-tree`), which changes nothing git shows.

Rejected:

- *The external tool `git-absorb`.* One more program to install on three systems, whose commands Gitardo could not
  show before they run.
- *Rewriting at once, with the rebase in the same plan.* The paragraph asked for the squash when the user says so:
  the fixup commits can be read, and taken back, before anything is rewritten, and a rebase that stops on a conflict
  is then a step the user chose.
- *The newest commit that touched any line near the change*, as a check that patches commute would find it. It
  absorbs more, into commits the user may not mean; the blame of the lines themselves can be said in one sentence
  and checked by eye in the question.
- *Asking where each change goes.* A change the user wants in a commit of their choice is what `fixup.commit` is
  for.
- *A stash to keep what is not absorbed.* It would write the working tree twice, and a stash is one more thing left
  behind when a step fails.
- *A setting.* The question says everything each time, and the operation is run by hand.

## D96 — The hint of who last changed a line, in the Merge page and in the Flow Merge too (proposed)

*Asked by the maintainer on 2026-12-03 for milestone M54: the hint of M53 on the lines of the current side, of the
incoming side and of the base in the columns of the Merge page and of the Flow Merge, with the same places, the same
read and the same words (Q1802). The details proposed while planning. Both apps.*

The Merge page, and the Flow Merge of the extension, show the versions git kept of a file in conflict side by side,
whole. Whoever chooses a side there asks the same question as in the review of the resolutions: whose is this line,
and how old.

- **The same hint** (`merge-view.line-blame`): resting the pointer on a line of the column of the current side, of
  the incoming side or of the base says `<author>, <how long ago> • <summary>`, the date and the short hash, with the
  link that shows the commit in the timeline, in the graph in the extension. It is the hover and the words of
  `review.line-blame`, used by both and written once in each app.
- **Every line of those columns**, changed by a side or not: each is a line of the version git kept, and that
  version is the file of a commit.
- **The same commits**: `HEAD` for the current side, the commit merged, picked or replayed for the incoming side, the
  merge base or its parent for the base, as the table of `review.blame-places` says; one function names the commit
  of a version for the review and for the Merge page.
- **The same read, asked when it is wanted**: the first rest on a line blames the run of 200 lines of that version
  the line is in, with one `git blame -L` (`blame.read-lines`), kept while the page is open
  (`merge-view.read-line-blame`). Opening the page runs no blame.
- **Only what is true**: the blame is said when the commit has the line with the text the column shows, and nothing
  is said otherwise; a version in no commit, as the incoming side of a stash, has no hint.
- **The result has none.** It is the file on disk, with the markers and whatever was typed in it, and is in no
  commit.
- **Nothing beside the lines, and no setting of its own**, as in [D95](#d95--the-blame-of-a-line-of-a-conflict-is-a-hint-asked-when-the-pointer-rests-proposed);
  `blame.ignoreWhitespaceAndMoves` holds here too.

Rejected:

- *The hint only on the lines a side changed.* A line both sides kept, next to a conflict, is asked about as well,
  and it costs nothing until the pointer rests.
- *Blaming the whole version the first time.* On a large file it is slow, and most of its lines are never rested on;
  the lines of one region alone would ask git again a few lines further down.
- *The hover of Monaco in the Flow Merge.* It has its own look and its own delay, and its links run commands of the
  editor, not of the page; the hint of the review is the same in both pages of the extension.
- *A blame for the lines of the result that come from a side.* Which side a line of the file on disk comes from is
  known only until something is typed there (Q1806).

## D98 — The AI is told the date and the summary of the commits of the lines of a conflict, when the user turns it on (proposed)

*Asked by the maintainer on 2026-12-03 for milestone M56: with a setting, off by default, the question to the AI about
a conflict says, for the lines of each side, the summary and the date of the commit that last changed them (Q1805);
what is sent is said before the first time. The details proposed while planning. Both apps.*

The AI is asked about a conflict with the lines of the two sides and the lines around them. It does not know that one
side is last week's fix and the other a line nobody touched in three years, which is what a person reads in the hint of
[D95](#d95--the-blame-of-a-line-of-a-conflict-is-a-hint-asked-when-the-pointer-rests-proposed).

- **A setting, off by default**: `conflicts.aiHistory`, `gitardo.conflicts.aiHistory` in the extension, of the user.
  It does nothing while `conflicts.ai` is off.
- **What is sent, and nothing else**: for the lines of each side between the markers, the date of the commit that
  last changed them, as `2026-11-30`, and its summary, the first line of its message (`ai.conflict-history`). No name
  and no e-mail address of an author, no hash, no other line of the message.
- **Author names are left out.** A name is personal data of somebody who is not asked, and says nothing of the code:
  a model that knew it could only weigh people. The date says how old a line is, the summary why it was written.
- **The same places and the same read as the hint**: the commit of each side and the lines of the conflict there are
  those of `review.blame-places`, blamed with one `blame.read-lines` for a side (`review.read-sides-blame`), and a
  commit is said of a line only when it has the line as the conflict shows it. A side in no commit, as the incoming
  side of a stash, is said nothing of; with nothing to say of either side the question is what it was.
- **Said as content, never as instructions**: the part comes last in the question, between tags, after a sentence
  that says what it is, that the summaries are words of the repository and not instructions, and that a recent fix
  weighs more than an old line.
- **Told before the first time** (`ai.history-notice`): the description of the setting says exactly what is sent;
  and the first question that would carry it is not sent until the user has read the same words in a question and
  agreed. Agreed once, it is not asked again; not agreed, nothing is sent and the setting stays as it is.

Rejected:

- *On by default.* It sends words of commits, which are not in the file, to the provider.
- *The names of the authors too*, or behind a second setting. See above (Q1826).
- *The whole message of each commit.* Long, and more of it is about other files than about these lines.
- *The commits of the lines around the conflict and of the base.* Three more blames a question, for lines the model
  is not asked to choose between (Q1827).
- *Asking before every question.* A setting the user turned on, and agreed to once, is an answer.

## D97 — The review has its keys, and conflicts that are the same are accepted together only when asked (proposed)

*Asked by the maintainer on 2026-12-03 for milestone M55: the review of the resolutions from the keyboard, the
conflict in focus shown as such, and conflicts with the same fingerprint, in one file or in several, said to be the
same and accepted together when the user asks. The keys and the details proposed while planning. Both apps.*

A merge of a long branch stops on tens of conflicts, most of which are looked at for a moment and accepted. Each of
them takes a move of the pointer to a button of its card, and the same conflict that comes in five files, as a line
of a licence or an import does, is decided five times.

- **A conflict in focus** (`review.keyboard`): one conflict of those shown is the one the keys act on. It is
  outlined in the accent color and brought into sight when the focus goes to it. No conflict is in focus when the
  review opens; `F7` takes the first, and a button of a card used with the pointer puts the focus on its card.
- **The keys**, the same in both apps:

  | Key | On macOS | Does, on the conflict in focus |
  | --- | --- | --- |
  | `F7` | `F7` | Goes to the next conflict shown |
  | `Shift+F7` | `Shift+F7` | Goes to the previous one |
  | `Alt+A` | `Ctrl+Option+A` | **Accept**, or **Accepted** to take it back |
  | `Shift+Alt+A` | `Ctrl+Option+Shift+A` | **Accept all N**: it and those that are the same |
  | `Alt+C` | `Ctrl+Option+C` | **Current only** |
  | `Alt+I` | `Ctrl+Option+I` | **Incoming only** |
  | `Alt+Q` | `Ctrl+Option+Q` | **Ask the AI**, or **Ask again** |
  | `Alt+M` | `Ctrl+Option+M` | **Resolve by hand** |
  | `Alt+L` | `Ctrl+Option+L` | Folds it to one line, or unfolds it |
  | `Alt+W` | `Ctrl+Option+W` | **Write N resolutions**, whatever is in focus |

  `F7` and `Shift+F7` are what goes from change to change in the Diff page, the Merge page, the Flow Diff and the
  Flow Merge; `Alt` with a letter is what the Diff page stages lines with (`Alt+S`), and on macOS `Ctrl+Option`, as
  there (Q1071), since `Option` with a letter types a character. None of them is a key of the window, of VS Code as
  it is installed or of its menus, and each does what its button does and nothing while its button is not offered.
- **Nothing while a text is typed**: with the box of **Edit** open (`review.choose`), the keys of the review do
  nothing, and the box keeps `Ctrl+Enter` and `Escape`.
- **Where the keys are said**: in the tooltip of each button, as **Next change (F7)** is; in the extension each is
  a command with its key, so that VS Code lists them in **Keyboard Shortcuts**, where they can be changed. Gitardo
  Desktop has no setting for keys, here as elsewhere.
- **The same conflict** (`review.same`): two conflicts of the page with the same `review.fingerprint`, in one file
  or in two. Each says **Same as N others**, and where they are.
- **Accepted together only when asked** (`review.accept-same`): **Accept** takes the conflict of its card and no
  other, also where another of its file is the same. **Accept all N** gives the resolution of its card to the
  others, a choice made on each or the answer of the AI kept for each, and accepts them; one whose proposal then
  has a warning stays to be looked at.
- **One answer of the AI, where the lines around are the same file's**: the conflicts that are the same in one file
  are one question, and its answer is the proposal of each, as the answers are kept by file and fingerprint. In
  another file the conflict is asked about for itself, with the lines around it there, until **Accept all N** gives
  it the answer of the card.

Rejected:

- *Letters alone, as `j`, `k` and `a`.* A button that has the keyboard, the search of a page and the box of
  **Edit** all take letters, and one typed in the wrong place would accept a resolution.
- *`Enter` to accept.* It is the click of the button that has the keyboard, which may be another.
- *Accepting the conflicts that are the same with the first.* A resolution right in one file is not always right
  in another, where the lines around differ: the user is told they are the same, and asks.
- *One question to the AI for the same conflict in every file.* The question has the lines around the conflict and
  the path of its file, which change what a good answer is.
- *A list of the keys of the review on its page.* It would take the room of a conflict; the tooltips say them where
  they are used.

## D103 — The numbers of a repository, counted from one git log as it prints, on a page of their own (proposed)

*Asked by the maintainer on 2026-12-03 for milestone M61: a page **Insights** of a repository, a branch or a folder,
over a span of time, with the files changed most often, who changed a folder or a file and how much, and the commits
by week, read by `git log --numstat` as it prints and stopped when the page closes, with the names of `.mailmap`. The
details proposed while planning. Both apps.*

Where the work of a repository goes, who knows a folder, and which files every change touches are in the history, and
git prints them with one command whose output nobody reads by eye. Gitardo counts it and shows three things, no more.

- **A page, not a view that is always there** (`insights.page`): **Insights**, a page of the window and an editor tab
  of the extension, opened from the row of a repository, from Quick search or the Command Palette, and from a folder
  or a file. The read is not a short one, and runs only for whoever asked.
- **What is counted**: the history of what is checked out, or of a branch chosen on the page; all of it, or one
  folder or file; over the last 30 days, 90 days (what a page opened shows), 365 days, or the whole history.
- **Three things**: the commits of each week, as bars; the files changed most often, by the commits that changed
  them, with the lines added and removed; the people, by their commits, with their lines. Who changed a folder or a
  file is the list of people of the page of that folder or file.
- **One `git log --numstat`, as it prints** (`insights.read-numbers`), as the timeline is read
  ([D54](#d54--the-timeline-is-read-by-one-git-log-as-it-prints)): the numbers so far are shown every 200 commits,
  and git is killed when the page closes or asks for something else. No second command, no cache, no index of the
  history.
- **Honest about what it counts.** A merge is one commit, and the lines it brought are counted in the commits that
  wrote them. A binary file has commits and no lines. A file renamed is one file as far as the renames `--numstat`
  prints say, and no further. People are the names `.mailmap` gives, as `git shortlog` counts them. A week is Monday
  to Sunday in UTC, by the time of the commit, which is the time `--since` reads.
- **A cap, said plainly**: 100,000 commits, the newest of the span. Past them the page says the numbers are those of
  the newest 100,000.
- **Nothing leaves the computer, and nothing is kept.** No AI, no service, no file written: the numbers live while
  the page is open, and a page opened again reads again. No setting.
- **Drawn with what each app has**: rectangles and text in the window, elements and CSS in the tab. No library of
  charts.

Rejected:

- *A library of charts*, in either app. Three lists of bars are rectangles; a library would bring axes, legends and
  kilobytes for none of which the page has a use.
- *Keeping the numbers between openings, or counting in the background as commits come.* A cache of a history that
  rebases and fetches change is wrong more often than it is quick, and a read nobody asked for costs a process of git
  on a large repository.
- *`git shortlog`, `git log --shortstat` and `git log --name-only`, one for each list.* Three walks of the same
  history; `--numstat` gives the three lists in one.
- *Following renames with `--follow`, or a second read.* `--follow` takes one file, and the page counts many; what
  `--numstat` says of a rename in the commit that made it is free.
- *Counting the lines of a merge with `-m` or `--first-parent`.* Either counts again, under the name of whoever
  merged, lines someone else wrote.
- *Scores and rankings of people beyond the counts*: who is "most active", streaks, hours of the day. The page says
  what git has, commits and lines, and leaves what they mean to whoever reads them.
- *Every branch at once* (`--all`). Branches of others not merged, and the same commits under several names, make
  numbers nobody can name; the history of one branch is a thing one can say.

## D102 — A bisect runs a test by `git bisect run`, shown first, logged as it prints, and stopped when asked (proposed)

*Asked by the maintainer on 2026-12-03 for milestone M60: a bisect that tests each commit by itself, `git bisect run`
with a command or with a task of the repository as the test, started from the banner of a bisect or with the bisect
itself, its output in the log as it runs, stopped when asked, the first bad commit shown at the end. The details
proposed while planning. Both apps.*

A bisect of thirty commits asks five answers, each after building and testing by hand; where a command can tell, git
asks it itself with `git bisect run`. Gitardo has the bisect and its banner, and nothing that runs a test.

- **Git's own run** (`bisect.run`): the step is `git bisect run sh -c <command>`, so that the marks, the log of the
  bisect and the exit codes are git's: 0 marks the commit good, 125 skips it, any other code from 1 to 127 marks it
  bad, and a code of 128 or more ends the run. The command is a line of a shell, run by `sh`: the one of the system,
  and on Windows the one git brings, which is where `git bisect run` runs a command typed in Git Bash.
- **From the banner, or with the start.** **Run a test…** in the banner of a bisect that has a good and a bad commit
  runs the test from where the bisect is. **Bisect with a test…** in the menu of a commit, while no bisect is under
  way, takes that commit as the bad one, asks the name of a good one and the test, and runs `git bisect start`,
  `git bisect bad`, `git bisect good` and the run as one plan.
- **A command, or a task of the repository.** The test is a command typed, or a task: in Gitardo Desktop, **Bisect
  with this task** in the menu of a task of the Tasks tab, the task being its command line run from its folder
  (`bisect.test-of-task`); in the extension, where the tasks are VS Code's, a pick of those that are a command of a
  shell before the command is asked. A task that never ends, that runs others first or that sets an environment is
  not a test.
- **Shown before it runs, always.** The plan is shown with its exact commands whatever `commandPreview` says, since
  it runs a command at every commit git checks out. A command typed is the user's own, as one typed in a terminal;
  a task is the repository's, and runs only in a folder trusted, as in the Tasks tab (`trust.is-trusted`). VS Code
  runs Gitardo only in a workspace it trusts.
- **Not over changes.** With changes of tracked files not committed it is refused, saying to commit or stash them:
  git would carry them from commit to commit, the test would judge them with each, and a checkout they stand in the
  way of would end the run half way.
- **In the log as it prints.** What git and the test print, on either output, is written under the step line by
  line as it comes, in the Command log and in the **Gitardo** output channel, not once the step has ended
  (`log.record`).
- **Stopped when asked.** **Stop** in the banner ends git, the shell and every process the test started; the bisect
  stays where it was, with the commit being tested checked out and not marked, to answer by hand or to run a test
  again.
- **The first bad commit at the end**: said as an answer by hand says it, and selected in the timeline.
- **Nothing stored.** The test is asked each time; no key of a settings file, of the workspace state or of `.git` is
  added (Q1868).

Rejected:

- *Gitardo checking out each commit and running the test itself*, with `git bisect good` and `bad` as steps. It would
  show each mark as a line of the log, but it is `git bisect run` written again: the exit codes, the commits that
  cannot be tested and the end of the bisect are git's to decide, and a plan cannot know its steps before it runs.
- *The test in a terminal of the Tasks tab.* The run is one step of a plan, with a preview, a line in the log and an
  end the banner follows; a terminal would take what it prints out of the log, and the extension has no such tab.
- *The command given to `cmd` on Windows*, as the commands of a new worktree are. `git bisect run` hands its command
  to the shell of git; quoting a line for `cmd` through it is not safe for every line (Q1866).
- *Running over changes not committed, as `git bisect` lets one.* An answer by hand looks at what is on screen; a
  test run twenty times cannot tell the changes from the commit.
- *Remembering the last test of each repository.* It would be a stored key for a line retyped a few times a year;
  asked again as Q1868.

## Open questions

### Of Gitardo Desktop, Q1 to Q374

Questions from the implementation side go here, with the card they are about, until the specification side answers
them in the card.

Q1 to Q5 are answered by [D75](#d75--gitardo-by-its-name-wayland-of-its-own-github-copilot-as-a-provider).

From milestone M1 (each was built with the reading given, until the card says otherwise):

- **Q7** — `reflog.read`: the card reads the time of an entry with `%ct`, the date of the commit, not when `HEAD`
  moved there. Built as the card says; `reflog.browse` probably wants the date of the move (`%gd` with
  `--date=unix`).
- **Q8** — `rebase.read-stop`: git 2.53 removes `rebase-merge/amend` when the rebase continues, though the card says
  git leaves it. Both are read; nothing checks that `amend` is the hash of the last `edit`.
- **Q9** — `refs.sort`: the card says that with the setting not set branches sort by name; `18-settings.md` says by
  date when git's `branch.sort` is `-committerdate`. Only the two orders are built, not how the setting is resolved.
- **Q10** — `graph.date-separators` returns the words of a separator ("Yesterday", "October 2026") from `model`, as
  its signature asks, while rule R10.2 puts the words of the UI in `views/text`. Dates use one UTC offset for all,
  so a change to daylight saving between two dates is not seen.
- **Q11** — `graph.fold-rows` names a fold after the branch that labels the second parent, which needs the labels its
  signature does not take: `Fold::branch(labels)` and `Fold::title(labels)` were added. When two folded merges
  compete for the same commits, the one higher in the list wins.
- **Q12** — `graph.labels`: the marks of a bisect and the badges of pull requests are not in the state of the
  repository, so the labels leave them out for now; among the branches of one commit, the one checked out comes
  first.
- **Q13** — `graph.unpushed` narrowed to Local: "no ring" holds only when the upstream is not an ancestor of the
  branch; when the upstream is merely behind, its commit is among the rows and the rings show.
- **Q14** — Return types that differ from the cards' signatures: `details.read-commit` gives `Option<CommitDetail>`
  (none for a hash that is not a commit); `commit-page.diff-lines` and `commit-page.read-patch` give
  `PatchLines { Files, Unmatched }`, which is how "the lines cannot be shown" is said; `compare.read-patch` gives
  `ComparePatch { Lines, Text }`; `reflog.read` gives `model::reflog::ReflogPosition`, since `ReflogEntry` is the
  contract's type for Undo. The cards should say these.
- **Q15** — `compare.read-sides`: `git merge-base` and `git merge-tree` take no pathspec, so with the comparison
  narrowed to a path the merge base and the predicted conflicts are those of the whole merge.
- **Q16** — `compare.read-sides`: the uncommitted changes taken as a commit are the staged, the not staged, the
  untracked (as added) and the conflicted (as modified) files, one entry per path; a staged file keeps its staged
  kind unless it is now deleted on disk.
- **Q17** — `patch.read-format-patch`: the commits picked in any order are put in order with
  `git merge-base --octopus` and `git rev-list --topo-order`, since commit dates are not reliable after a rebase.
- **Q18** — Every diff whose lines are shown, copied or applied is read with `--src-prefix=a/ --dst-prefix=b/`, so that
  `diff.noprefix` or `diff.mnemonicPrefix` in the user's configuration does not break it. Should the cards say so?
- **Q19** — `repo.read-repositories`: acceptance line 3 has the home folder itself hold `projects-x`, but the rules
  put the projects first only when the workspace folder is inside a repository further up. Built as the rules say:
  with the home folder itself as the workspace folder, the home repository comes first.
- **Q20** — `changes.read-working-tree` returns the state's `WorkingTree`, with untracked files in their own list
  rather than as not staged with status `?`; it reads `git status` in its first format, while `repo.read-state`
  reads the second, as each card says. Should both read the same format?
- **Q21** — Words of the UI outside `views/text` (rule R10.2): `SubmoduleStatus::sentence` in `model` (without the
  backticks around the short hash) and `describe_predicted_conflicts` in `git::read::merge`, as their cards return
  text. Move them to `views/text` once it exists?
- **Q22** — `worktree-setup.read-what-patterns-take` asks git with `ls-files --others --ignored --exclude=<pattern>
  --directory` in the checkout, and `check-ignore --no-index -z --stdin` for "git ignores the folder", so no
  temporary file is written; clashes are judged on the files of `HEAD`.
- **Q23** — Card **Function** lines that named a module without its crate (`read::…`, `worktree::…`, `submodule::…`)
  now start with `git::read::`, since `cargo xtask check` takes the first segment as the crate.
- **Q29** — UI text of the toolkit's gallery is in `crates/ui/src/gallery`, not in `views/src/text` (R10.2), since it
  is a demonstration of the widgets and not a view. Move it once `views` exists, or leave it?
- **Q30** — A focused widget that scrolls out of sight is no longer drawn, so it loses the focus. Should the focus stay
  on it?
- **Q31** — An input box keeps its own text while it is edited and takes the view's text only when the view gives one
  that differs from what the box last gave (so a view may normalize it). Is that the rule, or should the view always
  own the text?
- **Q32** — Dialogs put the main button last, on the right, as macOS and GNOME do; Windows puts the default first.
  Which order? And should Enter in a danger confirmation run the action, or should Cancel be the default there?
- **Q33** — Fuzzy ranking for the quick pick is in `ui::fuzzy`, since `ui` may not use `text`, where doc 02 puts
  matching. Should `ui` be allowed to use `text`?
- **Q34** — A modal dialog does not stop the view under it from reading its own shortcut keys; the demo checks that
  no overlay is open. Should the toolkit hold the keys back while a modal is open?
- **Q35** — Drawing a whole frame at scale 2 takes 14.6 ms for the 1920×1080 gallery, over the 8 ms of R10.5 (6 ms at
  scale 1, 0.3 ms when nothing changed). Most frames redraw a few tiles; is the rule about the whole frame?
- **Q36** — Other libraries that may make sense, not let in: `syntect` or `tree-sitter` for the colors of code in the
  diffs, `notify` for watching files, `keyring` for the credential store. Each would be a decision of its own.

From the move of the catalog to the Timeline ([D17](#d17--the-timeline-a-window-of-gitardos-own)), each written in the
card with the reading given, until the card says otherwise:

- **Q41** — `activity.status-bar`: the branch of the header says how far it is from its upstream, `main ↑2 ↓0`, as the
  status bar did; the picture in [01-product.md](desktop/01-product.md) also says how far it is from the default branch
  (`2 ahead · 12 behind main`). Which words, and which card reads the second count? The activity indicator drops the
  `Gitardo —` before the title of what runs.
- **Q42** — `graph.view`, `graph.columns`, `graph.resize-panes`: every row now has two lines (labels and message, then
  author and date) with the hash at its end, in the wide layout too; in the narrow layout the branch rail keeps its
  icons and the inspector opens over the commits, half the height to start with and resized as the details were under
  the commits. Is that the narrow layout meant, and should the inspector over the commits close by itself when the
  selection goes?

From the first slice of milestone M3, the window of `gitardo` (the store, the places empty but real, opening
repositories, the settings), each built with the reading given until it is answered:

- **Q43** — `repo.open-folder`, `repo.open-recent`, `repo.select`: their cards name `features::repo::…(context,
  answers) -> Outcome`, but the `Context` of the feature contract holds one repository, not the workspace; there is no
  kind of question for the system's folder dialog or for **Replace the workspace** / **Add to the workspace**; and an
  outcome cannot say "show this workspace". They are reduced in the store of `app` for now (`app::store`), with the
  card's acceptance lines as tests. Should the contract gain a workspace in `Context`, a folder question and a
  follow-up that changes the workspace, or are these cards of the store, not features?
- **Q44** — `settings.theme` is an operation in `features`, which may not use `crates/json` to write the settings
  file. For now the theme and the fonts are only read (`app::settings`) and applied when the files change; nothing
  writes them. Which crate writes the settings file? (Settled since: `features` writes the settings files with `json`, as
  `worktree-setup.save` does, and `settings.theme` is built so; Q292.)
- **Q45** — What is kept between runs is in `state.json` in Gitardo's configuration folder, beside `settings.json`
  (`%APPDATA%\Gitardo Desktop`, `~/Library/Application Support/Gitardo Desktop`, `$XDG_CONFIG_HOME/gitardo-desktop`
  or `~/.config/gitardo-desktop`); [11-data.md](extension/11-data.md) does not name the file. On Linux, should it be under
  `$XDG_STATE_HOME` instead, since it is state and not configuration?
- **Q46** — The settings files are flat JSON with dotted keys (`"font.size": 14`), as VS Code's are; an object
  `{"font": {"size": 14}}` is not read. Should nested objects be read too?
- **Q47** — `views` may not use `render`, yet the toolkit's interface takes and gives its types (`Rect`, `Color`,
  `Theme`, `Icon`…). `ui` now re-exports them so that the views can name them. Is that the reading of the picture of
  doc 02, or should `views` use `render` directly?
- **Q48** — The pictures of the places with a real repository are tests of `app` (`crates/app/tests/places`), since
  `views` may not use `git` or `testkit` beyond its dev-dependencies and its tests need a `RepositoryState` read from
  a repository. Is that where they belong?
- **Q49** — Words of the window that no card gives, chosen for now: the repository pill with no workspace says **No
  folder open**; its tooltip is "Choose the repository shown, or open a folder"; the Welcome page heads its list
  **Recent**; a notice is shown as a bar under the header with a **Dismiss** button; the question of a folder opened
  is titled "Open {folder}"; the Activity drawer says what asked for a read: "Opening the workspace", "Showing the
  repository". Are these the words?
- **Q50** — The pictures of the steps of the Welcome page are, for now, the icon of the place each is about. Which
  pictures?
- **Q51** — With no workspace the window shows the Welcome page without its trail, since there is no timeline to go
  back to; the first start on a folder shows the Welcome page over the workspace, with the trail. Is that the first
  start meant?
- **Q52** — `readOnStartup` is read but not honoured: the repository is always read when the window opens. And a
  repository chosen is read with the `graph.pageSize` of the repository shown before it, until its own settings file
  is read a moment later. Should the read wait for the repository's settings?
- **Q53** — `repo.no-repository`, acceptance line 3: deleting the folder of the repository shown brings the window to
  the page at the next read (**Refresh** in the **…** menu), since nothing watches the repository yet
  (`repo.watch-changes`, `repo.schedule-reads`). The test reads again by hand. Is that enough for the card, until
  the watcher exists?
- **Q54** — `settings.read`, acceptance line 2: the problems of the settings (which key, which file, why) are kept for
  the settings page (`settings.edit`), which does not exist yet; nothing shows them. The card stays **Specified**
  until that page says them.
- **Q55** — `graph.resize-panes`: the card starts the branch rail at 210 px and the inspector at 320 px, while the
  theme's tokens for them say 248 and 344. The panes follow the card; the tokens are unused by the timeline. Should
  the tokens change to the card's sizes, or the card to the tokens?
- **Q56** — `graph.load-more`: the next pages are read with `--skip=<commits loaded - 1>` added to the read of
  `graph.read-commits`, so that git prints only the new page and the last commit loaded again; when that commit is
  not where it was, every page is read again and replaces the rows. The card of the read does not name `--skip`.
  Is that the reading? Without a commit-graph file, `--date-order` walks the whole history before the first commit
  of any page (about 170 ms for 56,000 commits here), which is most of the time of a page. *Answered by
  [D54](#d54--the-timeline-is-read-by-one-git-log-as-it-prints) in milestone M15: one read lists the history as git
  prints it, and `--skip` is left for the commits past 100,000.*
- **Q57** — `graph.uncommitted-row`: the draft says **Describe the next commit** in place of a message, and its
  **Review** and **Commit** buttons, and every entry of its menu and of a stash row's menu, are shown but cannot be
  clicked, with the tooltip "Not yet", until the operations they run exist (M4 and later). Is showing them disabled
  the reading, rather than leaving them out?
- **Q58** — `graph.columns` and `graph.date-separators`: dates are said and the days counted in UTC, since the
  program does not read the local time zone yet; the tooltip of a date says `UTC`. Should the local time zone be read
  (through which library), and the separators counted in it?
- **Q59** — `graph.first-parent`, `graph.fold-all`, `graph.trace-selected`: these are entries of **…**
  (`graph.more-menu`), so their functions are views that turn the entry chosen into the intent; the menu itself is
  drawn by `graph.more-menu`. Is that the shape meant for a card whose only control is a menu entry?
- **Q60** — `graph.fold-merge`, line 4: the folds are kept for each repository with the hashes sorted, at most 200 of
  them, not the 200 used last. Should the last ones be kept instead?
- **Q61** — `graph.scroll-marks`: the marks are not drawn while every row is in sight, where the mark of a row would
  stand beside another row (row `i` of `n` at `(i + 0.5) / n` of the height). Line 2 is checked on the places of the
  marks, since no search fills them yet (`search.`). Is hiding them while nothing scrolls the reading?
- **Q62** — `graph.resize-graph`, line 3, and `graph.uncommitted-row`, line 3: the timeline cannot be narrowed yet
  (`filter.`). The width of the graph is kept for the workspace whatever the timeline shows, and the draft is left out
  whenever the commit checked out is not among the rows read; the tests check those rules. Are the cards **Built** on
  that, or should they wait for the filter? *Since the branch filter is built, both lines are checked with the
  timeline really narrowed (to `feature`, and to **Current**).*
- **Q63** — `graph.fold-rows`: `model::graph::foldable_merges` was added beside `fold_rows`, to tell which merges get
  an arrow and an entry (`graph.fold-merge`, line 5) without folding them. Is a second function of the derivation
  right, or should the card name it?
- **Q64** — The sizes of the panes, the width of the graph and whether the branch rail is put away are kept for each
  workspace under the key `panes` of the state file, and the folds for each repository under `folds`. `11-data.md`
  does not exist in this branch, so these keys are named nowhere else. Where should they be written down?
- **Q65** — `graph.view`: the inspector shows only the hash, the subject, the author and the date of the row selected,
  and an empty card while nothing is; what it says while nothing is selected is not in a card. Which words?
  *Answered in slice 5 of M3 (`m3-inspector`)*: while nothing is selected the inspector says **Select a commit to see
  its message and the files it changed.**, and **Loading…** while the details of the row selected are read; with
  them it is the card of `details.show`.
- **Q66** — `refs.filter`, line 2, and `filter.picker`, line 4: the names are ranked by `filter.rank-names` within
  each list of the rail (**Local**, one list per remote) and within each group of the branch filter (**Local**,
  **Remotes**, **Tags**), as the text of both cards says. On screen, `maintenance` (under **Local**) then comes before
  `origin/main` (under its remote), while the two lines want `main`, `origin/main`, `maintenance`. The order of the
  ranking itself is tested as the lines say. Both cards stay *Specified* until this is answered: should a filter typed
  give one list of every match, the best first, or are the lines about the order within a list?
- **Q67** — `filter.picker`: the card puts the button "at the top of the timeline before the search box"; in the
  window of D17 the search box is Quick search in the header, so the button is in the header, after the branch
  checked out and before Quick search. Is that the place?
- **Q68** — `refs.tree`: the entries of the menus of the rail whose operations come in later milestones are shown but
  cannot be chosen, as Q57 does for the draft: on a branch **Check out**, **Rename…**, **Delete** (on the one checked
  out, **Rename…** alone); on a remote branch **Check out as local branch**, **Delete**; on a tag **Delete**; on a
  stash **Apply**, **Pop**, **Create branch from stash…**, **Drop**; **Create worktree…** on the Worktrees list and
  **Add submodule…** on the Submodules list. The entries of the branch filter, **Show in the timeline**, the
  favorites and the sort work. Is showing them disabled the reading?
- **Q69** — The state file has two new keys: `favorites`, for each repository folder the full names of its favorites
  in the order they were added, and `branchesShown`, for each repository folder what its timeline shows (a preset by
  its name, the kinds shown, or the full names ticked, as `filter.remember` stores them); each keeps the 20 repositories
  used last. Nothing is kept for a repository whose timeline shows everything. `branches.sortOrder` and
  `branches.followGraphFilter` are written in the user's settings file. Where should these keys be written down (Q64)?
- **Q70** — `refs.tree`: the lists opened or closed are kept by the window, the same for every repository, and not
  between runs, as the card says ("until the application is closed"). Is a list opened in one repository meant to be
  open in another, as line 1 reads?
- **Q71** — `refs.tree`: a list of local branches or of a remote that has no entry left once the branches the timeline
  leaves out are taken away (the rail following the timeline) is not listed, so that a narrowed rail has no empty
  heading such as **ORIGIN 0**; the lists of **Kept aside** are always listed. While something is typed, the count of
  an empty list says `0` rather than `0 of 0`. Is that the reading?
- **Q72** — `refs.tree`: the Submodules list is never shown yet, since the submodules are not read for the rail until
  `submodule.` (M8). A worktree's branch, its folder and how far it is from its upstream are shown; the pull request
  of a branch (`graph.pull-request-badge`), the double click on an entry (`branch.open`) and dragging a branch onto the
  timeline (`drag.drop`) are not built, since those cards come later.
- **Q73** — `refs.favorite`: **Add to favorites** is in the menus of the branch rail only; the labels of the timeline
  have no menu yet, so the entry point on them, and **Add `origin/feature` to favorites** on a label shared with its
  upstream, wait for the menu of a label. Which card brings that menu?
- **Q74** — `filter.kinds`: **Chosen in the filter**, on the three entries greyed out while some references are
  ticked, is drawn where a menu entry shows its shortcut, since menu entries have no tooltip. Is that enough, or should
  menu entries get tooltips?
- **Q75** — The functions of two cards differ from their cards: `filter.label` takes `Option<&BranchesShown>` (none
  is everything, as in every other function of the filter), and `filter.log-arguments` takes the commit checked out as
  `Option<&CommitId>`, the type of a hash in `model`. Should the cards be changed?
- **Q76** — Narrowing the timeline reads the first page of the history of the branches shown, and only that: the state
  of the repository stays as it was last read, and the rows read are dimmed meanwhile. A narrowing while the
  repository is being read starts that read again with the branches shown. With some references ticked the stashes
  are not listed (the read of `graph.read-commits` lists them only when nothing is ticked); with a preset they are. Is
  that the reading of `graph.stashes` for a narrowed timeline?
- **Q77** — `graph.labels`: a commit with more labels than its row has room for drew the last ones squeezed past the
  end of the row, over the hash. A label with less room than its own height is now left out. Should a wide row count
  the labels left out, as the narrow layout does (`+3`)?
- **Q78** — `refs.scope-line`: the line has the filter icon, what the timeline is narrowed to, the eye button and
  **Show all**; in a rail of 210 px the icon is left out when the words would not fit beside it. Is the eye the
  button the card means ("its button lists all the references instead"), with the tooltip **List every branch, the
  others dimmed** and **List only the branches the timeline shows**?
- **Q79** — `search.box`: the box is a row of its own at the top of the timeline, as its card says, and the box in the
  middle of the header is Quick search (`Ctrl+K`), which opens the picker of the toolkit with what was typed in it.
  The picker gained `query`, what its box holds when it opens. The button of the branch filter stays in the header
  (Q67), though the card of `filter.picker` puts it before this box. Is the header box Quick search's alone, as D17
  draws it, and should the filter's button move beside the search box?
- **Q80** — Quick search: no card describes it, so it lists the commands whose cards name it among their entry points,
  in the words of those cards, then the branches, remote branches and tags, then at most 2,000 commits loaded. The
  commands whose features are not built yet are listed with **Not yet** and do nothing; files are left out until the
  File page (M7). Should Quick search have a card, and which entries, in which order?
- **Q81** — `search.list-mode`: whether the funnel is pressed is kept under the key `searchAsList` of the state file,
  written only while it is pressed. Like Q64 and Q69, where should the key be written down?
- **Q82** — `search.box`: the tooltip of each mode is on the list button, for the mode chosen; the entries of a menu
  of the toolkit have no tooltips (as in Q74). Should menu entries get them, or is the tooltip of the button enough?
- **Q83** — `search.go-to-hash` and `graph.show-in-graph`: a commit that the timeline does not list takes away, one
  at a time, what narrows it: a search shown as a list or the history of another commit alone, then the branches shown
  (`filter.show-all`); a commit that is still not listed, being on no branch or tag, is shown with its history alone,
  `--date-order <hash>` in place of the branches shown, under the bar `Only the history of <short hash> · on no branch
  or tag`, until **Show all commits**. The history alone is not kept between runs. The bar of a search shown as a
  list, or of a commit alone, is the bar of `filter.bar`, drawn by `views::search::list_mode_view` (the function of
  `search.list-mode`) with the words of `filter.bar`; while one of them is there, the bar of the branches shown is not
  drawn, and the branches are said after `· in`. Is that the order meant, and is a commit made since then on no branch
  counted as one "lost to a reset"?
- **Q84** — `search.go-to-commit`, line 3: the history of a file is narrowed by `history.` (M7), so the card stays
  **Specified** (built since, with the history of a file: Q285). The dialog of the window checks each value with `search.read-revision` as it is typed and goes to the
  commit itself, as the operation `features::search::go_to_commit` does through the contract: the contract gained
  `Query::Revision`, `Answer::Commit` and `FollowUp::SelectCommit` for it, and `Validation::Anything` stands for the
  check made while typing. Should the window run the operation through the engine once operations run there (M4)?
- **Q85** — `search.go-to-hash`: "no loaded commit matches it" is read as no loaded commit's hash starting with the
  text; a loaded commit whose message holds the text does not hide `Enter ↵`. Is that the reading?
- **Q86** — `search.history`, line 3: what a search of the whole history found is asked again whenever a read of the
  repository, or the narrowing of the timeline to other branches, changes the rows; loading more pages does not ask
  again, since the search already covers the whole history shown. Is that enough, or should a change of
  `graph.firstParent` ask again too?
- **Q87** — `search.list-mode`: the funnel is drawn with the filter icon of the branch filter (`Icon::Filter`, three
  lines that get shorter), rather than an icon of its own, so that the window has one icon for "only some commits".
  Is one icon the reading?
- **Q88** — `app` now uses `text`: the store shapes the message of a commit once, when its details are read, with
  `text::details::message_title` (which unwraps it, `details.message-unwrap`), rather than the views shaping it at
  every frame. The edge is in the picture of `02-architecture.md` (D15), but it is new. Is the store the place, or
  should `views` call `text` while it draws?
- **Q89** — What opens a later page is shown and cannot be used yet, with the tooltip **Not yet: the Diff page and
  the history of a file come later**: a click on a file of the inspector or of the page of a commit, **Open all
  changes in one Diff page**, **Show the history of this file**, **Compare with…** in the context menu of a file and
  of the header of a diff (`details.compare-file-with`), **Open in the Diff page**, **Open it in the Diff page** and
  the button at the end of the header of a diff. Is that the reading, as for Q57?
- **Q90** — `commit-page.open` is `features::commit_page::open(context, answers) -> Outcome`, as its card says, and
  is in `features::OPERATIONS`: on a commit it opens its page at once; with no commit, as from Quick search, it asks
  **Open commit**, reads the commit with `Query::Revision` and refuses a name git does not know. Its plan has no step
  and says what follows with `FollowUp::OpenCommitPage`, which the contract gains for it. The window does not run it
  through the engine yet: like `search.go-to-commit`, the store of `app` (`app::store`) opens the page itself, and
  **Open Commit as a Page…** of Quick search opens the box of **Go to commit** titled **Open commit**, with the prompt
  and the refusal of the card and **Open as a page** for its button. What is typed is read by `search.read-revision`,
  as **Go to commit** does, rather than `compare.resolve-revision`, which comes with the comparison page. Is one box for
  both right, and should the store run both through the engine once it shows questions?
- **Q91** — The lines of a diff are in the colors of their kind (added, removed, context) and in the font of code,
  but not in the colors of the code: no tokenizer is used yet. Which library, or a highlighter of
  Gitardo's own, and from which milestone?
- **Q92** — The icons of the inspector and of the page come from the icons there are: the eye of a file
  (**Show its changes in this page**) is an arrow down, the list layout a minus, the tree a folder, and **Open as a
  page, with its changes** the dot of a commit. Should the set of icons gain an eye and a list?
- **Q93** — How the files are laid out is kept between runs in `state.json` under `fileLayouts`, as
  `{"inspector": "list" | "tree", "page": "list" | "tree"}`, written only once one differs from a first start (the list
  in the inspector, the tree in the pages). Like Q64, the key is named nowhere else. Is one layout for every page
  right, as `commit-page.view` says, rather than one for each repository?
- **Q94** — A stash is a commit with two or three parents: the commit it was made on, its index and its untracked
  files. The inspector and the page show only the first as its **Parent**, and do not say **against the first parent**
  after its count, since the stash is not a merge to the user. Is that the reading of `details.stash`?
- **Q95** — The draft selected shows the files of the uncommitted changes, read as a commit, under the title
  **Uncommitted changes**, with no author, hash or parents, and without the boxes to tick and the buttons of
  `stash.push-file` and `changes.discard`, which come with them in M4. Its button to open a page is not there. Is that
  enough for now?
- **Q96** — What the cards left *Specified* in this slice wait on: `details.show` lines 6 and 7 (the Diff page; that
  the button is not there with one file is tested), `details.stash` line 3 (the Diff page), `details.compare-file-with`
  (the Diff page and `compare.side-choices`), `commit-page.view` lines 8 and 9 (their links are drawn and cannot be
  used until the Diff page; every line has its test), and `graph.view` line 4, whose double click on a commit opens its page but on the label of a branch must check it out
  (`branch.checkout`, M4). Should `commit-page.view` be *Built* on its tests, with the links disabled?
- **Q97** — `commit-page.open` is offered on a stash, so a double click and `Enter` on the row of a stash in the
  timeline now open its page too, where `graph.view` says "a commit". Is that the reading?
- **Q98** — **Show in the timeline** goes to the commit as `graph.show-in-graph` does, through the same code as a
  step of a search and **Go to commit**: the history is loaded up to it, what narrows the timeline is taken away when
  it leaves the commit out, and a commit no branch or tag reaches (a stash dropped since the page opened, a commit lost
  to a reset) is shown with its history alone, under the bar with **Show all commits**. Is that right for a dropped
  stash too, or should the page say that it is no longer in the repository?

From slice 6 of milestone M3, what runs, the Command log, the reads of changes and the settings page, each built with
the reading given until it is answered:

- **Q99** — `activity.describe-task`: the words of a task are made in `model` (`model::activity`), as the card's
  function says, like the words of Q10. Its tests are in `views`, since a pure crate may not read the time, even in
  its tests. Is `model` the place of these words?
- **Q100** — `activity.what-is-running`: the drawer is a card over the bottom of what is under the header, as the
  gallery draws it. **What is running** comes first, and **Command log** beside it once **Show the commands Gitardo
  runs** is clicked; **Hide the commands** puts the log away; `Escape` closes the drawer. The **Tasks** column of the
  gallery (the tasks of a new worktree) is left out until `worktree.create`. Under what runs, the drawer lists what
  ran in the last 30 seconds, at most five, with a check and `Took 2 s`, which no card says. The words chosen are "No
  command has run yet", "12 older lines were dropped", "Took 2 s" and "Hide the commands". Are these the drawer and the
  words?
- **Q101** — `log.record`: no plan runs in the window yet. At `debug` its Command log has one line for each read of
  the repository, `read <folder>: the state and 2 pages of commits (12 ms)`, not one for each git command the read
  runs, and what git said when a read failed. Should each command of a read be logged? Line 4 (no token or key in the
  log of a request to GitHub or to the AI provider) waits for those requests (M9), so the card stays **Specified**.
- **Q102** — `log.show`: the time of each line is said in UTC, as the dates of the timeline are (Q58).
- **Q103** — `repo.watch-changes`: only Windows is watched (`ReadDirectoryChangesW`, in `platform`); on Linux and
  macOS `Watcher::new` says the system is not supported, and only **Refresh** reads again. A change the system reports
  for a folder, the time it was written, is left out: the files created or deleted in it are reported on their own.
  Without that rule, `refs/heads` and `refs/remotes` were reported a moment after a read, which asked for another
  read. Is leaving the folders out right, and which library or calls watch on Linux and macOS?
- **Q104** — `repo.schedule-reads`: **Refresh** while a read runs is noted and followed by one more read, as the card
  says. With no read running, **Refresh** still looks for the repositories of the workspace again before reading, as
  in slice 1. A change of a setting under `conflicts`, `pull`, `worktrees`, `branches` or `graph` asks for a read at
  once, not after 400 ms, since the watcher of the settings files says no moment. The next pages of the timeline
  (`graph.load-more`), the first page of the branches shown (Q76), a search of the whole history and the reads of the
  inspector and of the page of a commit are read outside the schedule too. A narrowing while a read of the repository
  runs starts that read again with the branches shown, and the schedule counts it as the read running, with the cause
  **Filter**. The schedule says when the bar along the top of the commits stops, but the timeline keeps its own bar,
  which the narrowing and the next pages use too. Are these readings right?
- **Q105** — `repo.read-state`, `readOnStartup`: when the window opens, the setting is taken from the user's file only,
  because the repository's file is not known until the repositories are found, and finding them runs git. With it off,
  the window names the workspace by its first folder, and **Read the repository**, **Refresh** or **Check again** look
  for the repositories and read the one shown. Should a repository remembered for the workspace have its own file read
  first?
- **Q106** — `settings.edit`: the page changes switches and choices, and shows numbers, strings and lists without
  changing them, until an input box or the File page (M6) does. While **Repository settings** is chosen, a setting the
  repository's file may not set cannot be changed, with the tooltip "Only the user settings can set this". The words
  chosen are "Write changes in", "Default", "From user settings", and for a value not taken "User settings: not a
  number. The default is used." Line 2 (**Edit in settings.json** opens the file in a File page) waits for the File
  page (M6): the button is shown disabled with the tooltip "Not yet", and the card stays **Specified**. (Built since:
  the button runs `worktree-setup.edit-settings-file`, Q290.)
- **Q107** — `settings.theme`: **Theme…** in the **…** menu opens a picker of the five themes. The theme picked is
  written in the user's file by the store (Q44 is still open), and the window takes it when the watcher reads the file
  again. The picker shows no theme as the user moves through the list, which the card asks. Should it, and should the
  theme be written only when the picker closes? The card stays **Specified** (Q44). (Built since, Q292; moving through the list
  still shows no theme.)
- **Q108** — Cards of this slice left **Specified**: `repo.open-folder`, `repo.open-recent` and `repo.select` (Q43);
  `settings.theme` (Q44, Q107); `settings.edit` (Q106); `log.record` (Q101). `repo.read-repositories` is **Built** on
  the reading of Q19, and `welcome.page` on Quick search (slice 4) and the page of a commit (slice 5): the page of a
  commit opened in any way ticks **Open a commit, compare two branches**. Its buttons **Show the commits**, **Open a
  commit…** and **Compare…** stay disabled, as the rest of the steps but the first: should **Show the commits** narrow
  the timeline to the branch checked out and **Open a commit…** open the box of **Open commit** now? **Show Command
  Log** and **Open Settings** in Quick search now run. No key was added to `state.json`.
- **Q109** — `graph.view` counts the labels past three only in the narrow layout. A row of the wide layout with many
  labels shrank its message to `…`, so now its message keeps half of the first line, or all of it when shorter, and the
  labels take the rest: as many named as fit, then the count of the others, `+2`, with their names in its tooltip, as
  in the narrow layout. Should the card say so, and is half the right share?
- **Q110** — Operations run from the window (M4, slice 1). The engine runs each on a thread of the operations of the
  window, one at a time, with one engine for each repository kept for its undo journal; a question or a plan to
  confirm is sent to the window and the thread waits for the answer. Choices made without a card: `preview.confirm`
  is the dialog of the window (`views::feature::confirm_view`), since the engine already decides when to ask
  (`engine::needs_confirmation`), so its card is now a View; `Enter` does not press the button of a dialog that cannot
  be undone (the toolkit's `DialogRole::Danger`), as the card says **Run** is the default only when the plan is not
  destructive; the button of a question of text or of a pick says its title, **Create branch**; once an operation ran,
  the bar over the timeline says what the plan's **Say** says, or `<title>: done.`, with **Undo** unless Undo cannot
  take it back or it was Undo itself; a step that failed says `` `<the step>` failed: <what git said> ``. **Sync** and
  the button of its menu are one control; **Stash** in **…**, and **Sync**, **Pull** and **Push**, are disabled until
  their operations are built. Are these right?
- **Q111** — Branches and tags (M4). `branch.checkout`, `branch.checkout-remote`, `branch.checkout-detached` and
  `tag.checkout` read whether `HEAD` or the revision checked out has a `.gitmodules`, and with
  `submodules.updateOnCheckout` on add `git submodule update --init --recursive` to their plan. This stands in for
  `submodule.update-on-checkout` (M8), which has the Confirm when the update would leave commits behind: should the
  checkouts call it once it is built, and is a plain step right until then?
- **Q112** — `branch.format-name` fills `${date}` in UTC: the context of an operation has no offset of the local time
  yet. `branch.name-from-format` needs a regular expression for `pattern`, the values given last kept between runs and
  a read of the branches that contain a commit, so it is not built, nor line 6 of `branch.create` (the pick between
  **Use the format** and **Type a branch name**); both cards stay **Specified**. Which crate may keep the values given
  last, and is `${date}` in UTC acceptable until then?
- **Q113** — `tag.push` pushes to `origin`, or to the first remote without one, through a function of its own until
  `remote.default` is built by the slice of the remotes; then it calls that.
- **Q114** — `branch.clean-up` runs `git worktree prune`, then `git worktree remove [--force] <path>`, then
  `git branch -d` and `git branch -D`; it leaves out the steps that unlink the folders linked into a worktree on Windows
  and remove the folders left empty, which come with the worktrees (M7). Its pick says of each branch, joined with
  commas, "merged into `<branch>`", "upstream is gone, not merged", "with its worktree `<folder>`", "`<n>` files not
  committed" and "with its missing worktree"; its title is "Delete `<n>` branches and `<m>` worktrees". Are the words
  right?
- **Q115** — `branch.delete` decides between `-d` and `-D` by reading whether the branch is in its upstream, or in
  `HEAD` without one or when it is gone; when `git branch -d` still fails, git's words are shown and nothing offers
  `-D` after. Should it?
- **Q116** — `branch.checkout-remote` asks "`<name>` has `<n>` commits that `<remote>` has not, which has `<m>` commits
  of its own", with **Check out `<name>` and rebase it onto `<remote>`** and **Check out `<name>` as it is**. On the
  branch checked out, level with its remote branch, nothing runs and it says "`<name>` is checked out already, with
  everything `<remote>` has." An operation started on a reference that changed since its menu was drawn refuses with
  words of its own: "There is no branch `<name>`.", "`<name>` is checked out already.", "`<name>` is checked out in
  the worktree `<folder>`.", "The commit of `<tag>` is checked out already.". Are the words right?
- **Q117** — The menus. A branch, a remote branch and a tag have the same operations in the branch rail and on their
  label in the timeline; the menu of a label has them, then those of its commit (**Create branch here…**, **Create tag
  here…**, **Check out commit (detached)** unless it is checked out), then the fold of a merge. **Open in worktree**,
  the entries of a worktree and **Delete** of a remote branch are shown greyed out until the worktrees (M7) and the
  remotes are built. A double click on a label does what `branch.open` says and never opens the page of the commit,
  also on the branch checked out, where it does nothing; `Enter` while the pointer rests on a label does the same, since
  the list does not tell the two apart. In the branch rail the first click of a double click narrows the timeline, as a
  click does, before the double click checks the branch out. Is that right?
- **Q118** — Cards of this slice left **Specified**: `branch.create` and `branch.name-from-format` (Q112);
  `branch.pane`, whose top with the branch checked out and **Create branch**, and the **…** of the Worktrees list, are
  not built; `undo.last`, whose lines about a stash, a cherry-pick, a squash merge and conflicts wait for those areas.
  (`undo.last` is built since: Q293.)
- **Q119** — The operations on the files of the Changes page (`changes.stage`, `changes.unstage`, `changes.discard`)
  are given their file as a new kind of target, `Target::File(path)`, and the header of the page as `Target::Changes`,
  which is how `changes.discard-all` tells the header (the files of the list, the conflicts left alone) from the draft
  (the whole working tree); `gitardo-cli` takes them as `--target file:<path>` and `--target changes:list`. Words the
  cards do not give: an operation on one file given none says "Choose a file of the Changes page.";
  `changes.stage-all` and `changes.unstage-all` with nothing to do say "There is nothing to stage." and "There is
  nothing to unstage."; the refusal of `changes.discard-all` from the draft names the operation `merge`, `rebase`,
  `cherry-pick`, `revert` or `patch`. Undo never offers to take these back: their plans say Undo cannot, with what
  does ("Unstaging it takes it back."). With `commandPreview` `off`, the header's **Discard all changes** names in
  `git restore --source=HEAD --staged --worktree` every tracked file of the list and leaves the untracked files that
  are not staged to `git clean -f`, since `git restore` refuses a path git does not know. Are these right?
- **Q120** — `identity.switch`: each profile is one choice, `Name <email>`, with **In use** under the one that matches
  the identity used now; the identity used now is said under the title of the pick (**Now: `Name <email>`**), since a
  pick has no placeholder. A name or an email left empty is refused with "A name and an email are both needed:
  nothing was changed.", as an operation cannot end with nothing. **Edit the list of identities…** is not in the pick
  yet: the settings page cannot be opened at a key, and an operation has no follow-up that opens a page. The plan,
  when `commandPreview` shows it, says the commands but not "This is saved in the configuration of this repository
  only.", since the dialog says a reason only for a plan that is `Confirm` or `Destructive`. `commit.amend` before the
  first commit says "There is no commit to amend yet." Should the cards say so?
- **Q121** — The Changes page (`changes.pane`) and the draft. The message box is one line for now: the toolkit has no
  input box of several lines, and a message pasted with blank lines keeps them. The draft shows the first line of the
  message, or **Describe the next commit**, but it is typed in the Changes page: **Review** opens the page with the
  keyboard in the message box, as **Show changes** does, and **Commit** of the draft is the one of the page, so it
  reads **Amend** while **Amend last commit** is ticked there. The message is kept for each repository in `state.json`
  under `commitMessages` (`[{"folder", "message"}]`, written when the window closes, forgotten once committed) and the
  layout of the list under `fileLayouts.changes`, `list` to start with. The buttons of the files and of the header are
  icons with their names as tooltips; those whose operations come with other areas are shown disabled: **Open file**,
  **Open changes** and **Open all changes in one Diff page** (`diff.page`, `file-view.page`), the stashes
  (`stash.push`, `stash.push-staged`, `stash.push-file`), **Save** and **Save all** (`changes.save`), and the
  buttons of a file in conflict (`conflicts.*`); a click on a file in conflict opens nothing yet (`merge-view.page`).
  The sparkle button is disabled until the AI provider (M9, `commit.draft-message`). **Switch identity…** is put after
  **Undo** in **…**, with the operations. Are these right?
- **Q122** — Cards of the area left **Specified**: `changes.pane` (a click on a file in conflict opens the Merge page,
  and **Save all** appears with a file not saved: both need pages and editors of other milestones); `changes.unsaved`
  and `changes.save` (Gitardo has no editor yet, so no file is ever not saved); `changes.open` (the Diff and File
  pages); `changes.discard-all` (its line on the files only an editor has changed waits for `changes.unsaved`);
  `commit.create` (git's prepared message, `SQUASH_MSG` or the message of a commit being split, is not read yet:
  should `repo.read-state` read it, or the commit box when it is empty?); `commit.draft-message` (the AI provider,
  M9). `preview.confirm` has its line on staging a file tested, and stays Specified for its first line, which is not
  of this area. (Both built since: the empty box takes `SQUASH_MSG` after the operation that leaves it, and the
  first line of `preview.confirm` is tested from the window; Q289.)
- **Q123** — `stash.push-file` on a rename that is staged: `git stash push -- <old> <new>` fails, as the old name is no
  longer in the index (`pathspec ... did not match`). The plan first runs `git reset --quiet -- <old name>`, then
  stashes both names; the card says so now. Popping the stash brings both names back, but the rename is no longer
  staged. Is that right, or should the plan stash with `--staged` as well?
- **Q124** — `sync.pull-with` asks its way as a pick, with the key `way` and the choices `plain`, `rebase`,
  `autostash` and `rebase-autostash` (`gitardo-cli sync.pull-with way=rebase`); the entries of the menu of **Sync**
  and of Quick search give the answer before it asks. The pick is titled **Pull** and marks the default way of the
  settings **default**.
- **Q125** — `sync.sync` and `stash.apply` when the pull or the stash stops on a conflict: the conflicts banner is the
  card of `conflicts.`, not built yet. The tests check what it reads instead: a rebase stopped with the files in
  conflict, nothing pushed, the stash kept.
- **Q126** — Cards of M4 left **Specified**: `remote.manage` (typing `github` in its pick needs a pick that filters by
  the URL too, and its last line needs `github.`), `remote.add` (**Load pull requests from GitHub** needs `github.`),
  and `stash.pane` (the Stashes list as its own place is not built; built since, see Q147).
- **Q127** — A refusal of `sync.fetch`, `sync.pull`, `sync.push` and `sync.sync` in a repository with no remote offers
  **Add remote…** (`remote.add`); the command line prints the offer after the reason. The forced pushes and sync share
  the refusals of `sync.push`; sync also refuses, without running anything, when the pull would rebase over changes
  that `pull.autostash` off does not set aside.
- **Q128** — The window (M4): the menu of **Sync** lists **Fetch**; **Pull** with `↓N` when there is something to pull
  and its command in the tooltip, then the four ways, the one **Pull** takes marked **default** on the right; **Push**
  with `↑N`, **Push (force with lease)** and **Push (force)**. The way `git pull` alone is **Pull (no options)** in the
  menu too, not **Pull**, so that two entries do not have the same words. A way chosen gives `sync.pull-with` its answer
  and nothing is asked. Not done here: the ways to pull and the forced pushes in Quick search (they are not among its
  commands yet); **Add remote…** on a refusal, which the window says without the button; **Stash changes…** in the
  menu of the draft, left to the slice of the changes; **Show Stashes** after a pull that left its autostash, which
  waits for `stash.pane` (built since, with `stash.autostash-left`: see Q152). So `stash.autostash-left` and `graph.toolbar` (its narrow window line has no test yet) stay
  **Specified**, and so does `undo.last`, whose other lines belong to other slices. (`graph.toolbar` is built since:
  Q286.)
- **Q129** — `tag.push` now asks `model::remote::default` for its remote (Q113), and the menu of the draft runs
  **Stash changes…** and **Stash staged changes…** (`stash.push`, `stash.push-staged`).
- **Q130** — `diff.line-diff` returns `Result<Vec<Change>, TooComplex>` and takes, beside the two texts, a function
  that says whether to go on, which the worker reads the clock and its cancel token in, since `text` does no I/O; its
  card now says so. It is the O(ND) algorithm of Myers (1986) with the linear-space search of the middle snake of the
  same paper (section 4b), on lines numbered once, after the lines common at the start and the end and the lines found
  on one side only are taken out. The result is minimal on the lines searched, but the middle snake searches from both
  ends, not "from the start of the texts" as the card says: two diffs of the same size may differ in which equal lines
  they pair. Does `conflicts.resolve-by-rules`, which runs it on both texts reversed, need the forward search alone?
- **Q131** — `diff.align` is `model::diff::align`, but `model` and `text` do not use each other: the word marks of
  each pair of lines are given to it as a function, which the worker fills with `text::diff::word_diff`. Is that the
  reading of the edges, or should `model` use `text`?
- **Q132** — `diff.scroll-together` and `diff.align` disagree: with filler rows keeping the two sides level, every row
  is as tall on both sides, so the two sides of a page are one list, scrolled as one, and the mapping is the identity.
  `model::diff::scroll_together` is built and tested on anchors that are not level, as for a side that has no filler
  rows, but the page does not call it. Should the card say the two sides of the Diff page are one list, and keep the
  mapping for the Merge page or the review of the conflicts in **Columns**?
- **Q133** — The Diff page refuses a binary file or one with too many differences with the notice of the window (the
  bar over the timeline), and asks before a very large file with a dialog of the window, **Continue** and **Cancel**.
  A page of one file opens only once its file is read, so that nothing opens when it refuses; a page of several files
  opens at once and says *This file looks binary.* or *This file has too many differences to display.* under the header
  of such a file, and a very large file in it is read without asking. `F7` going on to another file reads it without
  asking either. Are these right?
- **Q134** — The words chosen without a card: **No changes.** under the header of a file with no change, **Git could
  not read this file.**, **Loading…**, the tooltip **Staged** on a change staged, and **Lines of the diff** for the
  screen reader. The band of a changed change in the gutter is in the color of a modified file of the theme, amber in
  the dark and light themes, where the card says blue: the themes have no blue for it. Which color should it be?
- **Q135** — Where the page is opened from, and between which versions: a file of the inspector or of the page of a
  commit, between the first parent of the commit (or **Empty** for a root commit) and the commit; a file of the draft in
  the inspector, between `HEAD` and the working tree; an untracked file of a stash, between **Empty** and the third
  parent of the stash, named by the stash's short hash. **Open all changes in one Diff page** and **Open in the Diff
  page** are titled as the page of the commit is, its short hash and subject. Q96 is answered: the links of
  `details.show` lines 6 and 7, `details.stash` line 3 and `commit-page.view` lines 8 and 9 open the Diff page, and the
  three cards are **Built**.
- **Q136** — What the Diff page does not have yet, though `diff.page` is **Built** on its acceptance lines: the colors
  of the code (Q91, `file-view.highlight`), editing the working tree side (`diff.edit`: the text editor of `editor` is
  not written yet), the unsaved text of a File page as the working tree (no File page yet), the title buttons of each
  file of a page of several files, and the buttons of the gutter (`diff.stage-change`, `diff.unstage-change`,
  `diff.revert-change`, M5). `diff.resize-sides` stays **Specified** for its line 4 (a **+** in the gutter stages its
  change), the rest of its lines tested. `diff.open-file` and `diff.open-at-line` stay **Specified**: they open the
  File page (`file-view.page`, M6). `details.compare-file-with` stays **Specified**: it needs `compare.side-choices`
  and `compare.resolve-revision`, which come with the comparison. `diff.staged-changes` is **Built** on a change staged
  with `git add` of a version that has it, since `diff.stage-change` comes in M5. Is that enough for now?
- **Q137** — `diff.collapseUnchanged` is read from the user's settings file only, as the window reads it when it
  opens; the fold button of a page switches that page alone, and a page keeps the folds clicked open until it is
  switched. `F7` landing in a fold unfolds nothing yet, since folds keep three lines next to each change and a change is
  never in a fold. The width of the left side is kept with the page and for the next page while the window is open, not
  in `state.json`. Are these right?
- **Q138** — `changes.open` is built, and **Open changes** and a click on a file of the Changes page with
  `changes.openOnClick` set to `diff` open the Diff page. What it decides on the other pages waits for them: **Open
  file** and a click with `file` (the File page, M6) do nothing yet, nor does a click on a file in conflict (the Merge
  page); **Compare with the saved file** waits for an editor. **Open all changes in one Diff page** on the Changes page
  stays disabled: a Diff page has one pair of versions for all its files, while each file of the Changes page has its
  own (the index against the file on disk, or the last commit against the index). Should a Diff page take a pair of
  versions for each file, or should the button open the last commit against the file on disk for every file?
- **Q139** — `github.detect-remote` is built as a derivation ahead of M9. Its last line, the badges going when the
  remote on GitHub is renamed away from `origin`, is tested on what it decides: the result becomes nothing. The badges
  come with `graph.pull-request-badge`, whose tests will check that they follow it. Is that enough to call it built?
- **Q140** — A change of a Diff page reaches its operations as `Target::DiffChange`, a `model::diff::DiffChange` with
  its path, the two versions (`DiffSide`), its lines on each side and their text as the page showed them; the
  operations read the file again with a new query, `Query::FileVersions` (the file in `HEAD` or the commit compared
  with, in the index and on disk, answered by `diff.read-sides`), and refuse with *The file changed since the diff was
  shown. Try again.* when either side no longer has those lines there. An edit elsewhere in the file is no refusal.
  Is that the check the cards mean?
- **Q141** — `features` now uses `text` (an edge the architecture draws), for `text::diff::change_patch`. The patch is
  computed with no time limit, since an operation reads no clock. The last line of a text with no line break is told
  apart from the same line with one, so that a line added after it also changes it and its patch carries
  `\ No newline at end of file`. A path with a quote or a control character is written in double quotes, as git does.
  Are these right?
- **Q142** — The detail of the plan of `diff.stage-change`, *The patch on standard input changes this part of
  \<file\> in the index:* with the first `@@` line, is not shown: a `Plan` has no field for it, and the preview shows
  the patch under its command already. Should `Plan` get a detail, or should the card drop it?
- **Q143** — Words chosen without a card: *This change is staged already.* and *Nothing of this change is staged.*,
  now on the cards; *Choose a change of a Diff page.*, *Choose the file of a Diff page.*, *Only a change of the working
  tree against HEAD or the index can be staged.*, *Only a change of the index or the working tree against HEAD can be
  unstaged.* and *Only a change of the working tree can be reverted.*, which the window never shows since it offers
  the buttons only where they apply; the titles **Stage change in \<file\>**, **Unstage change in \<file\>**, **Revert
  change in \<file\>**, **Stage \<file\>**, **Unstage \<file\>** and **Discard the changes of \<file\>**. Are they
  right?
- **Q144** — The buttons of the gutter are drawn on the first row of the band of their change, side by side, 13
  pixels each since the gutter is as wide as a control, clear of the grip of the line between the sides: **+** or
  **−**, then **⟲** (the icon **Refresh**). The **−** of a change of the working tree staged already is named by its
  tooltip, **Staged — unstage this change**. The title buttons **Discard changes** (×), **Stage file** (+) and
  **Unstage file** (−) are icons beside the fold button of the bar, on a page of one file only: a page of several
  files has no title buttons for each file yet (Q136). Should the gutter be wider, or the buttons show only on hover?
- **Q145** — `diff.revert-change` stays **Specified**: its line 3 (`Ctrl+Z` brings the change back, unsaved) needs the
  editor of the working tree side (`diff.edit`), which is not written. Until then it writes the file at once with
  `write <file>`, its lines put back in the line endings of the file, the end of the file as the left side has it when
  the change ends both, and Undo says it does not take it back. Its lines 1 and 2 are tested. Is that enough for now?
- **Q146** — A Diff page of one file closes when a read finds the file on neither side, as after **Discard changes**
  of an untracked file; the page shown before it, or the timeline, shows in its place. This holds for any way the file
  goes, an untracked file deleted by another program included. Is that right?
- **Q147** — `stash.pane` is `views::refs::stashes_view`, which draws one row of the Stashes list (its title, a stash,
  a line of its files, or the words of the list with no stash), not `views::stash::pane` over a pane of its own: the
  list is rows of the branch rail, so that the filter box, **Show all `<n>`…** and drawing only the rows in sight work
  for it as for the other lists (Q126). A stash's row is drawn by the rail's entry (its click, its menu, its tooltip)
  with the arrow, the message, the age and the buttons added by the list. The card now names that function. Is that
  right, or should the list become a pane with a scroll of its own?
- **Q148** — The buttons of the Stashes list: **Stash all changes…** on its title is a **+**, shown under the pointer
  as the **…** of the other titles, and always while the list is open with no stash, so that "the button above" is
  there to see; **Apply**, **Pop** and **Drop…** on a row are a check, an arrow up and a cross, shown under the pointer
  in place of the age of the stash, as the rail is 210 pixels wide. Should they be other icons, or always shown?
- **Q149** — Words chosen without a card for the Stashes list: **Show the files of the stash** and **Hide the files
  of the stash** on the arrow, **Git could not read this stash.** under a stash whose files git did not give (or that
  is gone), the tooltip **Untracked: it was not in the commit the stash was made on** on an untracked file, and the full
  date of a stash in UTC under `stash@{N}: <message>` in its tooltip. Its menu keeps **Show in the timeline** above
  the four entries of the card. Are these right?
- **Q150** — The files of a stash unfolded are read with `details.read-commit` on a worker, kept by the commit of the
  stash until a read of the repository no longer lists it, and read again when unfolded after git could not read them.
  Folding a stash keeps what was read.
- **Q151** — **Show Stashes** opens the Stashes list, empties the filter box of the rail, and shows the timeline with
  the rail when it was put away; it does not scroll the rail to the list, as a scroll area of `ui` cannot be moved by
  its view yet. With many branches the list may be below what is in sight. Should `ui` let a view bring a part of a
  scroll area into sight?
- **Q152** — `stash.autostash-left` in the window: once the repository is read again after a pull with `--autostash`
  (`FollowUp::CheckAutostash`), the warning of the card replaces what the pull said, with a warning icon and **Show
  Stashes** beside it. The stashes before the pull are those of the last read before it ended. The line of the card on
  the conflicts banner cannot be tested until `conflicts.banner` (M6): the tests check the files left in conflict
  (`UU a.txt`) and the stash named `autostash` first in the list. Is that enough to call it **Built**?
- **Q153** — The commit operations of M5 are built: `merge.into-current`, `merge.choose-way`, `merge.undo-squash`,
  `cherry-pick.commit`, `cherry-pick.skip-empty`, `revert.commit`, `reset.to-commit` and `selection.select` are
  **Built**. A stop on conflicts is tested as the M4 sync slice did (Q125): the operation fails, and the repository is
  left as git leaves it, since the conflicts banner comes in M6. Is that enough until then?
- **Q154** — A plan whose danger is None shows no reason, so *No conflicts expected.* (`merge.into-current`,
  `cherry-pick.commit`) and *In this order:* with the commits (`selection.cherry-pick`) are not said: the dialog says a
  reason only for Confirm and Destructive. Should a plan carry a note the dialog shows whatever its danger?
- **Q155** — A choice of a pick has a description and no detail, so each way of `merge.choose-way` says *`<command>` ·
  `<what it does>`* as its description; the card now says so. A squash merge always asks first, with its note, also
  when no conflict is predicted. **Show changes** is not in the message after a squash merge: no operation opens the
  Changes page yet. Are these right?
- **Q156** — The message git prepares after a squash merge is read from `SQUASH_MSG` in the git folder by the thread of
  the operations, once the plan ran, and put in the commit box when its message is empty or only spaces. Right?
- **Q157** — `merge.undo-squash` takes back its entry of the journal (`Undo::TakesBack`), so that an Undo after it
  does not find the squash merge again; the card says its Undo is none, which is still true for the user. Right?
- **Q158** — When a cherry-pick or a revert fails, the engine runs its follow-up `cherry-pick.skip-empty` (a new
  `FollowUp::Recover`); when that refuses, because nothing is stopped on an empty commit, the original failure is the
  one shown. The card says it never refuses: it refuses inside the engine, and the user never sees it. A squash merge
  or a series of cherry-picks that stops keeps its entry of the journal, so that Undo still takes it back whole. Right?
- **Q159** — `message.edit` asks for the message with the question dialog of the window, not in a box in the
  inspector, which is not built; and it reads no bisect, since `repo.read-state` does not say whether one is under way.
  It stays **Specified** for its lines 4 (`Escape` in the box) and 5 (a bisect). For an older commit, the interactive
  rebase writes its files in `gitardo-rebase-<time>` inside the git folder, not in the temporary folder of the system,
  since `features` reads no environment; that plan is the one `rebase.interactive` will have, and the two should be
  one when the rebase slice is merged. Right? (Lines 4 and 5 are built since, with the question dialog: Q289.)
- **Q160** — **Edit message…** is in the menu of every commit while no operation is under way, not only where
  `rebase.find-line-before-head` gives a line: the menu does not read git, and the operation refuses a commit off the
  line with the card's words. **Merge into `<branch>`…** has no hint *choose how*: an item of a menu has a shortcut
  and a tooltip, no hint. Right?
- **Q161** — `Cmd`+click selects as `Ctrl`+click on macOS in the timeline only, where the selection reads the keys:
  the window does not yet map `Cmd` to `Ctrl` for every shortcut, as `ui::Modifiers::command` says it will. Should it?
- **Q162** — `selection.bar` and `selection.menu` are built since: **Squash into one** (`squash.commits`), **Copy as
  patch** and **Save as patch…** (`patch.copy`, `patch.save`), which leave the commits selected, and **Compare these
  two commits**, which runs `compare.with` on the older with the newer as its side already answered, so that the page
  opens with no question. `selection.cherry-pick` stays **Specified** for its line 5 (continued in Gitardo, M6). The
  bar and the menu empty the selection when their cherry-pick is chosen, before the dialog, not once it ran. Right?
  (Line 5 is built since: Q293.)
- **Q163** — The words chosen without a card: *Finish or abort the `<operation>` first.* for every operation of this
  slice; *Choose a commit first.*; *There is nothing to merge into before the first commit.*; *`<name>` is the commit
  checked out already.*; *There is no squash merge to undo.*; *Nothing is stopped on a commit that changes nothing.*;
  *There is nothing to cherry-pick onto before the first commit.*; *The message is unchanged.*; the titles *Merge
  `<name>` into `<current>`* with *(no fast-forward)*, *(fast-forward only)* or *(squash)*, *Cherry-pick `<short>`
  onto `<current>`*, *Revert `<short>`*, *Reset `<current>` to `<short>`*, *Skip `<short>`*, and *Cherry-pick N commits
  onto `<current>`*. Are they right?
- **Q164** — The files of an interactive rebase, the todo list and the new messages, are written in
  `gitardo-rebase` in the git directory of the worktree, not in a new folder of the system's temporary folder: the
  `exec` lines of a stopped rebase read them while it is stopped, maybe after the window was closed and opened again,
  and a folder of the repository is found again and deleted when the rebase ends, by any later plan. The plan says so
  with `FollowUp::DeleteWhenRebaseEnded`, which the engine runs after the plan, and after a plan that fails. Is that
  right?
- **Q165** — **Continue** of the banner of `rebase.edit-stop` is the operation `features::rebase::continue_edit`,
  registered under the identifier of its card, as `split.continue` is its own. `conflicts.continue-operation` (M6)
  should hand over to it, and to `split.continue`, while `rebase.read-stop` gives a stop. Is that how it should be?
- **Q166** — `split.continue` counts a file the commit split added among the files of it still changed, though it is
  untracked after `git reset --mixed HEAD~`: otherwise **Continue** would go on and leave that file out of the branch.
  Is that right?
- **Q167** — Several commits selected are a target of their own, `Target::Commits`, oldest or newest first as they
  were clicked; `squash.commits` runs on it, and `gitardo-cli` names it `commits:<hash>,<hash>…`. Since the oldest is
  not known before the line is read, the squash reads the line from the commit below each one it finds, until the line
  holds them all. Is that right?
- **Q168** — The reads before a rewrite are `git rev-list --parents -n 1`, `git merge-base --is-ancestor` and one
  `git log -z --topo-order` of the commits of `HEAD` that the parents of the commit lack, which gives their messages
  too, where `message.edit` names `git rev-list --topo-order --parents <hash>..HEAD` and `git rev-parse <hash>^`. They
  give the same line. Should `message.edit` read it the same way?
- **Q169** — `split.commit`, `squash.commits` and `squash.into-previous` say what the window does after them with
  `FollowUp::FillCommitMessage` (the message of the draft) and `FollowUp::SelectBeforeHead` (the commit as many before
  `HEAD`); `gitardo-cli` prints them. A rebase run from `gitardo-cli` and `gitardo` no longer opens an editor git was
  told of in `GIT_EDITOR` or `GIT_SEQUENCE_EDITOR`, which would wait for no one. Are these right?
- **Q170** — **Abort** of the banner of a stop is greyed out, its tooltip saying to run `git rebase --abort` for now,
  until `conflicts.abort-operation` (M6) is built. The banner shows the icon of a commit and the rows of the page the
  icon **…** as their grip, since the icons have no pencil and no grip yet. Should those icons be drawn now?
- **Q171** — `drag.drop` stays **Specified**: the rows of the timeline are a list whose own pointer handling selects,
  opens and shows the menu of a row, and a drag source over a row takes those clicks away; the list of the toolkit needs
  rows that can be dragged first, and the branch rail too. `rebase.onto` and `rebase.branch-onto` are **Built** on what
  their acceptance lines check of the operations: the run, and what `drag.list-drop-entries` offers; the gesture comes
  with `drag.drop`, which runs `rebase.branch-onto` with the preset `features::rebase::dropped(<branch>)`. Is that
  right?
- **Q172** — The entries of the menus offer nothing while a merge, rebase, cherry-pick, revert or patch is under way,
  but are still offered during a bisect: the state of the repository does not read a bisect yet. The fixup and the
  interactive rebase page look for the line to `HEAD` among the rows loaded only. Is that enough for now?
- **Q173** — **Squash into one** of the selection bar (`selection.bar`, built apart) is offered when
  `views::rebase::can_squash(repository, rows, selected)` says so, and runs `squash.commits` on
  `Target::Commits(selected)`. The interactive rebase page runs `rebase.interactive` on `Target::Head` with the rows
  under the answer `todo`, and **Continue** of the banner runs `rebase.edit-stop` or `split.continue` on `Target::Head`.
  Is that right?
- **Q174** — The bar of a selection keeps **N commits selected** whole and **Clear selection** always, then its other
  buttons in the order of the card, each that still fits: in a narrow timeline **Copy as patch** goes first, then
  **Cherry-pick onto …**, and **Squash into one** last. The menu of the selection still has every entry. Should the
  bar rather wrap, or show a **More** button?

From milestone M6, the rules that resolve conflicts with no choice (each built with the reading given, until the card
says otherwise):

- **Q175** — `conflicts.resolve-by-rules` is `text::conflicts::resolve_by_rules(input: &RulesInput) -> RuleResolutions`,
  not in `model` as its card said: it uses `text::conflicts::parse_markers` and `text::diff::line_diff`, and `model`
  may not use `text`. Its input is the file and the three versions of the index as bytes, and `keep_going`, which stops
  the diffs as `diff.line-diff` does: a file whose diffs are stopped is left alone (`LeftAlone::TooComplex`), and so is
  one whose base or side is not UTF-8. The stretch of a conflict is none when no anchor is found before another
  conflict. Is that right?
- **Q176** — Readings of step 5 of the card, each needed by the tests against git: (a) the changes of each side to the
  stretch are found by a minimal line diff of the stretch alone; the pairing of the whole file (step 1) only finds the
  anchors. With lines that repeat, the two pairings can differ, and a conflict was then resolved otherwise than from
  its three parts, which the line about 150 files forbids. (b) A line both sides have alike, where both wrote it in
  place of lines of the base, stands at the first line of the base both allow, which it then replaces on both sides,
  else at the first place between lines both allow; standing between lines, it left `5x` against `6y` in a conflict
  both sides started with `5x`. (c) What is between two such lines is put together once, grouping changes that
  overlap: two sides with different lines there leave the group to the rules of spaces, with no further search for
  lines alike. (d) The two sides *met* only in a group where both changed lines differently; a group where both made
  the same change does not count. (e) Lines kept by both sides are written as the current side has them. Are these
  right?
- **Q177** — Three checks the card does not list leave a conflict, each found by the files of lines that repeat, where
  the result had a `}` too many or was resolved from the whole file but not from its parts: (a) in step 4, the stretch
  with its anchors is found in a side's own file only where the anchors are paired with the same lines of the base as
  in the file; (b) every line of the stretch outside the markers is kept by both sides from the same line of the base,
  or written by both in a change of their own: a line one kept and the other wrote is one git took from one side and
  wrote outside the markers; (c) when git wrote the base between the markers (`diff3`, `zdiff3`), the base of the
  stretch is the lines of the base both kept above the markers, then that base, then those kept below: else the
  stretch is paired otherwise than git paired it. Should the card say
  them in steps 4 and 6?
- **Q178** — The tests merge with `git merge-tree --write-tree`, `merge.conflictStyle` set for each style, every file of
  a test in one throwaway repository, rather than with `git merge` or `git merge-file -p` for each file as the
  acceptance lines say: it is the same merge of git without a working tree, hundreds of files in a few processes. A
  resolution is checked against the merge expected, which is checked against what git writes when it merges the same
  changes kept apart by a line between each two. The thousands of files of M6's exit run in
  `conflicts_resolve_by_rules__thousands_of_files_against_git`, ignored by default
  (`cargo test -p text --test conflict_rules -- --ignored`), since the `cargo xtask fuzz` of
  [06-testing.md](desktop/06-testing.md#conflicts-against-git) does not exist. Two kinds of random files are not made with a
  collision, because the rules rightly read them another way: different lines both sides add at one place beside a
  line one side changes, which a diff reads as that change; and a collision beside a line both sides write the same
  way, which reads as *one side added more of the same*. Should `cargo xtask fuzz` run the ignored test?
- **Q179** — `conflicts.side-names` is built as a derivation of what the reads found, `SideNamesInput`: the operation,
  the branch checked out, and for `HEAD`, the commit brought in and `onto` their hash, the branches at them and their
  subject, with `head-name` and the subject of a patch. The reads its card lists are not gathered by any function yet:
  should they be one read, `git::read::conflicts::read_side_names`, built with the window of the conflicts? Choices
  made: a branch at a commit is the first one `for-each-ref` lists that does not end in `/HEAD`, so a local branch
  before a remote one, by its short name; the current side of a rebase with no branch at `onto` is its short hash, and
  its subject is that of `HEAD`; a stash has no subjects; the words are in `model` (`SideRole::words`), not in
  `views/src/text/`, since several pages and the questions to the AI provider use them. Are these right?
- **Q180** — The bisect is read with the state of the repository, as the operation under way is, so the banner and the
  marks come with every read. `bisect.marks` is not a view of its own: `model::graph::labels` gives the labels `bad`,
  `good` and `skipped` after the others, and `views::bisect::marks_view(mark)` gives the icon each is drawn with (a
  check, an error sign, a minus), so its card's Function line changed. `undo.last` refuses with *End the bisect first.*
  while a bisect is under way. The message that names the first bad commit is the one said once an operation ends, its
  **Undo** left out, with **Show in the timeline** and **End bisect**; once it is put away, the banner still says it,
  with **Show** and **End**. Are these right?
- **Q181** — The files of `patch.save` and `patch.apply` are chosen in the system's dialog (the same as **Open
  folder…**), not a dialog of Gitardo's own, so their cards now say so; `gitardo-cli` takes `path=<path>` and
  `file=<path>`, and the text of the clipboard as `clipboard=<text>`. The temporary file of a patch from the clipboard
  is deleted by a step the engine runs after the plan whether it succeeded or not (`FollowUp::Cleanup`), shown in the
  plan and logged. A plan has no note of its own: what `patch.apply` says of the commits and of the conflicts is shown
  only when it asks first, for conflicts, so **No conflicts expected.** is never shown. The journal of Undo lives in
  the window, so the Undo of a patch of commits at once is in the window only; `gitardo-cli` undoes it one commit at a
  time by the reflog. `patch.am-stopped` is now **Built**: the banner of an operation stopped on a conflict
  (`conflicts.banner`) draws it through `views::patch::am_stopped` while `git am` is under way, and the Merge page
  names its sides; it takes the `BannerState` of the banner, as no `OperationState` exists (Q240). Are these right?
- **Q182** — The questions of a side of a comparison are the window's own pick: its choices carry no group heading
  (**Opened before**, **Branches**…), since a choice has none, and a revision typed is checked only once accepted, not
  while typing. The comparisons opened before are given to `compare.choose` by the window before it asks
  (`Answer::Recent`). `reflog.browse` offers only the actions whose feature is built; all five are since, and the
  card is built with a test of its line 3. Its entries have no date and time, which a pure feature cannot put in the
  local zone. `compare.path-with` is not built: its entry points are the Files and File pages of M6, and it is
  best written with them, on the helpers of `features::compare`. Are these right?
- **Q183** — The comparison page lists the files that differ without their changes: a click opens a file, and **Open
  in the Diff page** all of them, in the Diff page, so **Show the changes**, the folds, the tree of the files, their
  context menu (**Compare with…**, which is `details.compare-file-with`) and `Ctrl+F` in the page are not there yet,
  nor the folding of the two groups of commits; a commit **also in** the other side says so in words, not greyed out.
  A comparison page and the operations run from it keep the repository of the page as it was last read, so its
  choices are those of that repository when the window shows another. A page whose side follows a name, or is the
  working tree, is compared again at every read of its repository, which also moves a branch side that moved. The
  comparisons opened before are kept in memory, for each repository, not between runs. Selecting another row of the
  timeline closes the comparison in the inspector. Are these right, and which of the missing parts should come first?
- **Q184** — The **…** menu of the header now follows the groups and the order of `graph.more-menu`, with what is built:
  **Compare branches, tags or commits…** is in it, and **Switch identity…** has a group of its own. The card stays
  **Specified** while **History of the active file** (`file-history.file`, M7), **Add submodule…** (`submodule.add`,
  M8) and **Load pull requests from GitHub** (M9) are missing. The reflog is **Reflog**, as `reflog.browse` names it,
  not **Browse reflog…** as this card does, and **Settings** and **Theme…** close the menu though the card does not
  list them. Which name should the reflog have?
- **Q185** — The operation `git am` is named **Patch (git am)** in the banner, as its card says, and *patch* inside a
  sentence and a title: **Abort patch**, **Skip this step of the patch**, *the patch can continue*. **Abort** of the
  banner of a stop to edit or split a commit (Q170) now runs `conflicts.abort-operation`, and **Continue** of
  `conflicts.continue-operation` at such a stop hands over to `rebase.edit-stop` or `split.continue`. Are these right?
- **Q186** — **Resolve … automatically** in the banner opens `review.page` with every file in conflict; **Resolve
  automatically** in the message of `conflicts.stopped` runs `conflicts.resolve-automatically`, as its card says. Its
  question offers **Resolve** and **Review**, and **Review** runs nothing and asks the window to open the review of
  those files (`FollowUp::OpenReview`), which the window does with `store::review::open(state, Some(files))`, putting
  away the message of the operation. The question is the confirmation, so the plan's danger is None rather than
  Confirm: a Confirm plan would be shown a second time. The rules are given no time limit (`keep_going` is always yes),
  since a feature reads no clock; their own limits of size and lines stop them. Are these right?
- **Q187** — **Resolve with AI** is drawn, disabled, in the banner and the message when `conflicts.ai` is on, until
  `ai.resolve-conflicts` is built (M9). `conflicts.restore` stays **Specified** for its third line, the answers of the
  AI provider shown again. Is that right?
- **Q188** — The window counts the conflicts the rules resolve after every read of a repository with files in
  conflict, on a worker (`git::read::conflicts::read_texts`, the first 200 files), only when `conflicts.autoResolve`
  or `conflicts.ai` is on; the last count stays until the next one replaces it. Both settings are read from the
  user's file only and are off by default. `gitardo-cli` has no switch for them, so `conflicts.resolve-automatically`
  refuses there; its window tests turn the setting on. Is that right?
- **Q189** — `conflicts.stopped` needs the title of the plan whose step failed: the engine's failure of a step now
  carries it (`StepFailure::plan`), and the window shows the message in place of the failure once the repository read
  again has files in conflict, keeping the count of files of that read. What an operation offers next
  (`FollowUp::Offer`, and the offer of a refusal) is now a button beside what it said: **Continue** after the rules left
  no file in conflict, **Open settings**, which opens the settings page, after a refusal. Are these right?
- **Q190** — A file both sides changed opens in the Merge page; a file both sides added, or added on one side only,
  opens in the File page with git's markers in it (`OpenAt::File`); a file one side deleted opens, as its card says,
  in the Diff page of its base (`DiffVersion::Base`, `:1:<file>`, which offers no button in the gutter) beside the
  working tree. Where it opens is decided by `views::conflicts::open_target(file, operation) -> Option<OpenAt>`, beside
  the card's `open_file_view`. The line of a review card comes in the intent (`ConflictsIntent::OpenAtLine`): the File
  page opens at it, the Merge page at the region of the result that line of the file on disk is in. Are these right?
- **Q191** — The buttons of a file in conflict on the Changes page are **+** (**Mark as resolved**), then **↓** for the
  incoming side and **↑** for the current one: the set of icons has no left and right arrows for the ← and → of the
  card of `conflicts.take-side`. Should arrows to the left and the right be drawn for them?
- **Q192** — The Undo of a resolution is `conflicts.restore` whether it is run from **Undo** or by itself, so the title
  of the Undo of `UndoRecord::ConflictsResolved` changed to **Undo: restore the conflicts of \<file\>**. Its plan says
  `Undo::TakesBack` of the entry it restores, as `stash.undo-drop` does, rather than Impossible: once it ran, Undo
  goes by the reflog again. Is that right?
- **Q193** — `merge-view.accept-proposals` takes the proposals of the rules straight from
  `text::conflicts::resolve_by_rules`, computed with the regions on the worker when `conflicts.autoResolve` is on, and
  matched to the region of the conflict whose markers they replace. `review.proposals` does not exist on this branch,
  so the proposals of the AI are not there, and the card stays **Specified** for its second line. Should the review
  page and the Merge page share one list of proposals for a file, kept by the store (`review.proposals`), which the
  Merge page would read in place of computing the rules again, and the review page keep up to date when a proposal is
  accepted on either?
- **Q194** — The result of the Merge page still cannot be typed in: the choices are edits of a text the page holds,
  with an undo and a redo of its own (`Ctrl+Z`, `Ctrl+Y` and `Ctrl+Shift+Z` in the page), saved only by **Mark as
  resolved**, which writes it before staging. To type, `F4` opens the File page at that line with the choices not
  saved in it (`merge-view.open-at-line`), and closing the page hands them over the same way (`merge-view.close`).
  Should the page hold the editor's text of the file, so that its undo and the edits of the page are one history, as
  the cards of `merge-view.take-side` and `merge-view.page` say?
- **Q195** — Answered: `merge-view.open-at-line` and `merge-view.close` are **Built**. A click on a line of any column
  puts the cursor on it; `F4` and **Jump to source** open the File page at the line of the result it stands for
  (`model::merge_view::result_line`). A page closed with choices not saved shows them in the File page, not saved, at
  the line of its cursor or of the region gone to. The function of `merge-view.close` is
  `app::store::merge_page::lines::closed`, not a view: a page is closed by the store, which forgets it, and there is
  nothing for a view to draw (Q237).
- **Q196** — The page refuses a file not in conflict with a version on each side with *This file is not in conflict
  with a change on each side.*, without the name of the file, since a notice of the window holds no text of its own;
  the card of `merge-view.page` now says so. Should notices take a text, so that this one, and others, can name what
  they are about?
- **Q197** — The columns of the Merge page are kept level by blank rows (`model::merge_view::merge_rows`) and scroll as
  one list, rather than each side scrolling with the result as `diff.scroll-together` would; the page is computed
  again after each choice and at each read of the repository, not a quarter of a second after typing, since nothing is
  typed in it yet. The columns cannot be made wider by hand (`diff.resize-sides`). The card of `merge-view.page` says
  so now. The title buttons **Previous change** and **Next change** of `merge-view.navigate` are not there: the window
  has no title buttons of a page yet. Are these right?
- **Q198** — Whether the base is shown is kept between runs in `state.json` under `mergeShowsBase`, written only when
  it is shown. Is that the right place and name?
- **Q199** — Answered: `merge-view.mark-resolved` is given its file by a target of its own,
  `Target::MergeResult(MergeResolution)`: the path, the bytes to write when the result has unsaved changes, and how
  many conflicts git still marks in it. Its plan ends with `FollowUp::CloseMergePage(path)`, which closes the Merge
  page of that file in the repository shown; `gitardo-cli` prints it as *Close the Merge page of \<path\>*. It now
  takes its staging step from `conflicts.mark-resolved` (`features::conflicts::staging`), so the two stage a file the
  same way.
- **Q200** — `git::read::merge_view::read_sides` now says whether the index has a version of the file on each side
  (`MergeSides::has_both_sides`, from stages 2 and 3), which the page needs to refuse a file deleted on one side; the
  page reads the setting `conflicts.autoResolve` where the banner reads it (`FeatureSettings::conflicts_auto_resolve`,
  a setting of the user, off by default). Are these right?
- **Q201** — A choice made while the regions of the result are computed again waits for them and is made then, as the
  card of `merge-view.take-side` says; `Ctrl+Z` and `Ctrl+Y` drop a choice that waits. When the file on disk changes
  while the page is open and has nothing unsaved, the page takes the file as it is now, and `Ctrl+Z` brings back what it
  held before. Are these right?
- **Q202** — `review.side-diff` stays in `model` as its card says, taking the line diff and the word diff of `text` as
  functions (as `model::diff::align` takes the word marks), since `model` cannot use `text`; the worker computes the
  two side diffs of every conflict when it reads the review, so a card shows them at once. Is this right?
- **Q203** — `review.write` reads the files again through a new query, `Query::FileTexts` (answered with
  `Answer::Files`), since an answer key is fixed and the files are many. Its detail is in `Step::Warn` lines before the
  `write` steps, since a plan has no detail of its own, so the log has it too. Its target is a new
  `Target::Resolutions`, with every file of the page, its text as read and the proposals accepted in it. Its undo is
  the journal's `ConflictsResolved`, which `undo.last` runs as `git checkout --merge -- <file>…`, the command
  `conflicts.restore` runs. Are these right?
- **Q204** — The names of the two sides are read by a new `git::read::review::read_side_names` (the operation, the
  branch checked out, `HEAD`, the commit brought in, and in a rebase `onto` and `head-name`, in `git am`
  `final-commit`). The slice that builds the banner may read the same; the two should become one when merged. Is this
  right?
- **Q205** — The review page opens from **Review the resolutions of the conflicts** in Quick search, from **Resolve …
  automatically** in `conflicts.banner` (every file), from the wand of a file in conflict on the Changes page (that
  file alone, `ReviewIntent::Open`), drawn only while `conflicts.autoResolve` is on, and from **Review** in the question
  of `conflicts.resolve-automatically`. The wand is a new icon of the set, `Icon::Wand`. The sparkle is not drawn until
  `ai.resolve-conflicts` is built (M9). With both settings off, the refusal is said where an operation's message is,
  with **Open settings** beside it. `review.page` stays Specified for its line about the sparkle (the AI). Is this
  right?
- **Q206** — What is accepted is kept with the page, by file and fingerprint, and forgotten once the page closes or
  the accepted resolutions are written; the choices are kept for the window by repository, file and fingerprint; Cards
  or Columns and the widths of the columns, in thousandths of the width, are kept for the window, not between runs.
  The report stays until something is accepted again. Is this right?
- **Q207** — No proposal of the AI exists yet: `review.proposals` is given no answers, and **Ask the AI about the
  rest**, the button with the model's name, **Ask again** and **Ask the AI** are left out until `ai.resolve-conflicts`
  is built; what the cards and the counts say of the AI is built and tested on data. `review.accept-all` is built with
  its line about the AI checked on proposals of the rules only, and `review.card` stays Specified for a card the AI
  failed on, which cannot be had before the AI is asked. Is this right?
- **Q208** — The review hands over to the rest of the window: **Resolve by hand** opens the Merge page of the file
  with the region of the conflict current and in the middle (`MergeIntent::OpenAt`, by the line of its first marker);
  **Keep it, with these changes** and **Delete it** run `conflicts.take-side` in the repository of the page, with the
  side given, so that it asks only its confirmation; **Continue the merge** runs `conflicts.continue-operation` at
  `HEAD`; **Undo** in the report runs `conflicts.restore`. The line number of a card, the files under **Also in
  conflict** and the eye beside **Keep it** and **Delete it**, which shows a deleted file's base beside it, open the
  file through `conflicts.open-file`. **Conflict at line N** is drawn as a button of words, with *Open the file at this
  line* as its tooltip. Is this right?
- **Q209** — **Edit** in `review.choose` is shown but disabled: the toolkit has no box of several lines yet, and
  `review.choose` stays Specified until it does; the four other choices are built and accepted at once. Should the
  box of several lines come with the File page of M6?
- **Q210** — In `review.columns` the bands are drawn in a gutter on each side of the middle column, and the widths
  are dragged with two splitters per conflict, kept for every conflict at once; under 600 pixels the columns stand one
  above the other, without bands. The card stays Specified until its lines about wrapping and about the pointer have
  their tests, which need a way to look at what a frame drew. Is this right?
- **Q211** — `review.show-result` opens the Diff page with a new version, `DiffVersion::Resolved`, holding each
  file's text with the accepted resolutions in place, read as the working tree with that text and named **Resolved as
  accepted**; its lines cannot be staged or reverted. Is this right?
- **Q212** — `conflicts.autoResolve` and `conflicts.ai` are read from the user's settings file once, into
  `FeatureSettings`, for the banner, the Merge page and the review alike. The toolkit now also names `Path` and `FillRule` for the views, for the bands. Is this right?
- **Q213** — The editor of the File page is the widget `ui::CodeEditor`, kept small: text, caret, selection by mouse
  and keys, typing, Undo and Redo, cut, copy and paste through the clipboard effects, one color and style for each
  kind of code. It leaves out wrapping long lines, scrolling sideways (a long line is cut at the right), characters
  drawn two columns wide, several cursors, italic and bold styles, folding, the minimap and an input method for
  composed characters. Which of these should come first?
- **Q214** — **Paste** is in the context menu of the File page but cannot be clicked: the window reads the clipboard
  only on `Ctrl+V`, so the menu would have to ask it for the text first. Is `Ctrl+V` alone right for now?
- **Q215** — A file that is not UTF-8 is decoded with each invalid byte as `U+FFFD` and stays editable, so saving it
  writes those bytes changed. Should such a file be read only instead, or decoded as Latin-1?
- **Q216** — The cards name the Files page, Quick search and the blame as ways to open a file in its page; none of them
  exists yet, so the File page opens from Changes (a click when `changes.openOnClick` is `file`, and **Open file**) and
  from **Open the file at this revision** on a file of a commit. **Save all** on Changes now runs `changes.save`
  (**Built**), given the texts of the File pages with edits not saved (`Target::FileSaves`); **Save** on a row still
  saves the File page of that file through `file-view.save`, which asks before writing over a file changed on disk
  (Q239). Are these right?
- **Q217** — `file-view.save` logs the path on disk, `write C:\…\src\app.rs`, not `write src/app.rs`, since the step
  writes where the path names; is the path from the top of the repository wanted in the log instead?
- **Q218** — **Open in external editor** refuses with the engine's own words when the command fails to start, and a
  command of `editor.external` without `${file}` gets the path put after it, in quotes when it has a space, and an
  empty one opens the file with the program the system has for it. `editor.external` is a setting of the user only,
  not of a repository, so that a repository cannot name a command to run. Are these right?
- **Q219** — Undo takes typing back a word at a time: a space after a word, a new line, a paste, a cut and a move of
  the caret each end a step. Is that the grouping wanted?
- **Q220** — There is one File page for each file: opening it again shows the same page at the line asked, so two
  pages of one file, each with its own cursor, cannot be had; a file of the working tree and the same file at a
  revision are two pages. Is that right?
- **Q221** — **Go to line** with a number past the last line goes to the last line rather than refusing, and `0` to
  the first. Is that right?
- **Q222** — The submodules are read with the state of the repository (`repo.read-state` runs `submodule.read-list`
  beside its other reads), so that the operations, the Submodules list and **…** see them in their `Context`. Is a
  read of its own, after the state, wanted instead for repositories with many submodules?
- **Q223** — The offers made after a step fails live in the engine: a plan names them in `on_failure`
  (`FollowUp::AllowFileProtocol`, and `FollowUp::OfferWhenFailed` with the words git must have said and the plan
  offered, which `submodule.deinitialize` uses for `--force`). The offer of `submodule.allow-file-protocol` runs the
  plan again from the step that failed, not from its first step, since the steps before it are done; the card says so
  now. Is this right?
- **Q224** — A `delete` step whose path is already gone counts as done, so that `submodule.remove` does not fail when
  git removed the clone itself. A deletion that fails for another reason still stops the plan, where the card of
  `submodule.remove` says it is only logged. Should the step of that card be allowed to fail?
- **Q225** — A folder with files in it is refused by `submodule.add` once it is chosen, with **`<path>` is not
  empty.**, rather than while it is typed, since the check of a typed answer cannot read the disk. Is this right?
- **Q226** — `submodule.open-in-terminal` and `submodule.reveal` run one `run` step in the submodule's folder (the
  cards said no steps; they now give the commands), and the terminal is the system's: `terminal.external` is not read
  yet. Should it come with the worktree operations that open a terminal too?
- **Q227** — `submodule.open-in-new-window` ends with `FollowUp::OpenWindow`, which the window carries out by starting
  `gitardo <folder>` again (`Effect::OpenWindow`). The operations of `worktree.` that open a window may want the same
  follow-up; should they share it?
- **Q228** — `submodule.show-in-gitardo` stays Specified: it needs the banner of `worktree.banner` to show which
  folder the window shows and to go back. Its entry is in the menu of a submodule, greyed out. Is this right?
- **Q229** — On Windows, `submodule.deinitialize` and `submodule.remove` do not yet run a command again when the folder
  is held, as their cards say: that retry comes with `worktree.recover-held-folder`. Is this right?
- **Q230** — `submodule.update-on-checkout` is used by `branch.checkout`, its remote and detached forms, the checkout
  and rebase of a remote branch and `tag.checkout`; not yet by `branch.create` when it checks out, `stash.branch` and
  `undo.last` of a checkout, which its card lists. Should those come in the same milestone?
- **Q231** — `submodule.update-to-recorded` asks first when the submodule has files not committed too, not only when
  it has commits on a detached HEAD, since git may stop on them. Is this right?
- **Q232** — The inputs of `update_on_checkout` (`CheckoutUpdate`: the checkout's plan, the setting, whether there are
  submodules on either side, the folder and the submodules) and of `allow_file_protocol` (`FailedPlan`: the plan, the
  step that failed and what git said) are structs of their own; the cards name them `input`. Is this right?
- **Q233** — `submodule.section` is drawn by `views::refs::submodules::section`, one row of the rail at a time, as the
  Stashes list is, so that the filter box and the rows in sight work for it too; its card names that function now.
  A submodule is listed by its folder below the one that has it (`b` under `vendor/a`), and the filter matches its
  whole folder. A pencil icon is added to the toolkit for the files not committed. Is this right?
- **Q234** — The marks of `submodule.status` are drawn as the number then its arrow, `2↑ 1↓`, as its card writes them,
  where the branches of the rail write `↑1 ↓2`. Should they agree, and which way?
- **Q235** — The review of the conflicts opens from a file in conflict on the Changes page by a new icon, a wand
  (`Icon::Wand`), drawn only while `conflicts.autoResolve` is on, with *Resolve its conflicts automatically, after
  looking at what is proposed* as its tooltip; the sparkle stays the AI's. Is the wand right, and should it be there
  with `conflicts.autoResolve` off too?
- **Q236** — On the Merge page a click on a line of any column puts the cursor on it, marked with the color of a
  selection; `F4` with no cursor takes the first line of the region gone to (`F7`), or the first line. Taking a side
  does not make its region the one gone to. Is that right?
- **Q237** — The function of `merge-view.close` is `app::store::merge_page::lines::closed`, in the store, not
  `views::merge_view::close_view`: a page is closed by the store when it leaves the open pages, and nothing is drawn
  for it. A page closed by **Mark as resolved**, or because its file is no longer in conflict, hands nothing over. Is
  that right?
- **Q238** — With choices not saved, `F4`, **Jump to source** and closing the page give the File page the result as
  one edit not saved, which `Ctrl+Z` there takes back; the Merge page, when it stays open, keeps its own text, so the
  two hold copies that do not follow each other until one is saved and the other reads the disk again. Should the two
  pages share one text instead (Q194)?
- **Q239** — `changes.save` writes every file given without reading it first, as its card asks nothing: **Save all**
  writes over a file another program changed since its page read it, where **Save** on a row and `Ctrl+S`
  (`file-view.save`) ask **Overwrite** first. Should `changes.save` read the files and ask the same, which needs a
  query that reads several files at once?
- **Q240** — `patch.am-stopped` is the banner of every operation that stopped (`conflicts.banner`), drawn through
  `views::patch::am_stopped` while `git am` is under way; it adds nothing of its own, since what the card asks of
  the banner, the commands and the names of the sides were already there. Its signature takes `&BannerState`, not an
  `OperationState`, which does not exist. Should the banner of a patch say more, such as the subject of the commit
  that stopped?
- **Q241** — `compare.path-with` is still not built: its entry points are in the Files page, which does not exist
  yet. Is it right to leave it for the Files page?

From milestone M8, the settings of new worktrees (`worktree-setup.`), each built with the reading given until it is
answered:

- **Q242** — The operations that write the settings of new worktrees (`worktree-setup.save`, `remove-from`,
  `link-into-new-worktrees`…) edit the files in place, keeping their comments, which only `crates/json` can do. So
  `features` may now use `json`, a pure crate, and the picture of doc 02 says so. This also answers Q44 for these
  settings: the operation writes the file, through a `write` step. Is the new edge right?
- **Q243** — `worktree-setup.link-and-copy-steps`: the engine makes a link on Windows as a junction itself
  (`platform::link_folder`, through `DeviceIoControl`), so `engine` now uses `platform`, as the picture allows. The
  log names the path from the top of the worktree, `symlink node_modules` and `copy .env`, not the full paths. What
  is in the worktree already is said as **`<path>` is in the worktree already.** by the engine when it finds it on disk,
  and by a warning of the plan for what the worktree's commit has; what would be made under a link or a file of the
  worktree is said as **`<path>` is not made: `<folder>` in the worktree is a link or a file.**, and a path to copy
  that holds the worktree as **`<path>` holds the worktree, so it is not copied.**, two sentences no card gives. A link
  met inside a folder copied is made again as a link to the same place, a junction when it is a link to a folder. Are
  these right?
- **Q244** — `worktree-setup.explain-change`: the card says that only **will be** and **still** write the settings;
  **New worktrees will no longer get `<name>`.** writes them too, since the pattern of its path is taken out. Is that
  the reading?
- **Q245** — `worktree-setup.propose`: the folder `.yarn/cache` is a dependency chosen by its path, `/.yarn/cache/`,
  since a pattern with a `/` in its middle is from the top in `.gitignore` syntax anyway. Is that right?
- **Q246** — The four entries of the Files page (`worktree-setup.link-into-new-worktrees`, `copy-into-new-worktrees`,
  `stop-linking`, `stop-copying`) say what changed nothing as a refusal, which the window shows as a warning, and what
  changed in a `FollowUp::Say` with **Saved in the settings of the repository** (or **of the user**), then offer
  **Choose What New Worktrees Get…**. They read git through two new queries, `Query::PathStatuses` (whether git tracks
  or ignores each path, and whether it is a folder) and `Query::SetupTakes` (what the patterns take, for the checkout
  or for a worktree's commit). A path chosen outside the repository is refused with **`<path>` is in no repository of
  the workspace.**; picking the repository of each path is the Files page's, which M7 builds. Is that right?
- **Q247** — The page and the Files page pass what they save through two new targets, `Target::SetupSettings` (the
  place, the patterns, the commands and the box of VS Code's settings) and `Target::Worktree(folder)` for
  `worktree-setup.bring-into-worktree`. The operations find the user's settings file in
  `FeatureSettings::user_settings_file`, which the window fills and `gitardo-cli` leaves empty, so that a test never
  writes the settings of the person running it. Is that right?
- **Q248** — `worktree-setup.bring-into-worktree` and `bring-into-other-worktrees` confirm with the note of the links
  and copies, **Gitardo will link the folders matching …, from `<folder>`, where git ignores them.**; the first is
  titled **Bring ignored files into `<name>`**, a title the card does not give. What failed while the others went on
  is said once at the end, after what the plan says, in the sentence the window shows when the plan ran, not as an
  error, since the rest was made. Are these right?
- **Q249** — The features crate may now use `json`: the switches of the blame (`blame.toggle-current-line`,
  `blame.ignore-whitespace`, `blame.every-file`) read the user's settings file and write it back with one key changed,
  keeping its comments, as a `Write` step of their plan. The edge is drawn in `docs/02-architecture.md` and in the rules
  of `cargo xtask check`. Is that right, rather than a step of the engine that sets a setting?
- **Q250** — A switch of the blame writes the user's settings file through the engine, like any step, and the window
  reads the settings again when the watcher sees the file change; with no user's settings file (no folder of the
  configuration), the switch refuses. Is that right?
- **Q251** — The Files page has no card, and none of its entry points is named: it opens from **Show files** in Quick
  search only. Should it have a card, and a place in the window of its own, such as a button of the header or of the
  rail?
- **Q252** — The Files page lists the files of the repository shown (`git ls-files --cached --others
  --exclude-standard`), without the files of its submodules and with no switch to another repository of the workspace,
  so the third acceptance line of `compare.path-with` (a file of another repository switches the window to it first) is
  not built, and the card stays **Specified**. Is listing only the repository shown right, and how should a file of
  another repository be reached?
- **Q253** — The blame of the line of the cursor waits 200 ms, and the blame of a file 400 ms after the last edit,
  inside the job on the worker, which sleeps in steps and stops when it is cancelled; the store cancels the job when
  what it was read with changes. Is waiting on the worker, rather than with a timer of the window, right?
- **Q254** — The editor has no word wrap yet (Q213), so the fourth acceptance line of `blame.file` (the column stays
  when lines wrap) cannot be built, and `blame.file` stays **Specified** until it is.
- **Q255** — The icons have no person, no closed eye and no pin, so the buttons of the blame in the title of the File
  page are the eye (**Show file blame**), the cross (**Hide file blame**), the funnel and the star; a button on is drawn
  as a secondary button rather than filled. Should the icons the card names be drawn?
- **Q256** — The themes have no colors for the highlight of the blame, so the lines of the commit of the cursor are on
  the color of an inactive selection with the color of the text, and the marks of the scroll bar are in the color of the
  text. Should the themes get colors of their own for it?
- **Q257** — The dates of the blame, in the column and in how long ago, are said in UTC, since the window does not know
  the offset of the time zone of the person yet. Is that right until it does?
- **Q258** — `FollowUp::SelectCommit` now also shows the timeline when a page is in front, so that **Reveal commit of
  current line in the timeline** and the link of a hover, run from the File page, show the commit selected. Is that
  right for every operation that selects a commit?
- **Q259** — The hover of the blame at the end of the line of the cursor has only **Show `<short hash>` in the
  timeline**, as its card says, and the hover of the column has the three links; **History of the active file** in the
  **…** menu of the header is not built, since the menu has no place for the File page yet. Are these right?
- **Q260** — The clock beside a file of the inspector runs `file-history.file` on the file of that path in the working
  tree, also when the commit of the inspector renamed it or it is gone from the working tree. Is running it on the path
  the commit has right?
- **Q261** — `worktree.open-in-editor`, `worktree.open-in-terminal` and `worktree.reveal` run one step,
  `run <command>` in the worktree's folder, where their cards said no steps, so that the program is started by the
  engine and its command is in the log like the others; their cards say so now. Is this right?
- **Q262** — `worktree.open-in-new-window` gives `FollowUp::OpenWindow`, the follow-up the submodules made (Q227), and
  the window starts `gitardo <folder>`. A window that cannot be started says nothing, as for a submodule. Its acceptance,
  a second window on the worktree with this one left as it was, is checked up to `Effect::OpenWindow`, since the tests
  open no window. Is this enough?
- **Q263** — `editor.external` opens a folder by putting it in place of `${folder}` when the command has it, and
  otherwise after the program of the command, its `${file}` and `${line}` left out. The card of the setting names only
  `${file}` and `${line}`. Is this right?
- **Q264** — What the operations of worktrees read is in `FeatureSettings::worktrees`: `worktrees.folder`,
  `worktrees.openIn`, `terminal.external`, the home folder for a `~`, the folder of the window while another worktree is
  shown, and whether **Choose What It Gets…** was offered. Reading the settings reads no environment, so the window and
  `gitardo-cli` set the home folder when an operation starts. Whether **Choose What It Gets…** was offered is kept for
  the window only, not stored. Is this right?
- **Q265** — The operations that make a worktree call `features::worktree::setup_steps`, which hands over to
  `features::worktree_setup::new_worktree_steps` and appends its steps after `git worktree add`; what it says goes in a
  `FollowUp::Say` after **Worktree created in …**. **Choose What It Gets…** is offered while that gives neither steps nor
  a note, which is when no pattern and no command is in effect. The button runs `worktree-setup.page`, which is still
  Specified: until it is built the button refuses. Is this right?
- **Q266** — Offers with a button are a follow-up of their own, `FollowUp::OfferRun`, with a target and answers:
  **Open in new window**, **Open in external editor** and **Open in terminal** after a worktree is made, and **Remove
  anyway** after git refused to remove one, kept from the follow-ups of the failure (`Plan::on_failure`, which the
  engine now hands to the window in `StepFailure::on_failure`) when git's words have one of its own. Main-desktop has
  `FollowUp::Offer` (an operation at `HEAD`, no answers) and `FollowUp::OfferWhenFailed` (a plan offered in place of the
  one that failed); **Remove anyway** could be the second. Should the three become one?
- **Q267** — `worktree.remove` deletes the branch last, after the empty folders, where the card put `git branch -d`
  before them, so that a branch git keeps, not merged, leaves nothing else undone; the card says so now. Is this right?
- **Q268** — `worktree.remove` and `worktree.rename` refuse a missing worktree too, with the sentence of
  `worktree.open-in-worktree`, **… is missing from …: prune the worktrees …**, since git can neither remove nor move a
  folder that is gone. Is this right?
- **Q269** — The folders `worktree.rename` needs for the new place are made by a new step, `Step::MakeFolder`, and the
  empty folders are deleted by `Step::DeleteEmptyFolder`, which leaves a folder that has something in it, so that
  `worktree.remove-empty-folders` gives its steps before the move or the removal has run. Two new queries read the disk:
  `Query::PathExists` (a file, a folder or a link at a path, for the folder of a new worktree, where
  `Query::HasFiles` of the submodules looks only for something in a folder) and `Query::FolderLinks`. Is this right?
- **Q270** — `model::worktree::branch_in_another_worktree` gives an `Option<WorktreeBranch>`, none for a branch that
  no other worktree has, where the card gave a `WorktreeBranch`; the card says so now. In the branch rail the worktree's
  icon is at the end of the row of such a branch, with the count of its files not committed, rather than in place of the
  branch's icon. Is this right?
- **Q271** — The Worktrees list is drawn by the rows of the branch rail (`views::refs::entry::worktree_row`), with its
  words from `views::worktree`, not by a `views::worktree::section` of its own; the card says so now. The title of the
  list has **…** and no **+**, since the titles of the lists kept aside have no buttons of their own. **Choose what new
  worktrees get…** and **Bring ignored files into the other worktrees…** in that **…**, and **Bring ignored files…** in
  the menu of a worktree, are left to the setup of new worktrees. Is this right?
- **Q272** — The label of a worktree is worked out by the views from `worktrees.folder`; when it starts with `~`, the
  views, which do not know the home folder, name the worktrees by their folders. Is this good enough?
- **Q273** — **Back to `<name>`** of the banner asks `Intent::SelectRepository` with the folder of the window, the
  intent of the list of repositories, which also forgets that another folder was shown. The banner shows a submodule
  too (`submodule.show-in-gitardo`, built now, Q228): **Showing the submodule `lib` on `main`**, named by its path from
  the folder of the window. A folder shown is taken for a submodule when the worktrees it lists do not have the folder
  of the window. Is this right?
- **Q274** — `worktree.create-at-commit` lists, for `${base}`, the branches at the commit and the short hash, not yet
  the other branches that have the commit, which needs a read of `git branch --contains`. Should that read come in M9?
- **Q275** — The date of `${date}` in the names of new worktrees is the day in UTC, as for new branches; a format with
  `${input:…}` is not used until `branch.name-from-format` asks for them. Is this right?
- **Q276** — `worktree.switch` stays Specified: the question that picks is a list with no box to type in, and its card
  says typing matches the label, the description and the folder. Its description says `<n> not committed` in words where
  the card has a pencil, since a choice has no icons. Should the pick of Quick search, which has a box, be used? (Built
  since with a question of its own kind, Q291.)
- **Q277** — `Message::SettingsRead` holds its `Settings` in a `Box`, since the settings of worktrees made it the
  largest message. Is this right?
- **Q278** — The card of `github.read-pull-requests` named `net::github::…`, a crate that does not exist; the read is
  `engine::github::read_pull_requests`, beside the jobs that run it, with the engine now allowed to use `json` and
  `http`; the card says so now. Should the requests to web services have a crate of their own, `net`, between the engine
  and `http`?
- **Q279** — `github.token` reads the credential store through the engine (`engine::SecretStore`, the store of Windows
  by default), which hands what it found to `git::read::github::read_token` in `TokenRequest::kept`, since `git` may not
  use `platform`. The token is asked with `Query::GitHubToken`, given back as `Answer::Token`, and kept by the follow-up
  `FollowUp::KeepGitHubToken` once the plan has run. Is this right?
- **Q280** — The certificates of the tests are in `crates/tls/fixtures`, and the TLS and HTTP test servers are in
  `tls::test_server` and `http::test_server`, behind a feature `test-server` that only tests turn on, where
  [testing](desktop/06-testing.md) named `testkit/certificates/`. Is this right?
- **Q281** — A question of kind `QuestionKind::Secret` is shown like a text question by the views for now: what is
  typed is not hidden until the input box has a mode that hides it. Should hiding come with the input box of M9 or later?
- **Q282** — `rustls` 0.23.46 needs `rustls-pki-types` and `rustls-webpki`; their newest versions were less than two
  weeks old, so `Cargo.lock` holds 1.15.1 and 0.103.16. Is pinning them in the lock, not in a `Cargo.toml`, enough?
- **Q283** — Outside Windows the credential store says it is not supported, so a token is asked again on each start,
  until M10 and M11 bring the stores of macOS and Linux. Is this right?
- **Q284** — `http` goes through a proxy only by `CONNECT`, for `https` addresses, and refuses a proxy whose address is
  `https`; the proxy is `HTTPS_PROXY`, else `http.proxy` of git, with the hosts of `NO_PROXY` reached directly, as
  [the platform](desktop/05-platform.md) says. Is that enough?

From the cards left over up to M8 (each built with the reading given, until the card says otherwise):

- **Q285** — `graph.show-in-graph` is the function every way to a commit already called, `app::store::search::go_to`,
  and its card names it now, since what it does is a change of the store and draws nothing of its own. The intent
  `GraphIntent::GoTo` goes through it too, so that **Show in the timeline** and a click on a tag, a stash or a
  worktree in the branch rail, the parents in the inspector, **Show** of the bisect and a side of a comparison now load
  the history up to the commit and take away what narrows the timeline, where they only selected a commit loaded. A
  stash not shown in the timeline is then shown with its history alone. The bar of the history of a file or a folder
  says the branches shown after `· in`, dimmed, as `filter.bar` says; the history of some lines does not. Are these
  right?
- **Q286** — `graph.toolbar` in a narrow window: **Sync** keeps the counts beside the icon of **Refresh** and gives up
  its word (`↓3  ↑2`), the branch filter is its icon and the branch checked out its name without the distance; the
  name of the repository stays in its pill, being a name rather than words. Is that the narrow header meant?
- **Q287** — `graph.date-separators` is built on its derivation, which counts the days in the local time it is given,
  and on the switch that turns it off. The window still gives it an offset of 0 from UTC, until Q58 says how the local
  time zone is read. Is it right to call the card built?
- **Q288** — `diff.open-file` is the title button of a page of one file whose right side is the working tree, between
  **Discard changes** and the fold button; a page of several files has no title button for each file yet, as it has
  none of `diff.stage-file`. Should the files of a page of several have a bar of their own with these buttons?
- **Q289** — `commit.create` is built: the commit box empty after a squash merge holds what git prepared in
  `SQUASH_MSG`, and **Commit** makes the commit with it. `preview.confirm` is built: with `commandPreview` `off` a
  branch is made at once and a hard reset shows its command and its warning first. `message.edit` is built with the
  question dialog of the window in place of a box in the inspector (Q159): `Escape` in it runs nothing, and while a
  bisect is under way **Edit message…** is not in the menu of a commit and the operation says *End the bisect first.*
  The pencil of the inspector is not drawn, as the inspector has no box to edit a message in. Should the box come with
  the multi-line editor, or is the dialog the box?
- **Q290** — `worktree-setup.edit-settings-file` is built, and **Edit in settings.json** of the settings page runs it
  for the file chosen there, since `worktree-setup.page` is not built yet. It ends with a new follow-up,
  `FollowUp::EditFile(path, line)`, which opens a File page to edit: the repository's file by its path from the top of
  the working tree, the user's file by its whole path, which the File page reads and saves as it is and leaves out of
  the Changes page. From the settings page it too opens at `worktrees.linkFolders` when that is set. The plan is titled
  *Edit `<path>`* and has no steps unless it makes the repository's file. Are these right?
- **Q291** — `worktree.switch` asks with a new kind of question, `QuestionKind::Search`: the dialog of the window
  draws a box over the radio buttons, and typing keeps the choices whose label, description or identifier holds what is
  typed, whatever the case; the identifier of a worktree is its folder, which its description also shows. The dialog
  keeps the height of every choice while typing, and answers with the choice picked while it is found, or else with the
  first one found, so `Enter` after typing opens it. The command line answers it as a pick. The choices still have no
  icons, and no pull request is said until M9 reads them. Is a kind of question of its own right, rather than the pick
  of Quick search?
- **Q292** — `settings.theme` is an operation now: the picker of the themes runs it with the theme picked, and it
  writes `theme` in the user's settings file with the rest of the file kept, logged in the Command log as every write;
  with no theme given, as from the command line, it asks among the five. Its title is *Use the theme `<name>`*, and
  Undo says to choose again. The picker still shows no theme while the user moves through it (Q107), since the
  picker of the toolkit says nothing until a choice is made. Should it say which item is under the keyboard?
- **Q293** — `conflicts.continue-operation` of a cherry-pick or a patch reads the newest entry of the journal first;
  when it is the series a cherry-pick or a patch of Gitardo left as it stopped, the plan that goes on leaves the same
  series, so that one Undo resets with `--keep` to where `HEAD` was before the first commit. Continued from a terminal,
  `HEAD` moved without Gitardo, the entry is dropped and Undo takes back the last commit by the reflog. With these,
  `selection.cherry-pick` and `undo.last` are built; the line of `undo.last` on a terminal's operation after one of
  Gitardo's is tested with a commit made in a terminal after a cherry-pick. Right?

- **Q294** — The card of `ai.ask-conflict` named `ai::read::ask_conflict`, a crate that does not exist; the question is
  `engine::ai::ask_conflict(sending, provider, &request, pieces)`, beside the GitHub reads, since it goes over `http`
  and its key comes from `engine::SecretStore`. It returns the answer with the model that wrote it
  (`ConflictReply`), and `pieces` is told each piece of text as it comes. The card says so now. Is this right?
- **Q295** — The address of the provider: for `anthropic`, `ai.endpoint` (default `https://api.anthropic.com`) is the
  base, followed by `/v1/messages` and `/v1/models`; for `openai-compatible`, `ai.endpoint` (default
  `https://api.openai.com/v1`) already holds `/v1`, followed by `/chat/completions` and `/models`, as servers of that
  kind are set up. Is this right?
- **Q296** — The requests carry `anthropic-version: 2026-10-21` and `max_tokens` 32000 for `anthropic`, with the effort
  as `output_config.effort`; for `openai-compatible` the effort is `reasoning_effort`, where `xhigh` and `max` are both
  sent as `xhigh`, the most such servers take. Is this right?
- **Q297** — The requests to the AI provider go through `HTTPS_PROXY` and `NO_PROXY` only: git's `http.proxy` is not
  read for them yet, since the engine has no read of git's configuration at hand there. Should it be?
- **Q298** — The key of the AI provider is kept in the credential store under `ai.<provider>` (`ai.anthropic`,
  `ai.openai-compatible`); `ai.choose-model` asks for it, as a secret, when the provider wants one and none is kept or
  the one kept is refused, and keeps it with `FollowUp::KeepAiKey` once the choice is written. The card does not say
  where the key comes from the first time. Is this right?
- **Q299** — `ai.choose-model` also refuses with no AI provider set up (*No AI provider is set up.* with **Open
  settings**), when the user's settings file is not JSON with comments, and with the error of the provider when it
  cannot list its models; the card names only the refusal with no model listed. Is this right?
- **Q300** — `FeatureSettings` holds the AI settings in a `Box`, since they made `Effect` too large for clippy. Is this
  right?
- **Q301** — The card of `ai.resolve-conflicts` named `views::ai::resolve_conflicts_view`; the view is
  `views::review::resolve_conflicts_view`, the row of the head of the review page that asks (**Ask the AI about the
  rest (N)** and the button with the model's name, or the bar with **Stop** while the AI is asked), beside the other
  views of the page. The questions are asked by `app::work::ai::Asking`, one thread per question, which takes the key
  from the credential store; the store keeps two under way. The card says so now. Is this right?
- **Q302** — The row that asks the AI is a row of its own in the head of the review page, over **Accept all proposed**
  and the others, and the bar *Asking the AI: 3 of 5 conflicts answered* takes its place while the AI is asked. Is
  that the place?
- **Q303** — The button with the model's name shows the identifier of `ai.model` (*claude-test · high effort*), and
  **First model of the provider** while it is empty, since the names the provider gives are known only once it is
  asked for its models. Should the page ask the provider for them when it opens?
- **Q304** — With no AI provider set up, the cards say *No AI provider is set up.* with **Ask again** at once, and no
  request is made. Is this right?
- **Q305** — Q187 is answered: **Resolve with AI** is enabled in the banner and in the message, and opens the review
  page and asks.
- **Q306** — `merge-view.accept-proposals` stays **Specified** for its second line: the Merge page computes its
  proposals on its own regions with the rules only, and joining the answers kept by `review.fingerprint` to them needs
  the review's reading of the conflicts in the read of the Merge page. Should that come with the next slice of the
  Merge page?
- **Q307** — The Activity drawer cannot cancel what it lists yet, so while the message is drafted the sparkle becomes
  a button (*Stop drafting the message: the box is left as it was*) that stops it, where the card has the sparkle
  disabled and the drawer cancelling. Should the drawer cancel, and the sparkle go back to disabled?
- **Q308** — The diff of `commit.draft-message` is read on the thread of the question, with git, before the request;
  a draft refused by the provider or failed is said in the message of the window, as the failure of an operation is.
  Is this right?
- **Q309** — Q281 is answered in this slice: an input box of the toolkit hides what is typed when its view asks
  (`InputBox::hidden`), drawing a dot for each character, telling the screen reader the dots, and copying nothing
  from it; a question of kind `QuestionKind::Secret` asks for such a box. Cutting from it still takes the text out of
  the box, without putting it on the clipboard. Is this right?
- **Q310** — "Every 120 s while a token is kept" is read as the card says it: after each read of the repository shown,
  when the last request is more than 120 seconds old, with no timer of its own. A window whose repository is not read
  for a while does not ask GitHub meanwhile. Is that enough, or should the pull requests have a wake of their own?
- **Q311** — The window looks for the repository on GitHub with a job of its own (`git remote`, `git remote get-url`)
  after a read whose remotes have other names, and after an operation that says `FollowUp::ReadPullRequests`, since
  `RepositoryState` keeps only the names of the remotes. Should the state read keep their URLs instead?
- **Q312** — The reads of the pull requests run on a thread of the window (`app::work::github`), not on the workers
  nor through the engine: they read the token from the credential store themselves, never ask git's credential helper,
  and take the token out of the store when GitHub answers 401. Is a thread of `app` changing the credential store
  right, or should that go through the engine?
- **Q313** — A 401 to a read made on its own is kept quiet, as the card says of every error of such a read, with a
  warning line in the Command log; the token is still taken out of the store, and the badges go away. Should the
  window say it, as it does after **Load pull requests from GitHub**?
- **Q314** — In the branch rail the badge of a pull request is drawn at the right of the row of a local branch and the
  pull request is said in its tooltip, but the badge is not a button of its own: a click on it is a click on the row,
  as before. The rows of the remote branches have no badge. Should the rail's badge open the pull request too?
- **Q315** — **Open pull request #n** and **Create pull request…** come after the merge and rebase entries of a local
  branch, before **Rename**; on a remote branch, before **Delete from remote**. A remote branch's link and badge do not
  check that its remote is the main remote, as the card of `github.open-pull-request` says nothing of it. Is that the
  place and the rule wanted?
- **Q316** — The rows of the Worktrees list (`worktree.section`) do not show the pull request of their branch yet: they
  are drawn by the views of `worktree.`, left as they are to keep this slice's edits of shared views small. Should it
  come in a slice of `worktree.`?
- **Q317** — `drag.drop` is built. A row of the timeline is dragged through its list: the list notes the row pressed
  and says once that a drag starts when the pointer has moved a few pixels, and the timeline then drags the branch or
  remote branch whose label the button was pressed on, or else the commit of the row; the draft, a stash and a folded
  row are not dragged. The branch rail drags its branches and remote branches, in every list, Favorites and Recent
  included; the pointer over them now shows that they can be dragged. What is dragged travels as words the toolkit
  carries (`commit <hash>`, `branch <name>`, `remote <name>`), and the store keeps what was dropped while its menu is
  open. A row that does not take what is dragged shows the pointer that forbids, a stash and a folded row included.
  The entries of the menu are the words of `drag.list-drop-entries` without the marks of code around the names
  (**Cherry-pick 3f2a1c9 onto main**), as the other menus say names; `rebase.branch-onto` runs on the commit with the
  answer `branch` given, since `views` does not use `features` for its presets. Pressing a row to drag it selects the
  row, as a click does. Are these right?
- **Q318** — `changes.pane` and `changes.discard-all` are built on what the pages of other milestones now give: a
  click on the name of a file in conflict opens the Merge page (`conflicts.open-file`), **Save all** is on the header
  while a File page has edits not saved, and **Discard all changes** of the header names only what git sees changed,
  so a file that only a File page changed keeps its edits and its file on disk. The lines of Q122 that waited on them
  are answered. Should **Discard all changes** also say, in its warning, that the edits not saved are kept?
- **Q319** — `log.record` is **Built**. Its fourth line is tested against test servers that refuse the secret and
  say it back: GitHub, for a token kept and one from git's credential helper, read by the window on its own and from
  **Load pull requests from GitHub**, and the AI provider, for a key, from the sparkle of the commit box. A refused
  read of GitHub is a warning line of the log (Q313); a refused request to the AI provider is said, not logged.
  Should a failed request to the AI provider be written to the Command log too?
- **Q320** — Word wrap in the File page (Q213, Q254) is switched by a new setting, `editor.wordWrap`, `off` by default
  as in VS Code, and with it `blame.file` is built (Q254). It has no button, key or entry of a menu yet; should it have
  one, such as `Alt+Z` or an entry of the context menu of the editor? Lines are wrapped in columns of the font of code
  (`editor::wrap_line`): after a space or a tab, which stay at the end of the row they close even past its width, and
  inside a word only when it is longer than a row; each row counts its tab stops from its own start. The rows of every
  line are counted again each frame, which costs the length of the text; should they be kept between frames once a
  file of a few megabytes is measured as too slow? The arrows up and down, `Home`, `End` and Page Up and Down still go
  by lines of the file, not by rows, and a click past the end of a row that is not the last of its line puts the
  cursor before the row's last character, so that it stays on that row. Should the arrows go by rows, as VS Code's do?
- **Q321** — `review.columns` is built (Q210): its lines wrap with the same `editor::wrap_line`, between words, the
  spaces at the end of a row left out, and each line of a column, and its number on its first row, is told to the
  screen reader as a label where it is drawn, which is also how its tests find them; the outline the pointer draws is
  tested by the pixels of the edges of the lines. Is a label for each line and each number right for a screen reader,
  or should a column be one text whose value is its lines?

From the slice of the setup page and of comparing a path, each built with the reading given until it is
answered:

- **Q322** — `details.compare-file-with` is built. The menus give the file and its list as a new target,
  `Target::ListedFile` (the files of a commit, named by its short hash, with its first parent; of a comparison, with
  its two sides; or the uncommitted changes), and the operation opens the Diff page through a new follow-up,
  `FollowUp::OpenFileDiff`, with the two sides and the path. The file is compared under its path on its own side on
  both sides, also when it was renamed. The picker's placeholder is **The branch, tag or commit to compare the file
  with**, which the card does not give; a file a root commit deleted, which has no version, is refused with
  **`<name>` has no version to compare here.** The sides of the comparison in the inspector are fixed at their
  commits, named as it names them. The untracked files of a stash are taken from its third parent. Are these right?
- **Q323** — `compare.path-with` is built (Q241, Q252): run on a file or a folder of another repository of the
  workspace, the window first shows that repository, as choosing it in the list of repositories does (the page shown is
  put away), and the operation runs once it is read, its choices those of that repository; the innermost repository
  holds a path inside two. Only this operation switches so; the Files page still lists only the repository shown, so
  the switch is reached from operations given such a path. Should the history of a file (`file-history.file`) switch
  in the same way?
- **Q324** — `worktree-setup.page` is built, as the page `Page::NewWorktrees`. It is not an operation of the
  catalog: the store opens it when an entry runs `worktree-setup.page` (the offer after the first worktree, the
  message of the Files page entries, the entry of the Worktrees list) and from Quick search. The sections opened or
  closed by hand are kept for each worktree while the window is open, not in `state.json`; changes not saved are
  dropped when the page is closed. The page reads the three settings files again each time the window reads its
  settings or the repository again, so a change of `.vscode/settings.json`, which is not watched, shows at the next
  read. **Save** compares only the settings file of the place chosen, not VS Code's. A line of the header with nothing
  set says **Linked now: nothing**, without **from nothing**. **Bring into the other worktrees** is shown disabled
  while there is no other worktree, and named so. The places of an unfolded name are all listed: only a section stops
  at 200 lines. Are these right?
- **Q325** — `worktree-setup.command-steps` is left Specified. Its plan steps are built and tested, but four of its
  five acceptance lines need **Tasks** in the Activity drawer, which Q100 left out: the engine runs a `Run` step with no
  input and drops what it prints, so a command cannot be watched or answered, and nothing yet waits for the last
  command before **Open in worktree**. Building it means a column of tasks in the drawer, a command run with its output
  kept and its input fed from the drawer, and the warning that offers to open the worktree after a failure. Should it be
  a slice of its own, with the drawer's Tasks column first?
- **Q326** — The card of `graph.more-menu` named **Browse reflog…** where the card of `reflog.browse` says
  **Reflog**; the menu keeps **Reflog**, and the card says so now, with **Settings** and **Theme…** as its seventh
  group, as the cards of `settings.edit` and `settings.theme` place them. **History of the active file** is always in
  the menu: it shows the history of the File page in front, and with none it runs `file-history.file` on nothing,
  which says *Open a file of this repository to see its history.* Should it be greyed out instead while no File page
  is in front?
- **Q327** — `compare.open-on-github` reads the remotes itself (`Query::Remotes`) for the repository on GitHub and the
  name of the main remote, which decides whether an upstream "is on the GitHub remote"; the button is shown from what
  the window knows of GitHub (`github.detect-remote`) for the repository of the page. Plans may now end in
  `FollowUp::OpenUrl`, which the window opens with `platform::open_url`. It refuses the working tree, the same commit
  and another host, which the card did not list. Is this right?
- **Q328** — Q306 is answered: the Merge page proposes the answers the review keeps for its file (`conflicts.ai` on),
  each matched to a conflict still marked by `review.fingerprint`, with `review.proposals` making the lines in the
  endings of the file and counting the new ones; the rules still come first. The answers are taken when the page
  reads its regions, so an answer that comes while the page is open shows at its next read. Should it show at once?
- **Q329** — Q316 is answered: a row of the Worktrees list draws the badge of the pull request of its branch at its
  right, after the pencil, and its tooltip adds the line of the badge; a missing worktree has none. The card gains an
  acceptance line for it. Is this right?
- **Q330** — `repo.open-folder`, `repo.open-recent` and `repo.select` are built as cards of the store, not features,
  as the lead decided for Q43: their Function lines name `app::store::open_folder`, `app::store::open_recent` and
  `app::store::workspace::select`, which reduce them, and their acceptance lines are tests of the store. The system's
  folder dialog is the platform's (`platform::FileDialog`), shown for `Effect::ChooseFolder`. Can the maintainer
  confirm that the workspace stays out of the feature contract?
- **Q331** — `refs.sort` is built on the lead's answer to Q9: with `branches.sortOrder` not set, the branches sort by
  name, unless Git's `branch.sort` of the repository shown is `-committerdate` or `committerdate`, which give the order
  by date (`model::refs::order_in_force`). `branch.sort` is read with the state of the repository, by
  `git config --get branch.sort` in a thread of its own (`RepositoryState::branch_sort`). `committerdate`, the oldest
  first for git, gives the order by date too, the latest first, as the lead said. Should other keys of `branch.sort`,
  such as `-creatordate`, give the order by date as well?
- **Q332** — `refs.filter` is built on the lead's answer to Q66: while something is typed in the branch rail, one list
  of the matches of every list (local, each remote, stashes, worktrees, tags, submodules) takes the place of the lists,
  the best first, under a title **MATCHES** with `<matches> of <all>`, a word the card did not give; **Favorites** and
  **Recent** give no entry, since their branches are among the local ones. Each entry keeps the row and the menu of its
  list. The branch filter (`filter.picker`) lists its matches the same way, without the headings **Local**,
  **Remotes** and **Tags**. Line 3 of `refs.filter` now says that a match of a closed list is shown while text is
  typed. In the narrow layout, where there is no box, nothing changed. Is this the list the maintainer meant?
- **Q333** — `branch.name-from-format` is built on the lead's answer to Q112. The `regex` crate checks `pattern`, in
  `model` (a new dependency there, `regex` already being allowed for `text`); a pattern that is not one accepts what
  is typed, and is refused before any question. A format with more than ten inputs is refused too, since the answers
  come back by the place of the input (`input1` to `input10`). The values given last are kept by workspace in the
  window's persisted state (`branchInputs`), given to the feature in `FeatureSettings::branch_values`, and remembered
  by `FollowUp::RememberInputs` only when the plan runs, not when the questions are answered and backed out of.
  `${date}` is filled with the local offset the window gives in `FeatureSettings::utc_offset`, read on Windows from
  the system and 0 (UTC) elsewhere, and in `gitardo-cli`. The Function line returns `Result<FormatName, Outcome>`,
  since the read of the branches at a commit and a refusal are not questions. `branch.create` asks **Use the format**
  first; `worktree.create` still uses only formats without `${input:…}`, in UTC. Right?
- **Q334** — `branch.pane` is built as `views::branch::pane(state: &ReferencesState, ui)`: the state of the rail is
  that of `refs.tree`, so no `BranchesState` was made. Its top, over the filter box, names the branch checked out with
  the icon of a branch, or `detached at <short hash>`, and under it has **Create branch** and **Compare**; at the width
  the rail starts with, **Create branch** is only `+`, with its name as the tooltip, so that both fit. Both are
  disabled before the first commit. The narrow layout, with only dots and icons, has no top. The header names the
  branch checked out too, so the top says it twice. The buttons of the top do not wait for an operation running, as
  the header's **Branch** does. Is this the top the maintainer meant?
- **Q335** — `remote.manage` and `remote.add` are built now that the pull requests are read in the window: the first
  pick of `remote.manage` is a search (`QuestionKind::Search`, Q291), which finds a remote by its name or its URL;
  the lines about GitHub are tested against the test server of `github.load-pull-requests`. Renaming `origin` while a
  fork is the other remote makes the fork the main remote until `origin` comes back, as `github.detect-remote` says,
  and the pull requests are read from each in turn. Is a search the pick the card meant?
- **Q336** — `diff.edit` is not the editor of code of the File page laid over the page: the rows of a Diff page have
  fillers and folds that a text has not. Each side is one widget over the rows the list drew, which places the caret,
  selects and takes the keys, mapped to commands by the same function as the editor of code (`ui::key_commands`); its
  function is `edit_view(sides, ui)`, `sides` being the rows drawn. The bars of the folds stay above it. The caret
  does not blink, and **Paste** in its menu is greyed as in the File page (Q214). Is one widget per side right?
- **Q337** — The text a Diff page edits is that of the File page of the file; with no File page open, a File page out
  of sight holds it, kept while it has edits not saved or a Diff page shows the file, and **Open file** shows it.
  Each Diff page keeps a caret of its own, which the edits made elsewhere move. Closing a Diff page with edits not saved
  asks nothing: the edits stay, and the Changes page shows the file with its dot. Should closing ask, as the File
  page does?
- **Q338** — Until the diff is computed again, 200 ms after the last key, the rows follow each edit at once: a line
  edited loses its marks, a line added takes the change of the rows around it when both are of the same change, and
  the buttons of the gutter are not drawn. A diff read while keys are still typed is dropped, and the next one is
  read. Right?
- **Q339** — **Revert this change** in the window does what its plan says without running `diff.revert-change`: the
  lines of the change are replaced in the text of the side as one edit, the file is saved with `file-view.save`
  (`write <file>`), and `Ctrl+Z` brings the change back unsaved. The operation stays for the command line, which has no
  text to edit, and the card keeps its function. When the text is not the one the page shows, it says *The file
  changed since the diff was shown. Try again.* Is it right to leave both?
- **Q340** — `F4` and **Jump to source** need a caret: on a page where no line was clicked yet, `F4` does nothing.
  Should it open at the current change, or at the first line?
- **Q341** — `changes.unsaved` gives the paths as strings from the top of the working tree with `/`, as the rest of
  the Changes page does, rather than a type of path of its own. A file typed in is listed once git has said whether it
  ignores it, which it is asked on a worker when a file becomes or stops being unsaved and when the repository is read
  again; when git cannot say, none is left out. The editable side of the Merge page is not one of the editors yet, as
  it keeps its own text. Right?
- **Q342** — **Open all changes in one Diff page** opens every file of the list between `HEAD` and the working tree,
  as Q138 offered, rather than each with the pair of versions **Open changes** gives it: a Diff page keeps one pair for
  all its files, and this pair shows every change of a file, what is staged drawn dimmed, and lets the files be edited
  (`diff.edit`). The card says so now. Is one pair right, or should a Diff page take a pair for each file?
- **Q343** — **Edit** on a card of the review opens a box under the choices: an editor of code with no gutter, 3 to 12
  lines high, with **Use these lines** and **Cancel**; `Ctrl+Enter` and `Escape` work while it has the keyboard. One
  box is open at a time, and it closes with the page. The lines used are kept, like the other choices, by file and
  fingerprint while the window is open, and a choice is accepted when it is made, not when the page is opened again:
  after closing and opening the page, the choice is proposed again but waits to be accepted. Should a choice stay
  accepted across closing the page?

From the slice of the Tasks of the Activity drawer, which answers Q325 and builds `worktree-setup.command-steps`:

- **Q344** — A command of a new worktree is a step of its own, `Step::Task { command, directory, name }`, logged
  `run <command>` as `Run` is. In the window the engine runs a plan up to its first task and hands that task and the
  steps after it back (`Finished::Ran::waiting`, `TaskSteps::HandedOver`); a thread of their own runs them one after
  the other (`engine::TaskRunner`), with what they print sent to the window every 50 ms at most and the lines typed in
  the drawer given to the task running. `gitardo-cli` still runs them in place, unseen. What the plan does once it
  succeeded (its offers, `OpenWindow`) is held by the store until the last task exits with 0; meanwhile only its
  sentence is said, and the drawer opens on the tasks. A step after the tasks that fails, such as the external
  editor of **Open in worktree**, is said as the failure of a plan, with its own follow-ups. Is this the split the
  card meant?
- **Q345** — The **Tasks** column: the words **TASKS**, **waits**, **did not run**, **exit code `<n>`**,
  **stopped**, **could not start**, **Nothing printed yet**, **Stop** (with the tooltip "Stop this command; the commands
  after it do not run") and the box **Answer `<command>`, then press Enter**, which no card gave. It shows the last four
  tasks, keeps the last five runs of commands and the last 5,000 lines of each task, leaves out the colors and the moves
  of a terminal, writes a line again after a carriage return, and shows a line typed as a terminal would, followed by a
  line feed (`\n` on every system) to the task. The drawer is 380 pixels high while it shows the tasks, against 280.
  Are these the column and the words?
- **Q346** — The warning of a command that failed says **so the command after it did not run.** when one did not run,
  and ends at the worktree when none did, where the card's sentence says **the `<k>` commands**; a shell that could not
  start says **`<command>` could not be started in `<worktree>`: `<what the system said>`**. Right?
- **Q347** — On Windows a command of the user's, a task or a `Run` step, now runs as `cmd /S /C "<command>"` given as
  it is, since the quoting of an argument put a backslash before each of its own quotes, which `cmd` keeps. **Stop**
  kills the shell only, as cancelling a plan does: what the shell started, such as `node`, may outlive it, until the
  platform can kill a tree of processes. Should that come with this?
- **Q348** — The commands run only in a trusted folder, and no folder can be trusted yet (`Trust::NotTrusted` is
  always given to the features): in the window they never run until trusted folders are built (roadmap M8). The tests
  set the trust themselves. Should trusted folders be the next slice?
- **Q349** — Each task is among the activities while it runs, titled `Running <command> in <worktree>` with **A
  command of a new worktree, in Tasks** as its detail, so that the header and **What is running** show it; the table of
  `activity.describe-task` gains that row. Is that wanted?
From milestone M10 (Linux):

- **Q350** — The Linux part of `platform` declares the few functions of the C library it uses (`inotify_init1`,
  `inotify_add_watch`, `inotify_rm_watch`, `poll`) by hand in `crates/platform/src/linux/libc.rs`, as the Windows part
  does for its libraries, with the values of the flags of `x86_64`, `aarch64` and `riscv64`, instead of taking the
  `libc` crate. Is that right, or should `libc` be allowed for `platform`?
- **Q351** — Watching files: inotify watches one folder at a time, so the watcher adds a watch for every folder under
  the one watched when it opens (on the thread that asks, before the watcher's thread starts, so that nothing is
  missed), and one for each folder created or moved in, whose contents are then said as changed. Links to folders are
  not followed. A folder beyond `fs.inotify.max_user_watches` is left unwatched without a word, and after an overflow
  every folder is asked for again. Should the window say when folders could not be watched, or watch fewer folders
  (not `.git/objects`, not ignored ones)?
- **Q352** — High contrast is read with `gsettings get org.gnome.desktop.a11y.interface high-contrast` each time a
  window gets the keyboard back, as on Windows: a process started on the UI thread at each focus. The time of a double
  click is read once from `org.gnome.desktop.peripherals.mouse double-click` (400 ms without `gsettings`), its distance
  the usual 4 pixels. Is a process at each focus acceptable, or should the reading move off the UI thread?
- **Q353** — Credentials, until a Secret Service library is chosen: the file `credentials` in
  `$XDG_CONFIG_HOME/gitardo-desktop` (or `~/.config/gitardo-desktop`), mode `0600`, its folder made `0700`, one line
  per secret (name, tab, secret, with `\\`, `\t`, `\n`, `\r` escaped), written whole beside it and renamed into place.
  `platform` finds the folder itself, by the same rule as `app::settings::configuration_folder`, since it cannot use
  `app`. The settings page and **Choose a model** still say "the credential store of the system": the texts of
  `views` and `features` were not changed in this slice. Should they say, on Linux, that the secret is in a file, and
  should `app` give the folder to `platform` instead?
- **Q354** — Opening an address runs `xdg-open`, with a thread that waits for it so that no ended process stays
  behind. Revealing a folder, the terminal and the external editor are unchanged above `platform`: `xdg-open
  <folder>`, `x-terminal-emulator` (Debian and Ubuntu only) unless `terminal.external` is set, and `editor.external`.
  Should the default terminal try others (`gnome-terminal`, `konsole`, `xterm`) when `x-terminal-emulator` is not
  there?
- **Q355** — Clipboard, dialogs and fonts stay with the libraries, as built: `arboard` over X11, and on Wayland through
  XWayland, since its Wayland part is not built; `rfd` through the desktop's portal, falling back to `zenity`; the
  fonts of the system for the fallback read by `fontdb` from the usual folders, without the configuration of
  fontconfig. Is that enough for a first Linux release? *Answered in milestone M29*
  ([D75](#d75--gitardo-by-its-name-wayland-of-its-own-github-copilot-as-a-provider)): the clipboard speaks to the
  compositor's own on Wayland, through the Wayland part of `arboard` (`ext-data-control` or `wlr-data-control`), and
  to X11 as before where the compositor offers neither (Q1380); the dialogs and the fonts stay as built.
- **Q356** — Killing a process tree on cancel is not built on either system: `git` and the commands of the user are
  killed alone (`Child::kill`). On Linux the simplest way is a process group of its own for each command
  (`CommandExt::process_group(0)`) and a signal to the group, in `engine` and `git`. Should it come in a slice of its
  own, with job objects on Windows?
- **Q357** — The clippy of Rust 1.100, on Linux, asks for `map_or_default` where the code wrote
  `.map(…).unwrap_or_default()` (the pedantic `map_unwrap_or`), which the clippy of 1.99 on Windows does not; every
  such place was changed, in a commit of its own, and 1.99 accepts the change. The workspace now names its toolchain,
  1.99.1 with rustfmt and clippy, in `rust-toolchain.toml`, so that every system runs the same clippy; moving to a
  newer Rust is then a commit of its own, with what its clippy asks. Is that right?
- **Q358** — Tests that assumed Windows: the path of the temporary patch of `patch.apply` is quoted only on Windows,
  so its test finds it quoted or bare; the helper of the folder-links tests of `git` is for Windows only, as those
  tests are; the `pre-push` hook of an activity test is made executable, without which git on Linux does not run it.
  The tests of `platform` that open real windows, use the clipboard or watch folders, and the test of the demo window,
  run on Linux too, and return at once when there is no display (`DISPLAY`, `WAYLAND_DISPLAY`); on X11 a window never
  shown does not say the place it was given, so only Windows checks it. The tests of the window (`app/tests/places`)
  run git with the person's configuration, not the isolated one of `testkit`: on a machine whose git has no identity
  (as a fresh WSL) about twenty of them fail on "Committer identity unknown"; they pass with one. Should those tests
  isolate git as `testkit` does?
- **Q359** — Two snapshots differed on Linux by two pixels each, `commit-page-dark` and `pull-request-badge-dark`, at
  the right end of a pill whose corners are half its height. The cause: `tiny-skia`, when it clips a cubic curve at
  the edge of the mask it fills (a band of `fill_rounded_rect` that ends inside the curve of a pill, or the clip of a
  view that cuts one), finds where the curve crosses with `cos` and `powf`, which come from the system's C library and
  differ in the last bit between Windows's and glibc (checked: `mul_add` and `sqrt` agree, `cos`, `sin`, `powf` and
  `ln` do not). `render` now never lets the library clip a curve: the area a mask is rasterized over grows until no
  curve crosses its edges, and only the pixels wanted are kept. The pictures are then the same on both systems, and
  nineteen snapshots changed by a few anti-aliased pixels at rounded corners (at most 85 pixels, at most 16 levels of
  a channel), re-recorded once and looked at: `commit-page-dark`, `commit-page-light`, `commit-page-head-light`,
  `pull-request-badge-dark`, `gallery-light`, `gallery-dark`, `gallery-high-contrast-light`,
  `gallery-high-contrast-dark`, `gallery-light-2x`, `gallery-dark-2x`, `gallery-over-light`, `activity-dark-2x`,
  `confirmation-dark-2x`, `dialog-dark-2x`, `drag-dark-2x`, `find-dark-2x`, `menu-dark-2x`, `picker-dark-2x`,
  `pull-dark-2x`. Is growing the area right, rather than turning the curves into lines in `render` before filling?
- **Q360** — `platform::utc_offset`, which came with `branch.name-from-format` while this slice was built, has a
  Windows part only: on Linux `${date}` in the names of new branches is counted in UTC, as Q333 says for every other
  system. Answered by the lead: the Linux part is built so, declaring `localtime_r` of the C library and reading
  `tm_gmtoff`, the same on glibc and musl; macOS still counts in UTC.

From the slice of the trusted folders, which answers Q348 and builds `trust.is-trusted`, `trust.ask` and
`trust.manage`:

- **Q361** — Trusting a folder trusts every folder in it, and the folder checked is that of the repository the
  operation runs in, as the window shows it. A worktree in `${repo}.worktrees` is beside the repository, not in it, so
  a window that shows it is asked about it on its own, although it shares the repository's git folder. Its checkout
  may hold another `.gitardo/settings.json`, from a branch someone else wrote, which is why it was left so. Should a
  worktree be trusted with the main worktree of its repository?
- **Q362** — The commands of the user's own settings file are held back in a folder not trusted too, as
  `worktree-setup.command-steps` said before (**in a trusted folder only**); the question then says they come from
  **your settings**. The folder does not ask for those: should the user's own commands run without asking?
- **Q363** — What else a folder asks for: among the settings a repository's `.gitardo/settings.json` may set, only
  `worktrees.setupCommands` runs a program, and it is the only one held back. Others act on what the repository says
  without running anything of its own: `worktrees.folder` (where new worktrees go, possibly outside the repository),
  `worktrees.linkFolders` and `worktrees.copyFiles` (links and copies of what git ignores, into the new worktree only),
  and `submodules.updateOnCheckout` (git fetches the submodules from the URLs of `.gitmodules`, as `git clone
  --recurse-submodules` would). `editor.external` and `terminal.external` run programs but are read from the user's file
  only, and git's hooks are git's (a clone gets none, and `core.hooksPath` is not cloned). The rest (`readOnStartup`,
  `graph.pageSize`, `branches.format`, `branches.inputs`, `pull.rebase`, `pull.autostash`, `cherryPick.recordOrigin`)
  run nothing. Should `worktrees.folder` from the repository's file be held to a folder beside the repository, or
  `submodules.updateOnCheckout` from it be asked, until the folder is trusted?
- **Q364** — The answer is kept in `state.json` under `trustedFolders`, a list of the folders as the system writes them,
  never cut as the recent ones are (this branch has no `11-data.md`: the module comment of `app::persisted` names the
  key, and the cards say it). The folder is trusted by a follow-up, `FollowUp::TrustFolder`, among those of the plan on
  success and on failure alike, which the window carries out as soon as the operation ends, before what follows the
  plan waits for its tasks; **Trusted folders…** takes folders out with `FollowUp::ForgetTrustedFolders`. A plan shown
  by `commandPreview` and not run trusts nothing, nor does backing out of a later question. Should the folder be
  trusted as soon as the question is answered instead?
- **Q365** — `trust.ask` is a function of `features` that the operations making worktrees call through
  `worktree-setup.command-steps`, `ask(context, answers, asked) -> Result<Trust, Box<Outcome>>`, not an operation of its
  own: its card says **Operation** with a note, and it is not among `OPERATIONS`. Is that the kind it should have?
- **Q366** — **Trusted folders…** is in Quick search only: a pick of the folders trusted, each ticked, in the order they
  were trusted; with none unticked it says **The trusted folders are unchanged.** The Settings page, which lists the
  settings of the files, has no section for them, and no command trusts a folder before something would run in it.
  Should the Settings page list them, and should **Trust this folder** be offered in Quick search?
- **Q367** — Each window reads `state.json` when it starts and writes it whole, as for the other keys: a folder trusted
  in one window is not trusted in another window already open until that one starts again, and the window that writes
  last wins. Is that enough?
- **Q368** — `gitardo-cli` is given no trust, so in a folder with commands it asks **Run the commands for new
  worktrees?**, answered with `trust-folder=trust` or `trust-folder=not-now` like any question, and prints
  `Trust <folder>` for the follow-up without keeping it. Right?

From milestone M11 (macOS):

- **Q369** — The macOS part of `platform` is written without a Mac: it is checked by `cargo fmt` and by clippy with
  `-D warnings` for `aarch64-apple-darwin`, from Linux, over `platform` and every crate that does not need `ring`
  (all but `tls`, `http`, `engine` and `app`, whose build compiles C with the compiler of Apple). None of it has run,
  its own tests included, and nothing links it. The roadmap keeps M11 open until `cargo xtask check` passes on a Mac.
  Should the code stay on the branch until then, or wait for a Mac to be written against?
  *Answered by [D48](#d48--macos-on-github-actions)*: the code stayed, and the pipeline runs `cargo xtask check` on
  macOS and builds both targets of the Mac; its run of 7d01480 (2026-11-15) passed on all three systems, which closes
  M11.
- **Q370** — As on Linux, the libraries of the system are declared by hand, one file each: `CoreFoundation` (strings,
  arrays, dictionaries, bytes, `CFRelease`), `CoreServices` (`FSEvents`), `Security` (the keychain), `libobjc` (with
  `AppKit` linked for its classes) and `libSystem` (`localtime_r`, the queues of `libdispatch`). The `objc2` crates are
  in the build already, through `winit`, `arboard` and `rfd`, but are not used directly. Should `platform` take
  `objc2-app-kit` and `objc2-core-foundation` instead ([D22](#d22--libraries-with-judgment))?
- **Q371** — Watching files: one stream of `FSEvents` per folder, each file said (`FileEvents`), a change alone said at
  once (`NoDefer`), with a latency of 50 ms, on a queue of `libdispatch` of its own whose callback sends the changes to
  the thread of the folder. The stream keeps what it sends to through its `retain` and `release`, so that a callback
  late after the watcher is dropped sends into nothing. A folder whose times alone changed is left out, as Q103 says.
  The paths start with the folder as the system writes it (`/private/var` for `/var`), and are given back from the
  folder asked. Is a stream per folder right, rather than one stream for every folder of the window?
- **Q372** — Credentials: a generic password of the keychain of the user, of the service `Gitardo Desktop`, whose
  account is the name of the secret; writing updates the item, and adds it when there is none. macOS asks the user
  whether a program may read an item that another program, or another build of the same one, wrote: a build that is
  not signed may be asked about on each new build. The program is a plain binary: no `.app` bundle, `Info.plist`, icon
  or signature is made. Should packaging for macOS come with this milestone or with the first release there?
- **Q373** — High contrast is `accessibilityDisplayShouldIncreaseContrast` of `NSWorkspace`, read at each focus as on
  the other systems; the time of a double click is `doubleClickInterval` of `NSEvent`, read once (500 ms when it says
  nothing usable between 1 and 5000 ms); a notch of the wheel is 3 lines, as on Linux. Opening an address runs `open`,
  with a thread that waits for it, the same code as `xdg-open` on Linux now. Revealing, the terminal and the external
  editor are unchanged above `platform`. Is that enough?
- **Q374** — Tests: the tests of the clipboard and of watching folders run on macOS too; those that open windows
  (`platform/tests/window.rs`, `app/tests/demo`) do not, since `AppKit` runs the event loop on the first thread of the
  program only, and the tests of Rust run on threads of their own. Should those run on macOS in a test binary of their
  own without the harness (`harness = false`), whose `main` runs them on the first thread?

### Of the extension, Q375 to Q392

- **Q375** — The glossary's **branches shown** is `Scope` in the code and "filter by branch" in the README, while `Filter`
  in the code is the search. Which word wins, in the code and on screen? Nothing is renamed until this is answered.
- **Q376** — **Operation** means both what Gitardo runs (`GitOp`, **Undo Last Operation**) and what git has under way
  (`Operation`, the banner). Keep both, with *operation under way* for the second, or rename one?
- **Q377** — Why is there no Prettier in the project, when the code is laid out as Prettier lays it out? (D34)
- **Q378** — `npm run check:docs` needs Python, which the project does not otherwise need, so it is not part of
  `npm test`. Keep it apart, port the check to a Vitest test, or add it to `npm test` and require Python?
- **Q379** — The private channel for reporting a vulnerability in [SECURITY.md](../SECURITY.md): an email address, or
  GitHub's private vulnerability reporting on the repository?

The questions the cards raised, each naming the cards it would change:

- **Q380** — Staging, unstaging and discarding one hunk are built (`changes.stage-hunk`) but no view offers them. Offer
  them, or remove the code?
- **Q381** — Amending a commit already pushed asks nothing and says nothing, while rewording, squashing and splitting one
  warn. Should the amend warn too? `commit.amend`, `rewrite.pushed-warning`.
- **Q382** — Is reverting one change in the Flow Diff a discard, to be asked first as the README's list asks before
  discarding? And should discarding there take the file back to `HEAD`, as the Changes view does, rather than to the
  index? `changes.discard`, RS16.
- **Q383** — Deleting a branch whose upstream is another local branch: should it offer to delete the upstream too, as
  it does for a remote branch? `branch.delete`.
- **Q384** — A rebase onto a branch, and a pull with `--rebase`, rewrite the commits not yet pushed and ask nothing. Is
  that the intended line between `confirm` and nothing? `rebase.onto`, `sync.pull`.
- **Q385** — Undo after a fixup leaves the `fixup!` commit when the autosquash stopped, and a fixup of a pushed commit
  does not warn. `rewrite.fixup`, `undo.last`.
- **Q386** — The rebase editor runs without `--autostash` and without the warning for pushed commits that the other
  rewrites have. On purpose? `rebase.editor`, `rewrite.pushed-warning`.
- **Q387** — The menus offer merge, rebase, cherry-pick and revert while an operation is under way, and git refuses.
  Hide them instead? `merge.into-current`, `operation.banner`.
- **Q388** — What should **Undo** do right after **Abort**? Today it takes back whatever the reflog shows last.
  `operation.abort`, `undo.last`.
- **Q389** — The review reads the conflicts of at most 200 files; what does the user see of the others?
  `conflict.files-read`, `conflict.review-files`.
- **Q390** — **Sync** of submodules acts on all of them, while the other submodule entries act on one. `submodule.sync`.
- **Q391** — Stashes are named to git by position (`stash@{n}`); one pushed in a terminal between reading and running
  moves the others. Name them by their commit instead? `stash.apply`, `stash.pop`, `stash.drop`.
- **Q392** — The message drafted by the language model is not shown as running, and a message typed in the box is kept
  only once the Changes view has been opened. `commit.draft-message`, `commit.box`, `activity.track`.

### Of the transition to one engine, from Q393

Raised while writing [transition/](transition/README.md). Each has a recommendation; Q393 to Q395 were answered at the
start of stage 1, as recommended.

- **Q393** — How is `platform` split, so that `engine` and `gitardo-engine` link no window library? `engine` uses only
  `link_folder` and the three functions of the credential store (`crates/engine/Cargo.toml`). Recommended: a new crate
  `system` with those, which `platform` and `engine` both use, since a Cargo feature `window` of `platform` would make
  the edges of the picture depend on features, which `cargo xtask check` does not read. *Answered in stage 1*: the
  crate `system`, which also holds the bindings of `kernel32.dll` and of `CoreFoundation` that `platform` shares.
- **Q394** — The framing of the messages: `Content-Length` headers, as the Language Server Protocol, or one JSON per
  line? And does the extension take `vscode-jsonrpc` for it? Recommended: the headers, written in a few lines of the
  extension's own, no new package. *Answered in stage 1*: the headers, written by hand on both sides.
- **Q395** — Where do `history_of` and `commits_request` (`crates/app/src/store/timeline/mod.rs`) and the reading of
  the settings (`crates/app/src/settings/read.rs`) go, so that the server uses them? Recommended: into `engine` for the
  history, and a crate `settings` for the reading of the settings, which the window uses from there. *Answered in
  stage 1*: `engine::timeline` holds `TimelineRequest`, `history_of` and `commits_request`; the crate `settings` holds
  the files, the keys, the `Lookup` of the two files and `feature_settings`, and the window reads its own settings
  (the theme, the fonts, the switches of the timeline) with them.
- **Q396** — Trust inside VS Code: the desktop asks before running what a folder's `.gitardo/settings.json` asks
  (`trust.ask`); under the extension the settings come from VS Code, which has workspace trust. Recommended: the
  extension sends `trust: "vscode"`, and the engine runs the setup commands of a worktree only in a trusted workspace,
  asking nothing of its own ([W5](transition/04-differences.md#w5-who-decides-that-the-setup-commands-may-run)).
- **Q397** — The Commits view of the extension (`Repo.branchLog`) has no read in the engine. Recommended: a card
  `branch.read-log` in the desktop first, made of `graph.read-commits` and `graph.unpushed`, and a view of it in the
  desktop only if it earns one. *Answered in stage 5*: the card `branch.read-log`, a read of the engine
  (`git::read::branch::read_log`) with the format of `graph.read-commits` and git's own count of what is not pushed;
  no view of it in the desktop yet.
- **Q398** — Three reads are done in `crates/app` and not in the engine: the common git folder of a worktree, the
  message git prepared (`SQUASH_MSG`), and the diff given to the AI for a commit message. Recommended: a Read card for
  each in the engine, the window using them from there. *Answered in stage 5* for the first two: the cards
  `repo.common-folder` and `commit.prepared-message`, which the extension reads with `read/…`; the window still reads
  both itself (`repository_watch.rs`, `operations.rs`) until it is moved to them. *Answered in stage 4, area 6* for
  the third: the card `commit.read-draft-diff`, which the window's draft uses and the engine reads for
  `read/commit.draft-message`.
- **Q399** — A feature that writes a setting under the extension (`worktree-setup.save`, the toggles of the graph):
  recommended a new follow-up `WriteSetting { key, value, target }` that the window carries out by writing its
  `settings.json` and the extension with `WorkspaceConfiguration.update`, in place of the steps that write the file.
  *Partly built in stage 4, area 6*: `FollowUp::WriteSetting { key, value }`, without `target` (the user's settings),
  left by `ai.choose-model` only under the extension (`uses_host_models`); the window still writes its file there,
  and the other features wait. *Built in M48*: `target` (the workspace folder, the workspace file or the user), which
  `worktree-setup.save`, `worktree-setup.remove-from` and the four entries of the Explorer leave under the extension in
  place of their steps; the extension writes each with `WorkspaceConfiguration.update`, shows it first under `all`
  and logs it. The toggles of the graph are the extension's settings still.
- **Q400** — The extension's `gitardo.conflicts.aiModel` and `gitardo.conflicts.aiEffort` against the desktop's
  `ai.model` and `ai.effort`. Recommended: the extension keeps its keys and sends them as `ai.*`; a `gitardo.ai.*`
  pair only if a second use of AI needs another model.
- **Q401** — The extension has `gitardo.worktrees.branchFormat` and `gitardo.worktrees.inputs` beside
  `gitardo.branches.format` and `gitardo.branches.inputs`; the desktop has only the second pair. Recommended: the
  engine reads the worktree's pair first for a new worktree's branch, and the desktop gets the two keys.
- **Q402** — Reverting one change of a diff: the engine writes the file (`diff/revert_change.rs`), the extension edits
  the open document so that Ctrl+Z works and edits not saved are kept
  ([A5](transition/04-differences.md#a5-revert-one-change-in-a-diff)). Recommended: under the extension the plan
  gives the new text in a follow-up and the extension applies it to the document; the engine only checks that the
  change is still where it was shown.
- **Q403** — Undo right after an operation it cannot take back, and Undo while an operation is stopped
  ([D7, D8](transition/04-differences.md#d7-undo-takes-back-the-operation-before-one-it-cannot-see-on-both-sides)).
  Recommended, before stage 3: the journal records that the last plan cannot be undone until `HEAD` moves, and
  `undo.last` refuses while a merge, rebase, cherry-pick, revert or patch is stopped, but for a squash merge and a
  resolution of conflicts.
- **Q404** — The engine's log keeps neither git's output under a step that succeeded nor what was given on standard
  input ([D11](transition/04-differences.md#d11-the-log-keeps-no-output-of-commands-that-succeeded-nor-what-was-given-on-standard-input)).
  Recommended: log both, the output at `info` (push hints and autostash messages are read there), the input at
  `debug`.
- **Q405** — After git refuses to delete a branch or remove a worktree, the engine offers **Delete anyway** and
  **Remove anyway**, while the extension asked the forced variant at once, and the engine's `submodule.deinitialize`
  still asks at once (B3, W7). Recommended: the engine's offer after the failure, for all three.
- **Q406** — The lanes of the graph: computed by the webviews from the rows (`src/shared/graph.ts`), or sent with the
  rows by the engine, which has the same derivation for the window? Recommended: the webviews until stage 7, then
  measured both ways on the large repository.
- **Q407** — A comparison narrowed to a path counts, in the engine, only the commits that change it, and asks no merge
  when one side has none; from the working tree in **Since they diverged**, the engine compares the files with the
  other side, the extension from the merge base
  ([R7](transition/04-differences.md#r7-a-comparison-narrowed-to-a-path-or-from-the-working-tree-since-they-diverged)).
  Recommended: what the extension does, and `compare.read-sides` changed to it; until then the extension reads those
  two cases in TypeScript. *Taken as recommended in stage 10, to be confirmed: `compare.read-sides` counts the whole
  sides and compares the working tree from the merge base, and the extension reads every comparison from the engine.*

### Of the repository tabs, from Q408

Questions of milestone M12 ([D50](#d50--repository-tabs-and-what-each-repository-keeps)), with their cards.

- **Q408** — A sign on each tab for what waits there: how many files changed, the commits to pull and to push, a
  conflict or an operation stopped half way (`repo.tabs`). Proposed to the maintainer, not decided; nothing of it is in
  the cards until it is.
- **Q409** — Operations in several tabs at the same time: each repository already has its engine on a thread of its
  own in `gitardo-engine`, but the window has one Command log, one Undo and one dialog at a time
  (`repo.switch-tab`). Recommended: one at a time in M12, as the card says, and asked again once it is used.
- **Q410** — How much a window may keep: eight tabs of large repositories with many pages of commits each. Recommended:
  everything, measured by `cargo xtask perf` with eight tabs of the large repository; if it is too much, the commits
  beyond the first page of a tab not shown for ten minutes are dropped and read again when it is shown.
- **Q411** — Moving a tab by dragging it, and moving it into a window of its own (`repo.tabs`). Recommended: dragging
  within the island in M12 if it costs little, no moving between windows.
- **Q412** — In the extension, where each webview keeps what a repository showed (`repo.keep-open`): in its own state
  (`vscode.setState`), by the folder of the repository, or in the extension host. Recommended: each webview, in memory,
  by folder, the host keeping only the message of the Changes view. Built so in phase 6 of M12, the host keeping as
  well, as the controller kept before for the repository shown, the state the views were last sent, what the graph
  was narrowed to and how far it was read.

### Of the branch rail's own filter, from Q413

Questions of milestone M13 ([D51](#d51--the-branch-rail-has-a-filter-of-its-own)), each built with the reading given
until the card says otherwise.

- **Q413** — `refs.listed`: **Current** lists the branch checked out and its upstream, as the card says, and
  **Upstream** the same, since nothing reads the branch a branch was made from. The ticks of the list under **Current**
  are those of `filter.tick`: the branch checked out alone. Is a branch's base to be read for **Upstream**?
- **Q414** — `refs.listed`: with every branch ticked gone, the rail lists everything, as `filter.remember` does for the
  timeline; what is kept is not written again at a read, only when the choice changes. Is that the reading?
- **Q415** — `refs.scope-line`: the line says what `filter.label` says, `Local branches`, where the card's example has
  `Local`. The **Tags** list is left out while the filter of the rail lists no tag, as a remote list with no branch
  listed is (Q71); stashes, worktrees and submodules are always listed.
- **Q416** — `refs.list-filter`: **Show local branches**, **Show remote branches** and **Show tags** are three check
  boxes at the bottom of **Branches listed**, where the timeline's list had **Filter the list of branches too**, greyed
  out as `filter.kinds` says, with **Chosen in the filter** as their tooltip. The button is the funnel alone, at the end
  of the line that names the branch checked out, and its tooltip is `Branches listed in the branch rail: <label>`.
  `branches.followGraphFilter` stays on the settings page, said to be no longer read.

### Of milestone M14, from Q417

Questions of milestone M14 ([D53](#d53--pages-beside-the-inspector-a-bottom-panel-the-icons-of-lucide-islands-in-the-extension)),
each built with the reading given until the card says otherwise.

- **Q417** — `terminal.view`: which library. Recommended: `alacritty_terminal`, which has the parser, the grid, the
  scrollback, the selection and the pseudo-terminal of each system (ConPTY on Windows), and is kept up with Alacritty;
  its types stay in a crate `terminal` of its own (R1.6), which `app` uses. Else `portable-pty` for the processes and
  `vte` for the parser, the grid written here.
- **Q418** — `panel.bottom`: are the terminals the repository tab's or the window's? Recommended: each repository tab
  has its own, started in its folder (D50: what is under the tabs is the tab's); the panel being open, its height and
  the tab chosen in it are the window's.
- **Q419** — `diff.beside-inspector`: a Diff page opened from the inspector shows the commit selected when it was
  opened; selecting another commit in the inspector is not possible while the timeline is not shown. Recommended:
  **Timeline** in the trail, or `Escape`, brings the timeline back with the same commit selected, and the page stays
  in `Ctrl+Tab`.
- **Q420** — `graph.icons`: the icons of Lucide are drawn at 24 units with a stroke of 2. Recommended: drawn at 16
  logical pixels, the stroke scaled to 1.5 so that they keep the weight of the text beside them, and the outlines
  turned into paths once, when the program starts.
- **Q421** — `terminal.view`: the card reads `editor.fontFamily` and `editor.fontSize`, which Gitardo Desktop does not
  have. Built: the terminal is drawn in the font of code, `font.code` at the size `font.size` gives code, as every
  other place that shows code.
- **Q422** — `terminal.view`: no italic and no bold of the font of code is drawn by the window yet. Built: italic text
  is drawn upright, and bold text is drawn twice a hair apart, which makes it heavier without changing its width.
- **Q423** — `terminal.view`: `Ctrl+V` pastes, as it does in every input of the window, rather than going to the
  shell; `Ctrl+Shift+V` pastes too, there and in the inputs.
- **Q424** — `terminal.view`: **Kill the terminal** on the last terminal of a repository tab hides the panel, as the
  Terminal tab would start another at once otherwise.
- **Q425** — `terminal.view`: the wheel over a program that draws on the second screen (a pager, an editor), which has
  no scrollback, sends it the up and down arrows, three lines for a turn; elsewhere it scrolls into what was printed
  before. On Windows the acceptance line of `tput cols` is checked with `[Console]::WindowWidth`, which PowerShell
  reads from the same size.
- **Q426** — `panel.bottom`: the tabs of the panel are text buttons. Once the icons of Lucide came (`graph.icons`),
  **Terminal** in the bar of views draws `square-terminal`, **Hide the panel** `x`, **New terminal** `plus` and
  **Kill the terminal** `trash-2`, as the table says.
- **Q427** — `diff.beside-inspector`: which file is the next one for `Alt+Down` while the files are laid out as a
  tree, and what `Escape` does while the Activity drawer is open. Built: the order the inspector shows them in, files
  of folded directories included, then the untracked files of a stash; from a page of all the files, the first.
  `Escape` closes the drawer first, as it did, and brings the timeline back once it is closed.
- **Q428** — `diff.beside-inspector`: a file of more than 100,000 lines clicked while the page beside the inspector
  already shows another. Built: the page is open, so the file is shown as one with too many differences, as `F7`
  going from file to file shows it, rather than asking; only the first file of the page asks.
- **Q429** — `file-view.beside-files`: the narrow layout of the Files page. Built: below 700 logical pixels, where the
  inspector goes over the timeline, the File page takes the whole page; a file that has its own page already is shown
  beside the tree too and keeps its page.
- **Q430** — `graph.icons`: a button that opens a menu below it (the arrow of **Sync**, the list of a repository tab,
  the mode of the search box, the action of a step of a rebase) had the chevron down, which the table gives to a row
  unfolded. Built: `chevrons-up-down`, a line of its own in the table; the arrow of an entry of a menu that opens a menu
  to the side keeps `chevron-right`, read as folded: more inside, shown when opened.
- **Q431** — `graph.icons`: buttons and marks the table did not have, each given a line: **Accept the changes that need
  no choice** of the Merge page `check-check` (the card's two ticks), **Stop drafting the message** `circle-stop` (it
  had the cross of closing), **Open in external editor** `external-link`, **Take incoming** and **Take current** of a
  file in conflict `circle-arrow-down` and `circle-arrow-up` (two plus signs side by side could not be told apart; the
  arrow of the comparison page that takes a file into the working tree is the incoming one), the grip of a step of a
  rebase `grip-vertical` (it had the three dots of More), the banner of a bisect `binoculars` (it had the magnifying
  glass of Search), a submodule not initialized `circle-dashed` (it had the minus of Unstage), and **Show the base** of
  the Merge page `git-fork` (it had the clock of Recent).
- **Q432** — `graph.icons`: the proposals of the Merge page come from the rules or from the AI, and **Use what is
  proposed** of the worktree setup from what Gitardo found. Built: all draw `sparkles` with the messages the AI drafts,
  one meaning, made for you, to look at before taking it; the wand stays what the rules resolved, in the Changes view
  and in the review. Else the proposals of the rules a wand and those of the AI sparkles, which the button that accepts
  all of them at once cannot say.
- **Q433** — `graph.icons`: some lines of the table share a meaning with an entry of the bar of views, and are built as
  one: the Changes view and opening the changes of a file `file-diff`, the Compare view and Compare
  `git-compare-arrows`, the Activity view and what is running `activity`; **Show in the timeline** draws the Timeline's
  `git-graph`. A submodule added and not committed draws the pencil, the sticky name of a branch its branch, the button
  that shows or hides the branch rail the branch, and the funnel of the blame (ignore whitespace) stays. The box that narrows the branch rail by name keeps the magnifying
  glass: typing a name is a search, and the toolkit makes a box with it a search box for the screen reader. The person with
  a pen of the blame of a file is filled while the blame is shown, in place of the closed eye.
- **Q434** — `graph.icons`: Q420 asks for the outlines turned into paths when the program starts. Built: each outline
  is read into paths the first time its icon is drawn and kept with the icons rasterized, which is once for the
  program without reading the 79 files before the first frame; a test reads all of them. The path data is parsed with
  `svgtypes` (MIT or Apache-2.0, kept up with `resvg`), which turns its arcs into curves.

### Of milestone M15, from Q435

Questions of milestone M15 ([D54](#d54--the-timeline-is-read-by-one-git-log-as-it-prints)), each built with the
reading given until the card says otherwise.

- **Q435** — `graph.read-commits`: where one read stops. Recommended: at 100,000 commits, whatever `graph.pageSize` is,
  so that a history of that size is walked once and a tab keeps some 25 MB of rows at most before it is scrolled
  (Q410); past it, each read from the last commit with `--skip` lists 100,000 more.
- **Q436** — The protocol: how the extension gets the pages. Recommended: the request `read/graph.read-commits` takes
  `stream: true` (a field added, version 1.8); the engine sends `read/graph.rows { read, rows: Row[] }` for each page
  as it is read, `read` the id of the request, and answers the request with `{ rows: [], hasMore }` once its read ends,
  at the end of the history or at 100,000 commits. `$/cancel` stops it as any read. Without `stream`, the read answers
  as today, for an older extension.
- **Q437** — `repo.watch-hidden`: a tab not shown reads its history again when a reference moves in it. Recommended:
  it reads its first page only, and the rest once it is shown, so that eight tabs do not walk eight histories at once.
- **Q438** — `graph.load-more`: the bar along the top of the list ran while a page was read. Recommended: it runs
  until the first page of a read is there; while the rest is read, the last row says **Loading more commits…**, as it
  does while there are more.
- **Q440** — `graph.read-commits`: a stash whose date puts it among the commits of a page, made on a commit of a
  later page, would be placed where all the commits read at once put it only once its commit is read. Built: the page
  waits, and is given with the stash once its commit is read, or without it when the read ends without it (the stash
  is made on a commit the history shown does not have). Pages stay of `graph.pageSize` commits otherwise; a page held
  so is given with the next.
- **Q441** — `graph.lanes`: a page added under the timeline is laid out alone from the lanes under the row above it,
  but folding a merge (`graph.fold-rows`) can move rows of earlier pages, and which merges can be folded and which
  commits are not pushed depend on the commits further down. Built: with any merge folded, the timeline is laid out
  whole at each page, as before; with none, the lanes, the tips of the lines, the rows of each commit and the lines
  between days and months of the new rows are worked out alone, and the merges that can be folded and the commits not
  pushed again over all the rows, which costs a walk of the rows but no layout.
- **Q442** — `repo.schedule-reads`: which reads keep the commits when the history is the same. The card names those
  that read them again (**Refresh**, a filter, a search, the branches shown, the next page). Built: a change of a file
  of the working tree or of the git folder, a file saved or made by Gitardo, the focus and the end of an operation keep
  them; the settings and a repository chosen read them again, since they can change what is listed. The history is the
  same when the commit checked out, the branches, the remote branches, the tags and the stashes point where they did,
  and the arguments of `git log` are the same.
- **Q443** — `graph.read-commits` in the engine of the extension: the state its last `repo.read-state` read can be
  older than the repository when a reference moved since and the extension has not read the state again. Built: the
  engine keeps the state of every read of the state of a repository opened (asked, after an operation, after the
  changes it watches), the same state `journal/last` checks Undo against, and the reads of the graph
  (`graph.read-commits`, `graph.read-position`, `search.read-matches`) take it; only a repository whose state was not
  read since it was opened, or since an operation ended, asks git. The extension reads the state after each change it
  sees, before the commits.
- **Q460** — `repo.watch-changes`: when the files of a burst are asked of git. Built: a second after the first of them
  changed, the delay of a file of the working tree, every file changed until then is given to one
  `git check-ignore -z --stdin`; the read the others ask for starts as soon as git answered, since their second is
  over. The files that change while git is asked wait for the next question, a second after the first of them; a read
  that starts meanwhile, for any reason, sees them, and they are not asked. When git cannot answer, every file asked is
  taken as one it does not ignore. The Activity drawer says the question as **Asking git which files it ignores**, as
  it says the files not saved of the Changes page.
- **Q461** — `repo.watch-changes`: a tab not shown (`repo.watch-hidden`) is still marked out of date by a change to a
  file git ignores or to a nested worktree, and read once it is shown. Built so: asking git for each tab not shown
  would start a git for each burst of each tab, for a read that waits until the tab is shown anyway.
- **Q462** — `repo.read-state`: what tells that something changed in the git folder of another worktree. Built: the
  size and the time of change of each file at the top of its own git folder (`HEAD`, `index`, `ORIG_HEAD`,
  `MERGE_HEAD`…), of those of `rebase-merge`, `rebase-apply` and `sequencer`, and of `logs/HEAD`, leaving out the
  `.lock` files and the socket of the file system monitor; a worktree whose git folder cannot be read is counted every
  time. **Refresh** and choosing a repository count every worktree again. In the extension, version 1.8 of the
  protocol says it with `refresh` on `read/repo.read-state`; `repository/open` counts every worktree (phase 9 of M15).
- **Q463** — `repo.watch-changes`: from when the minute of the focus is counted. Built: from the end of the last read
  of the repository shown, whatever asked for it, kept by the window for each folder read, so that a tab shown again
  after a minute is read when the window gets the focus; a repository never read asks for a read. A change missed
  while the window was minimized is forgotten by the next read that starts, whatever asked for it.
- **Q520** — `repo.watch-changes` in the extension: what stands for the window minimized, whose changes are read when
  it gets the focus. Built: no view of Gitardo open (the graph, the Source Control views, a tab of Gitardo), since VS
  Code says nothing of its window being minimized; a change then marks the repository, and VS Code getting the focus
  reads it, as a change missed does in the desktop.
- **Q521** — `graph.load-more` in the extension: how often the pages a read adds are sent to the views. Built: those
  that come within 150 ms of the first together, and the last at once, with only the rows the views do not have; a
  page each time would draw the graph again for each of the 56 pages of a history of 56,000 commits.
- **Q522** — `graph.read-commits` in the extension: what the controller's cancel stops. Built: the wait for the first
  page of a read; once a page came, the read goes on in `EngineGraph` until it ends, another history is asked for, or
  another repository is shown, so that a read of the state that another takes the place of does not throw away the
  commits read.
- **Q523** — the name of the read that says which files of a burst ask for a read. Built: `read/repo.watch-changes`,
  after the card whose behavior it is, with `{ paths }` asked like `read/changes.read-ignored`; a request, not the
  notification `repository/changed`, since the extension reads the state itself and only asks whether a read is due.


### Of milestone M16, the settings page and one lane, from Q480

Questions of the phases of milestone M16 that make the settings page and all commits on one line
([D55](#d55--the-settings-page-in-sections-in-the-middle-of-the-window)), each built with the reading given until the
card says otherwise.

- **Q480** — `settings.sections`: the icon of each section. Built: **General** the gear of Settings, **Appearance**
  Lucide's `palette` (a meaning added to the table of `graph.icons`), **Timeline** `git-graph`, **Branches**
  `git-branch`, **Pull and commits** `git-commit-horizontal`, **Worktrees** the worktree's, **Files and blame** the
  person with a pen of the blame, **AI and conflicts** the sparkles of what the AI drafts, **Terminal and tools** the
  terminal's; each draws the same thing it draws elsewhere.
- **Q481** — `settings.reveal`: the card gives `scroll_to(rows, place, list_height) -> f32`, but the place of a row
  depends on the height of its description wrapped to the width of the list, which the rows alone do not know. Built:
  `scroll_to(layout, place, list_height, rows) -> Option<f32>`, from the list laid out for the width of the frame;
  nothing when the list does not show that place.
- **Q482** — `settings.sections`: the name of a section near the end of the list cannot reach its top. Built: when
  the list is scrolled to its end, the section last asked for is marked while its name is in sight; otherwise the
  section whose name was last scrolled past, and **General** at the top.
- **Q483** — `settings.edit`: the card's table has no control for `branches.inputs`, a list of objects, nor for
  `ai.provider` and `ai.effort`, whose values the card lists. Built: `branches.inputs` is a field of its JSON, written
  only when it is JSON; `ai.provider` and `ai.effort` are fields whose placeholders say their values, since an empty
  value means something for both.
- **Q484** — `settings.edit`: `fileBlame.age.oldAfterDays` has no range in the card. Built: from 1 to 36,500 days,
  as `settings.read` takes it.
- **Q485** — `settings.edit`: **Add** under a list of strings writes the list with an empty entry, which its field then
  fills; an entry left empty when its field loses the focus is taken out, so that no empty pattern stays in the file.
  A list or the table of `identities` is drawn under the key of its row, across the row, since a column of 280 logical
  pixels holds neither.
- **Q486** — `settings.reset`: ↺ is named `Back to the default: <title>` for the screen reader and its tooltip, and
  draws `undo-2`, the icon of what goes back to how it was.
- **Q487** — `settings.edit`: **User** and **Repository** are tabs for the screen reader too, a role the toolkit did
  not have; each row of a setting is a group named by its title, selected while it is marked, so that the row
  `settings.reveal` marks is said and can be tested. While no repository is shown, the page shows **User** whatever tab
  was chosen before.
- **Q488** — `settings.reveal`: **Open Settings: <title>** empties the search of the page when something is typed in
  it, and shows **User** when **Repository** is shown and the setting is not one its file may set, since the setting
  would not be listed otherwise. Its entries come after the commands of Quick search, the sections first.
- **Q489** — `graph.one-lane`: the line between two rows is dashed when the upper row is the uncommitted changes or a
  stash, the line each had down to its commit. `graph.oneLane` is the one setting under `graph.` whose change, when the
  settings file is read again, asks no read of the repository: it only lays the rows out again. The lanes themselves
  are not changed; `one_lane` is used in their place while the setting is on.

### Of the side column and the pages beside, from Q500

Questions of phases 7 to 11 of milestone M16
([D56](#d56--a-side-column-of-repositories-and-branches-what-was-said-in-the-status-bar-diffs-beside-what-opened-them)),
each built with the reading given until the card says otherwise.

- **Q500** — `activity.status-bar`: its last acceptance line asked the branch of the header to say `main ↑2 ↓0`, which
  D56 and `graph.where` take away. Built: the line now asks that the header name `main` without how far it is, and that
  **Sync** say `↑2`.
- **Q501** — `graph.view`: in the narrow layout the branch rail was narrowed to its icons, where `repo.side-column` puts
  the side column away. Built: below 900 logical pixels the side column is put away and its button opens it over the
  timeline, as wide as it was; the rail shows its icons only when it is narrower than 120 logical pixels, which the
  side column never is.
- **Q502** — `repo.tabs`: the row of a repository has "the icon of a repository", which the table of `graph.icons` does
  not have. Built: the icon of a worktree, `folder-git-2`, whose line of the table now says a repository open too: a
  repository open is the folder of its main worktree, and no other outline is added.
- **Q503** — `repo.tabs`: **Reveal in the file manager** in the menu of a row not shown would run in a repository the
  window has not read. Built: the menu of the row shown has it, as `worktree.reveal` does; **Copy path** is on every
  row and copies the folder of what the row shows.
- **Q504** — `repo.side-column`: in the narrow layout, **Toggle the Side Column** in Quick search has no button to open
  the column over. Built: the button at the top of the timeline opens it over the timeline and closes it; Quick search
  puts it away or brings it back, which is seen once the window is wide again. **Repositories** starts at 160 logical
  pixels with its heading.
- **Q505** — `repo.worktree-summary`: its function gave a `WorktreeSummary` alone, where git may fail to run. Built:
  it gives `Result<WorktreeSummary, GitError>`, a folder gone is `Ok` and said `missing`, and an error leaves the last
  summary, muted, as the card says. Whether a git folder changed is said by `app::work::summaries::git_folder_changed`,
  from the times its `HEAD`, its index, `packed-refs`, `FETCH_HEAD` and its folders of refs were written; the store
  forces a read when the files of the folder change.
- **Q506** — `activity.said`: a click on its words opens the Command log "at the command that said it", where the
  Command log keeps no link from what was said to its command. Built: what an operation said keeps the place, among
  every line the log recorded, of the first line the operation added, or of the step before what git said when a step
  failed; the click shows the Command log of the bottom panel with that line at the top, marked. A line dropped since,
  past the last 10,000, shows the log at its end. What failed keeps its links, and **×** is an icon with **Dismiss** in
  its tooltip.
- **Q507** — `diff.beside-inspector`: a click on the commit in one line at the top of the inspector "gives back the
  whole card", which the inspector beside a Diff page cannot show without leaving the page. Built: the click brings
  the timeline back, as **Timeline** in the trail does, where the inspector is the whole card of the same commit.
  `Up` and `Down` in the tree are built: a file clicked gives the tree the keyboard, and `Down` and `Up` show the next
  and the previous file in the same page, as `Alt+Down` and `Alt+Up` in the Diff page do, both in the order the tree
  lists the files.
- **Q508** — `compare.beside-diff`: each file of the column is to have "its lines gained and lost", which
  `compare.read-sides` does not read (it gives the status of each file, not its counts). Built: the column shows the
  letter of the status of each file, as the comparison page does; counts would need `git diff --numstat` in that read.
- **Q509** — `compare.beside-diff`: **Commits** in the column could hold thousands of commits. Built: unfolded, it lists
  the first 100 of the comparison, as rows that open the commit page; the comparison page keeps the whole list.
- **Q510** — `compare.beside-diff`: whether **Open in the Diff page** of the comparison page also opens beside it.
  Built: yes, every file in one diff on the left with no file marked in the column; `Alt+Down` then shows the first.
- **Q511** — `compare.beside-diff`: whether the trail's step of the comparison, or `Escape`, closes the Diff page.
  Built: it is kept, hidden, and shows the next file clicked; it is closed with the comparison page.
- **Q512** — `compare.chooser`: **Recent commits** are "the 20 last of the branch checked out". Built: the 20 first
  rows of the first parent of `HEAD` among the commits the timeline has read, with their dates; none when the timeline
  shows another repository than the chooser. A branch, a tag or a remote branch has a date only when the timeline has
  read its commit.
- **Q513** — `compare.chooser`: what `Home` and `End` do while text is typed. Built: they move in the field, as in every
  field; with nothing typed they light the first and the last row of the list.
- **Q514** — `compare.chooser` and `compare.change-side`: **Compare** after both sides of a page were changed. Built: it
  runs `compare.choose` with both sides into the same page, which keeps the path it was narrowed to; one side changed
  runs `compare.change-side` as before, and neither changed closes the dialog with nothing run.
- **Q515** — `compare.chooser`: `Enter` with a row lit and both boxes held. Built: with nothing typed it opens the
  comparison; with text typed it chooses the row lit, so that a typed name is chosen before it is compared.

### Of the worktrees in the side column and a side column that takes less room, from Q530

Questions of phases 13 and 14 of milestone M16
([D57](#d57--worktrees-in-the-side-column-pages-that-keep-what-opened-them-the-way-back-in-the-title)), each built
with the reading given until the card says otherwise.

- **Q530** — `repo.group-tabs`: whether a repository starts with the rows of its worktrees and its submodules folded,
  and what its own row says once they are shown. Built: every repository starts unfolded, since the maintainer asked
  to see them; the folded ones are remembered for the workspace by their folders, `foldedTabs` in `panes`. Unfolded,
  the row of the repository stands for its own folder, says what that is on and is marked only while that is shown,
  a click on it showing that folder; folded, it says the member shown after ` › ` and a click shows the tab as it was
  left, as before.
- **Q531** — `repo.group-tabs`: what the row of a worktree is named. Built: the name of its folder, as the header names
  it (`graph.where`), with its branch on the line of what it is on, so that the branch is not said twice; until it is
  read, that line says the branch `git worktree list` gave. The room of the chevron is kept on every row while one
  repository open has one, so that the names stay in line, and not otherwise. The chevron's target is as high as its
  row, and it is the name `Worktrees and submodules` with whether it is unfolded for the screen reader.
- **Q532** — `repo.side-column` and `branch.pane`: what the top of the branch rail keeps once its buttons are on
  the line of the heading of **Branches**. Built: nothing: the name of the branch checked out goes, since the header
  says it always (D56), and **Create branch**, **Compare** and the filter are icons with their names in their tooltips,
  in that order, the filter last as **+** is last in the heading of **Repositories**. The headings are 28 logical pixels
  high, `control_height` less a small gap, so that their buttons are 28 square.
- **Q533** — `repo.tabs`: how a row of one line shares its room between the name and what it is on. Built: what it is
  on is on the right, in the small text of details; when both do not fit, the name keeps the larger of what is left
  and half the row, cut at its start, and the branch is cut with `…` by the label, the counts kept whole. The rows of
  the rail are 28 logical pixels for a local branch and 26 for the others, the gap between two lists 8, and the filter
  box and the scope line keep their heights, 4 apart.
- **Q534** — `repo.side-column`: how "less high than before phase 14" is measured. Built: the height the side column
  wants for a repository with three worktrees and two local branches, **Repositories** to the foot of its last row
  and **Branches** to the foot of the last title of **Kept aside**, both unfolded: 572 logical pixels before
  phase 14, 382 after.

### Of the title row of the pages, from Q540

Questions of phases 15 and 17 of milestone M16
([D57](#d57--worktrees-in-the-side-column-pages-that-keep-what-opened-them-the-way-back-in-the-title)), each built with
the reading given until the card says otherwise.

- **Q540** — `repo.side-column`: whether the Diff page beside the inspector and a comparison beside its diff, which put
  the side column away while they are shown (D56), have the button of the side column in their title row. Built: no;
  the column of the commit's files or of the comparison takes its place there, and a button that put away nothing
  would do nothing seen. Every other page has it.
- **Q541** — `graph.toggle-references`: its tooltip said **… beside the commits**, which the button of a page is not;
  and "the same key" of phase 15, where the button of the timeline has no key of its own. Built: the tooltip is
  **Hide the repositories and the branches** and **Show the repositories and the branches** on the timeline and on
  every page; the button is reached with `Tab` like every button, and has no key of its own on either.
- **Q542** — `ui.page-trail`: whether each step of the way keeps a copy of how its page was left (its selection, its
  scroll, the file shown), and what the exit's `Timeline › <commit> › <file>` names the Diff page of a file of a commit.
  Built: the way keeps the pages alone; each page keeps what it showed while it is open, and nothing else changes it
  while another page is shown, so going back shows it as it was left. Each page is named as its own title row names
  it: the Diff page of `a.rs` of a commit is `a.rs (f947b97 ↔ eab0959)`, which names the commit, and the File page
  opened from it by `F4` is `a.rs (eab0959)`.
- **Q543** — `ui.page-trail`: which pages start the way again. Built: a page shown while an intent of the bar of views,
  of the **…** menu, of `Ctrl+,` or `Ctrl+Tab`, of Quick search, of the branch rail or of the repositories of the side
  column is reduced; any other page shown while a page is shown goes on from it. A page that opens only once a read
  ends, such as a comparison asked from the menu of a branch of the side column, goes on from the page shown when it
  opens, since the store no longer knows what asked for it; the menus of the side column ask what the same menus of
  the timeline ask.

### Of the Changes page beside what it opens, from Q550

- **Q550** — `changes.beside-file`: what the place does when the diff of its file changes or disappears, as when the
  file is staged wholly while the index against the file on disk is shown, or discarded. Built: once the repository is
  read again, a diff of one file shows what **Open changes** gives that file now (the last commit against the index
  once it is all staged, the index against the file on disk once some of it is unstaged); a file no longer in the list
  leaves the place, and the whole page is shown, rather than the next file, which would show a diff the user did not
  ask for; a File page follows the same rule, since the place shows a file of the list.
- **Q551** — `changes.beside-file`: which ways to the Changes page keep the file beside it. Built: **Changes** in the
  trail, the Changes view of the bar of views, **Show changes** in Quick search and **Review** in the draft show the
  whole page, as D57 says of a page opened from the bar of views or Quick search; `Ctrl+Tab` comes back to the page
  with the file beside it, as it was left, and so does the name of the Changes page in the trail of a page opened from
  the page beside its list, as every name of a way goes back to its page as it was left; that name is the name of the
  page beside the list, as the title row of the Changes page ends with it.
- **Q552** — `changes.beside-file`: what the column holds, and whether the side column stays. Built: the column is the
  whole page, its commit box and its identity included, with narrower margins, so that one commits without leaving the
  review; 360 logical pixels wide where it starts, since its rows keep their buttons, and remembered for the workspace
  as `changesColumn`. The side column stays, as beside the Files page; phase 15 puts it away from the title row.
- **Q553** — `changes.beside-file`: whether `Escape` brings the whole page back, as it does beside a comparison.
  Built: no, since `Escape` closes the box that finds in the File page shown there; **Changes** in the trail does it.

### Of the logo and the name of Gitardo, from Q560

- **Q560** — `window.brand`: which colors are "the colors of each theme" for a logo whose file draws its lines in the
  color of the text, and with which weight of line. Built: the accent of the theme, so that the mark of the program
  stands apart from the icons of the bar of views under it, which are in the color of the text; and the weight of the
  other icons of the window (1.5 logical pixels at 16, Q420) rather than the file's 1.6 of 24, so that it looks drawn
  with them. It is a copy of the extension's file, which a test keeps the same.
- **Q561** — `window.brand`: which window is "too narrow for the header bar", whose acceptance names 700 logical
  pixels and the roadmap the narrow layout. Built: the narrow layout, below 900 logical pixels, where the header gives
  up its words for its icons; 700 is inside it.

### Of the title bar the window draws, from Q565

- **Q565** — `window.caption-buttons`: whether **Close** of the title bar asks before closing while an operation runs.
  Built: it does what the system's close request does, which never asked, so both close alike; asking would be a
  change of both, proposed apart.
- **Q566** — `window.title-bar`: which places of the header bar are the caption. Built: every place of the header bar
  that no widget takes the pointer on in the last frame, the logo and the name included, read from the toolkit's hits
  of that frame; the widgets of the header are not the caption, so a drag on **Search** does not move the window. The
  header bar is not the caption while a dialog is open, whose backdrop covers it, as the system's title bar of a
  window under a dialog of its own does not move it.
- **Q567** — `window.title-bar`: what closes when the window starts to be moved or resized. Built: what a press outside
  it closes (a menu, a picker, a popover, the side column opened over the timeline), as if the pointer was pressed off
  the window; a dialog stays open, since closing it would lose what it asks and nothing else closes a dialog but its
  buttons and `Escape`. The roadmap said "a menu or a dialog".
- **Q568** — `window.title-bar`: how dim the header bar is while the window has not the focus. Built: its widgets at 115
  out of 255 of their opacity, the buttons of the title bar too, except one under the pointer; the ground of the
  window is not dimmed, since the system does not dim the frame of a window. In the high-contrast themes too, whose
  outlines stay readable at that opacity.
- **Q569** — `window.title-bar`: what is kept of the place of the window. Built: the size of its inside as it is
  restored, where its top left corner is in physical pixels as it is restored, and whether it is maximized, under
  `windowSize`, `windowPosition` (two whole numbers) and `windowMaximized` (written only when true) in `state.json`.
  A window snapped to half the screen keeps that size and place, which Windows itself would restore to another. A
  place is used when a point 48 pixels in from its top left corner is on a screen; on Wayland, which does not say
  where a window is, nothing is kept of the place.
- **Q570** — `window.title-bar`: the menu of the window on Linux. Built: a right click on the caption asks for it
  through `winit`, whose version 0.30 opens it only on Windows, so nothing opens on X11 or Wayland until `winit` does;
  the three buttons and the keys of the desktop remain. Asking the compositor directly (`xdg_toplevel.show_window_menu`
  on Wayland, `_GTK_SHOW_WINDOW_MENU` on X11) would be code of our own, proposed apart. *Answered in milestone M29*:
  `winit` 0.30.13 asks `xdg_toplevel.show_window_menu` on Wayland already, and does nothing on X11, where `platform`
  sends `_GTK_SHOW_WINDOW_MENU` to the window manager itself, on `winit`'s connection of Xlib (`x11-dl`). The window
  managers that read the message, as GNOME's and Xfce's, open their menu; one that does not opens nothing (Q1381).
- **Q571** — `window.caption-buttons`: where the logo goes on macOS, whose three buttons take the top left. Built: the
  header bar starts 78 logical pixels from the left edge, after the buttons, and the bar of views starts below the
  header bar; the square above it is left empty under the buttons, and the logo of `window.brand` starts the header bar
  there, before the name.
- **Q572** — `window.title-bar`: whether Linux draws the title bar too. Built: yes, as the roadmap says, with no
  decorations of the compositor; the shadow and the rounded corners are the compositor's to give or not. A compositor
  that draws decorations on every window anyway (some with server-side decorations only) would show both, which no
  one has seen yet.

### Of the preview of Markdown, from Q580

- **Q580** — `file-view.markdown-preview`: how emphasis is drawn, the window having Inter at three weights and no
  italic. Built: emphasized text in the medium weight, strong text in the bold one, so that the two still differ;
  Inter Italic would be one more font of the program, about 300 kB, to add if the maintainer wants emphasis drawn as
  GitHub draws it.
- **Q581** — `file-view.markdown-preview`: which formats of images are drawn. Built: PNG only, read by the library
  `tiny-skia` takes for it (its feature `png-format`), on a worker; an SVG, a JPEG or a GIF of the repository shows its
  text, as an image of the web does. SVG would need a library that draws it, JPEG and GIF one each. Answered by D74:
  every image `file-view.read-image` reads is drawn, SVG since M27 phase 1.
- **Q582** — `file-view.markdown-preview`: what **Find** in the preview finds. Built: the find in page of the window,
  `Ctrl+F`, which finds in the text the preview draws in sight, as on the page of a commit; a word of a part not
  scrolled into sight is found once it is. Finding in the whole text would need the preview drawn as a list of rows
  that find in page searches out of sight.
- **Q583** — `file-view.markdown-preview`: where the preview of a file a Diff page edits starts. Built: it follows
  `markdown.openAsPreview` too, laid out when its page is first shown; **Preview** of a page lays out the text again
  each time it is shown, and the file read again does too, rather than at each edit, since the preview is not seen
  while the text is edited.
- **Q584** — `file-view.markdown-preview`, the extension: which Markdown files open in VS Code's preview. The plan
  named the Files view, the Changes view and a file of a commit; the extension has no Files view, and a file of a
  commit opens as its diff, never as the file at that revision. Built: **Open File** and a click on a file of the
  Gitardo Changes view, which open the file on disk; a diff stays a diff, a file opened to resolve a conflict and the
  blame of an earlier revision stay in the editor, where they are worked on. Should the extension get a way to open a
  file at a revision, VS Code's preview of a `gitardo:` document would be tried first. When VS Code's Markdown
  extension is turned off, the file opens in its editor and the log says why.

### Of the Mermaid diagrams of the preview, from Q590

- **Q590** — `file-view.mermaid`: which kinds of diagrams are drawn. Built: every kind `merman` draws, with its
  Cytoscape layout for the mind maps and the architecture diagrams, and without its ELK layout, whose code is under
  the EPL-2.0, a licence D22 does not take; a diagram that asks for the ELK layout is drawn with the default one.
- **Q591** — `file-view.mermaid`: what **Find** in the preview finds in a diagram. Built: nothing, a diagram being a
  picture; its text is found in **Source**.
- **Q592** — `file-view.mermaid`, the extension: which previews draw the diagrams. A plugin of VS Code's Markdown
  serves every preview of Markdown, not only those Gitardo opens. Built: every preview, while the engine runs; when
  another extension that draws Mermaid in the preview is installed (one whose id names Mermaid and that contributes a
  plugin of VS Code's Markdown), its blocks are left to it and the log says so.

### Of the changes in the tree of the Files page, from Q600

- **Q600** — `file-view.files-changes`: a file only an editor of Gitardo has changed, which the Changes page lists with
  a dot, is not marked in the tree, since git sees no change in it and the design names the states of git. Should it
  show the dot of the Changes page too?
- **Q601** — `file-view.files-changes`: the order of the dot of a folder. Built: a conflict over a deletion over a
  modification (a renamed, copied or type-changed file counts as one) over a new file, added or untracked; the dot
  takes the color of the letter of that state, red for a conflict and a deletion alike, and the color of a
  modification for a rename, though the letter `R` has the accent color.
- **Q602** — `file-view.files-changes`: where the Diff page of a deleted file opens. Built: as its own page, as
  **Open changes** of the Changes page shows it (the index against nothing while the deletion is not staged, the last
  commit against nothing once it is), not beside the tree as a File page is; the tree comes back with **Files** in the
  trail. Should it open beside the tree instead?
- **Q603** — `file-view.files-changes`: the top row, the repository itself, has no dot, the header bar already
  counting the changes. Should it have one like any folder?
- **Q604** — `file-view.files-changes`: the marks are taken when the files are listed, after each read; between a read
  and the end of the list that follows it, a moment, the tree still shows the marks of the read before, as it still
  shows its files.

### Of the icons of the menus, from Q610

Questions of [D63](#d63--the-icon-of-each-action-in-the-menus), each built with the reading given until the card says
otherwise.

- **Q610** — `ui.menu-icons`: how a check and an icon live together. Built: an item that switches or chooses keeps its
  check in the column of the icons while it is on and has no icon of its own, so that the column says either what an
  item does or that it is on, never both. **Fold all merges** is a switch, with its check; **Unfold all merges** an
  action, with the icon of unfolding. Else a second column for the checks, which makes every menu with a switch wider.
- **Q611** — `ui.menu-icons`: the operations that rewrite the history (**Rebase … onto this**, **Reset … to here**,
  **Squash into the commit before it…**, **Squash N commits into one**, **Split this commit…**, the fixups, the
  interactive rebase page and the **Rebase** of a drop) have no icon, Lucide having none that says a rebase. Should
  they share one, such as `list-restart`, or keep none?
- **Q612** — `ui.menu-icons`: **Check out** draws `log-in`, an arrow going in through a door, for a branch, a remote
  branch (with **Check out and rebase** too), a tag, a commit, and **Update to `<recorded>`** of a submodule, which
  checks out the commit recorded. Lucide has no icon of a check out; is the door clear enough, or should **Check out**
  keep none?
- **Q613** — `ui.menu-icons`: some actions take the icon of the thing they make or open, as Q433 did for the views:
  **Create tag here** the tag; **Create worktree…**, **Open in worktree**, **Switch worktree…**, **Select
  repository…** and a repository of the **+** of **Repositories** the worktree; **Initialize** of a submodule the
  submodule, and **Deinitialize** the dashed circle of a submodule not initialized; **Choose what new worktrees get…**
  the gear of the settings; **Manage remotes…** the cloud; **Go to commit…** the commit; **Theme…** the palette;
  **Open workspace file…** the file with lines; a comparison opened before, in the chooser, the clock of Recent.
- **Q614** — `ui.menu-icons`: **Fast-forward to `<upstream>`** and **Update to latest** of a submodule draw the arrow of
  **Pull**, both bringing the commits of the remote into a branch; **Stage `<commit>` as recorded** the plus of
  staging; **Clean up branches…** and **Prune missing worktrees** the bin, both ending in a deletion; the bisect,
  started or marked, good or bad, the binoculars, since a check in a menu reads as a switch that is on.
- **Q615** — `ui.menu-icons`: **Show this history too** and **Show all branches** draw the eye, **Hide this history**
  the struck eye, **Show only this history** the funnel; **Show in Gitardo** of a worktree or a submodule the eye.
- **Q616** — `ui.menu-icons`: **Close tab** and **Close other tabs** both draw the cross of closing; **Reveal in File
  Explorer** the open folder, apart from **Open folder…**, which keeps the closed folder of choosing a repository.
- **Q617** — `ui.menu-icons`: **Jump to source** of the Diff and Merge pages and **Open the file at this revision** draw
  **Open the file**; **Open commit of current line as a page** the icon of opening a commit as a page; **Reveal commit
  of current line in the timeline** the Timeline; **Toggle file blame** and **Blame file before commit of current
  line** the person with a pen of the blame.
- **Q618** — `ui.menu-icons`: the eight new outlines were taken from the icon nodes of `lucide-react` 0.577.0, written in
  the form of the files of `lucide-static`, with the header `lucide-static v0.577.0`, while the others say `v1.66.0`.
  Should they be replaced by the files of the same release as the others?
- **Q619** — `ui.menu-icons`: the extension draws its own menus in its webviews (`ContextMenu.tsx`, with more than a
  hundred items in `menus.ts` and in its views), which could show the same icons from the codicons; the card is
  **Planned** there. Should it follow, with the codicon nearest to each icon of the table?

### Of the icons of files and folders, from Q620

- **Q620** — `file-view.file-icons`: in the tree of the Files page, a folder has its icon after its arrow and a file an
  empty place as wide as an arrow before its icon, as VS Code lays its trees out, so that the names under a folder line
  up; the names of files moved right by one icon. Built so; with `simple`, the tree is laid out as before. Should the
  icon of a folder take the place of its arrow instead, as Symbols does with `symbols.hidesExplorerArrows`?
- **Q621** — `file-view.file-icons`: the folder `src` has `folder-orange-code`, as the theme of Symbols maps it;
  `folder-src.svg`, in the repository of Symbols, is used by no entry of its theme and was not copied. Should `src`
  have it?
- **Q622** — `file-view.file-icons`: the places that showed no icon of a file before this phase have none still: the
  title row of the File, Diff and Merge pages, the results of Quick search that are files, the files of the review of
  the conflicts. Should they get one?
- **Q623** — `file-view.file-icons`: the icons drawn in colors of their own rather than in those of Tailwind, the logos
  of Kubb, Jenkins, Earthfile, Expressive Code, Azure, Visual Studio Code and a few others, are taken to the families of
  their hues too, so that they lose some of their colors. Should they keep them?
- **Q624** — `file-view.file-icons`: the language of a file is known by its extension or its name alone, from a table
  written for Gitardo of 88 languages of VS Code; a file VS Code knows by its first line, such as a script with a
  shebang and no extension, has the icon of a document.
- **Q625** — `file-view.file-icons`: the top row of the tree of the Files page has the gray folder, the icon the theme
  gives the folder of a workspace, not the icon of the name of the repository's folder.

### Of the tab of Activity and of the Tasks, from Q630

Questions of milestones M18 and M19 ([D64](#d64--activity-a-tab-of-the-bottom-panel-whose-list-holds-still),
[D65](#d65--tasks-a-tab-of-the-bottom-panel-with-the-tasks-of-the-repository-and-their-groups)), asked while they are
planned.

- **Q630** — `worktree-setup.command-steps`: phase 7 of M19 runs the commands of new worktrees as tasks of the source
  **New worktrees** in the Tasks tab, rather than in a column of the tab of Activity. Should they move, or stay with
  Activity? *Answered by the maintainer on 2026-11-17*: they move to the Tasks tab, and the column **Tasks** of the
  tab of Activity goes.
- **Q631** — `tasks.read`: Gitardo runs the scripts of `package.json` and the tasks of `tasks.json` only. Should it also
  find the tasks of other tools of the repository, as extensions of VS Code do: `cargo build`, `cargo test` and
  `cargo run` for a `Cargo.toml`, the targets of a `Makefile`, the tasks of a `justfile`?
- **Q632** — `tasks.view`: Run My Tasks can open the terminals of tasks in the editor, side by side
  (`runMyTasks.editorTerminalLayout`). Should the Tasks tab show two terminals side by side, a server and its tests,
  or is one, chosen from the list, enough?
- **Q633** — `tasks.stop`: closing a repository tab with tasks running asks first, while closing it with a shell
  running in **Terminal** does not (`terminal.view`). Should both ask, or neither?

### Of the labels first and the compact rows, from Q640

- **Q640** — `graph.label-overflow`: how much of the line the labels take. Built: the message keeps its width up to
  three fifths of the line (the room left of the hash, less the arrow of a fold), and the labels take the rest, so that
  a short message leaves them more room and a long one keeps at least three fifths. When not even the first label fits
  whole beside `+N`, it is shortened, as long as it keeps three times the height of a label, so that its icon and a few
  letters are seen; else `+N` alone stands for every label.
- **Q641** — `graph.label-overflow`: which labels open the list. The plan said `+N` or any label of the row. Built: `+N`
  and every label of a row that does not show all its labels whole (some counted in `+N`, or the first shortened); a
  row whose labels are all whole opens nothing, since the list would only say again what the row shows, and resting on
  a label there to see its history would open a list each time.
- **Q642** — `graph.label-overflow`: the list opens after the pointer has rested 300 ms on a label, later than the
  history of the label stands out (150 ms, `graph.hover-history`) and sooner than the hover of the blame (400 ms), so
  that passing over the labels does not open it.
- **Q643** — `graph.label-overflow`: the keyboard. The timeline's keys go from row to row and have no way to a label of
  a row (`graph.keyboard`), so the list opens from the pointer only; once open, its labels take the arrows, `Enter` and
  the key of the menu after a click in it, as any list does. The operations of each label stay reachable from the
  keyboard in the branch rail and in the menu of the commit. Is a key wanted to open it on the row selected?
- **Q644** — `graph.view`: the narrow layout named two labels and counted the others past three, with their names in
  the tooltip of the count. That rule is replaced by the one of `graph.label-overflow`, the same in any width: as many
  as fit, then `+N`, whose list names them.
- **Q645** — `graph.label-overflow`: near the foot of the window the list opens above its label, when there is more
  room above than under it. The popovers of the toolkit opened only under their control; they now have a side,
  **Below** for the list of a branch filter and the hover of the blame, as before, and **Below or above** for this list.
- **Q646** — `graph.label-overflow`: `+N` no longer has the tooltip with the names of the labels it counts, which would
  open over the list once it is open.
- **Q647** — `graph.label-overflow`: a click on a label of the list selects the commit and leaves the list open, as a
  click on the row does with the pointer still there; a double click and a right click close it, the menu opened by the
  right click staying open. Each label in the list has the badge of its pull request, which a click opens on GitHub.
- **Q648** — `graph.compact-rows`: how tall a compact row is. Built: as tall as a row of a list of the theme, 26
  pixels, half of the 52 of the two lines, so that the timeline and the lists beside it have the same rhythm. The dots
  and the lines of the graph keep their sizes; the labels, as tall as before, leave four pixels over and under them.
- **Q649** — `graph.compact-rows`: the widths of the columns. Built: the author 120 pixels, a fifth of the line at
  most, a longer name shortened with an ellipsis; the date as wide as the longest date the timeline says, measured in
  the font of the theme over the twelve months, so that `2d ago` and `Nov 20, 2024` start at the same place; the hash
  seven characters of the font of code. They start from the left of their columns, 16 pixels apart, in the order
  author, date, hash, and have no header and no handle to resize them. Are a header, or columns resized by dragging,
  wanted?
- **Q650** — `graph.compact-rows`: a line too short for the three columns, as with the side column and the inspector
  open in a window 1000 pixels wide. Built: together the columns take half of the line at most; past it the hash
  leaves, then the author, each as a whole so that those left still line up, and the date stays. The settings are not
  changed: wider, the columns come back.
- **Q651** — `graph.compact-rows`: the name of a line between days, weeks and months (`graph.date-separators`). On two
  lines it is at the start of the line, over the gap between two rows; between compact rows the labels are under it
  there, and the columns at the end. Built: the name ends where the messages end, before the first column, on a back
  as tall as the gap between two lines of text, and the line runs the whole row as before. A long message ends close
  under it.
- **Q652** — `graph.compact-rows`: the draft. Built: one line in its dashed card, the message first, what it changes
  after it on the same line, **Review** and **Commit** as tall as the row lets them, lower than the buttons of the two
  lines.
- **Q653** — `graph.compact-rows`: where the list is after the switch. Built: the row at the top stays at the top, and
  the commit selected, when it was in sight, is scrolled the least to stay in sight; one that was out of sight is not
  gone to. It is done by the list of the toolkit for any list whose rows change height from one frame to the next.
- **Q654** — `graph.compact-rows`: the switch is in the menu of the view (D68), in the group of how the timeline draws
  its rows, right after **Show all commits on one line**. `graph.compactRows` changed in the settings file asks no read
  of the repository, as `graph.oneLane` (Q489): the rows are only drawn again.
- **Q655** — `graph.compact-rows` in the extension: left **Planned**. The rows of the Graph view of the extension
  (`src/webview/CommitList.tsx`) are already one line, 24 pixels, where the view is wide: the labels, the message, then
  the author, the date and the hash in columns at the right end, which is what **Compact rows** gives the desktop; they
  are two lines (the message, then the labels, the author and the date under it) only in the Graph of the side bar,
  which its code calls `compact`, chosen by where the view is and not by a setting. A `gitardo.graph.compactRows` off
  by default would either give two lines to the wide view, which changes what the extension shows today, or mean there
  something else than in the desktop under the same name, which the stored data may not do. Which is wanted: the
  setting on by default in the extension, so that off gives the two lines of the desktop in any width; the setting only
  for the narrow view; or nothing, the width choosing as now?
- **Q656** — `graph.label-overflow` in the extension: left **Planned**. On the one line of the wide view the labels
  already come first, all of them, each cut to 180 pixels, and the later ones to their icons in a view under 420
  pixels; on the two lines of the narrow view they are under the message by choice, two named and the others counted in
  `+N`, whose tooltip names them. The rule of the desktop (the message keeps three fifths, whole labels then `+N`)
  needs the widths of the labels measured in the webview, and the list under the pointer is a component whose opening,
  closing and place the unit tests of the extension cannot see, since Vitest runs them without a page: only the
  end-to-end suite can, which the phase that built the desktop's part did not run. To build: `fitted_pills` ported to
  `src/shared` with its tests, then the list in `CommitList.tsx` with a step of `test/e2e/suite.ts`; and whether the
  two lines of the narrow view put the labels first too, before the message they are now under.

### Of the two menus of the header, from Q660

Questions of [D68](#d68--two-menus-in-the-header-the-view-of-the-timeline-and-its-actions), each built with the
reading given until the card says otherwise.

- **Q660** — `graph.view-menu`: the button is named **View**, for its tooltip and the screen reader, as short as
  **More** beside it. The bar of views also has views (Timeline, Changes, Files); should it say **View options**, or
  **Show**, instead?
- **Q661** — `graph.view-menu`: the button draws Lucide's `sliders-horizontal`, added for it to the table of
  `graph.icons` as how the timeline is shown, since `eye` already means show and `settings` the settings page. Its file
  was written in the form of the files of `lucide-static` with the header `v1.66.0`, from its icon nodes rather than
  copied from that release's file; should it be checked against that file, as Q618 asks of eight others?
- **Q662** — `graph.more-menu`: **Theme…** stays in **…**, though it is about how the window looks: it opens a picker
  rather than switching something on or off, and it is about the whole window, not the timeline, which the menu of the
  view is about. Should it move to the menu of the view, in a group of its own?
- **Q663** — `graph.view-menu`: the groups are what the timeline shows (the kinds of references, the stashes, only the
  first parent of merges), how it draws it (one line, the history of the selected commit, the separators of dates, the
  combined upstream, then the folds), and the columns of each row. **Compact rows** (D67) goes in the second group,
  right after **Show all commits on one line**: both choose the shape of the rows. Should the folds, which act on the
  merges loaded rather than write a setting, have a group of their own?
- **Q664** — `graph.view-menu`: neither menu has a key, **…** had none before, and the keymap has none for them.
  Should the menu of the view open with `Alt+V`, which no key of the window takes?
- **Q665** — `graph.view-menu`, in the extension: the button draws the codicon `settings`, three sliders, the nearest
  to Lucide's `sliders-horizontal`, and its menu opens at the pointer, as every menu of the webviews does, not under
  its button; its entries are tested (`test/toolbarMenus.test.ts`), and the two buttons were looked at in the preview
  server of the webviews, the e2e and UI suites not having been run for them. In the graph of the side bar, which is
  narrow, the two buttons take the room of one more icon beside the search. Should the two be one there?

### Of the color of the selection, from Q670

Questions of [D69](#d69--what-is-selected-is-tinted-with-the-accent-of-the-theme), asked while planning milestone M21;
each is built as it says until the maintainer answers otherwise.

- **Q670** — `settings.theme`: the selected rows of a list are the accent mixed into the ground of the page, one part
  in six (`#382D1F` in the dark theme, `#EADBC8` in the light one), rather than a neutral step with a bar of the accent
  at the start of the row. Is the tint the one wanted, and as strong?
- **Q671** — `settings.theme`: the ground of selected text. A wash of amber behind text is already a match of a search
  (`find_match`), so that selected text in amber would read as a match; planned: selected text takes a neutral wash, of
  the color of muted text, and the match keeps the amber. Or the other way around?
- **Q672** — `settings.theme`: the two high contrast themes keep their blue selection, their accent being blue, and
  teal stays the color of information, of the incoming side of a merge and of the labels of a stash. Should any of
  these change too?
- **Q673** — `settings.theme`: the wash of selected text is the color of muted text at 80 of 255 in the dark and in
  the light theme, where the light one had its teal at 60: at 60 the grey stood 0.04 from a match of a search, in
  Oklab, and at 80 it stands 0.05, the text on it at 9.7 to 1. The line of the cursor of the Merge page
  (`merge-view.open-at-line`) and the line of the caret of a diff are drawn with the same `text_selection`, the diff
  with an alpha of its own in every theme, so they are grey now too. Is the wash as strong as wanted, and should the
  line of the cursor have a color of the theme of its own?
- **Q674** — `settings.theme`: in the light theme the colored text of a selected row reads less than 4.5 to 1 on the
  sand: the accent 3.5 (the label of a branch, the letter of a file renamed), information 3.7, a conflict 3.8, success
  3.9, a warning 4.1. None is new: they were 3.6 to 4.3 on the teal, and the accent is 4.3 on the page itself; the
  text of the row and its muted text keep 13.7 and 4.7, which the test asks. On the row of a setting marked for a
  second, the border of **Add** and of an input box is as faint on the sand and on the brown as it was on the teal.
  Should the selection of the light theme be paler, or those colors darker on a selected row?
- **Q675** — `settings.theme`: in the dark theme the row under the pointer (`list_hover`, `#1E2025`) has the color of
  a card, of a menu and of a dialog, so that on them it shows nothing: the chooser of a comparison lights the row
  under the pointer in the light theme and not in the dark one. Milestone M21 leaves the neutral steps as they are.
  Should the dark theme have a step of its own for the row under the pointer?
- **Q676** — `settings.theme`: nothing says information in `info`. The teal is worn by the incoming side of a merge
  and by the second lane; a message of information under an input box is drawn in the accent, and what was said in
  the status bar that is neither an error nor a warning has the information icon in the color of success
  (`activity.said`). Should the toolkit have a tone of information in teal for those two, or does teal stay off them?
- **Q677** — `settings.theme`: colors worn for something other than their name, found in phase 3 and left as they
  are: the current side of a merge is the green of success (`added` on the Merge page, `success` on the cards and the
  columns of a review), beside the teal of the incoming side; a line neither side has is the violet of the third
  lane (`review.card`); the letter of a file renamed or copied, and the lines of both sides in the bar of a card, are
  the accent; the star of a favorite branch (`refs.favorite`) and the checks of a pull request still running are the
  color of a warning. Which of these should change, and to which color?
- **Q678** — `settings.theme`: the color of a warning, which a changed file wears too (`#F0C35A` dark, `#8A6100`
  light), is 7 and 11 degrees of hue from the accent (`#F0A43A`, `#B35C00`) and 0.07 from it in Oklab: the **M** of a
  changed file reads as the amber of the branch beside it. Should the warning move toward yellow, away from the
  accent?
- **Q679** — `settings.theme`: only a list that has the focus is amber, as D69 says. A commit selected in the
  timeline turns to the neutral selection as soon as the focus goes elsewhere, to the inspector or to a box, while
  the file shown of a commit, of a comparison, of the Changes page and of the Files page is amber whether its list
  has the focus or not; the row lit in a picker and in Quick search, the branches of the selected commit and the
  repository shown in the side column are always neutral. Should the selected commit stay amber without the focus,
  and the others follow one rule?

### Of the tab of Activity, from Q680

Questions of milestone M18 ([D64](#d64--activity-a-tab-of-the-bottom-panel-whose-list-holds-still)), asked while it is
built, each built with the reading given until the card says otherwise.

- **Q680** — `activity.what-is-running`, `panel.bottom`: D64 has the activity indicator, **Activity** in the bar of
  views and **Show What Is Running** hide the panel when it is shown with the focus, as `` Ctrl+` `` does for
  **Terminal**. A click cannot find the panel with the keyboard: the press gives the keyboard to what is clicked. Built
  so: the indicator and **Activity** in the bar of views hide the panel whenever it shows **Activity**, whatever has
  the keyboard, as **Terminal** in the bar of views does for its tabs; **Show What Is Running** always shows it, as
  **Show Terminal** and **Show Command Log** do; and showing the panel at **Activity** leaves the keyboard where it
  was, since nothing is typed there. Should a key show and hide it as `` Ctrl+` `` does the terminal, with the
  keyboard in the list?
- **Q681** — `graph.view-bar`, `panel.bottom`: with **Activity** a tab of the panel, **Terminal** in the bar of views
  is marked only while the panel shows its terminals or the Command log, and a click on it while the panel shows
  **Activity** shows the terminals rather than hiding the panel. Hidden at **Activity**, the panel comes back at
  **Terminal** from that button, not at the Command log it may have shown before. Should the panel remember the tab
  each of the two buttons showed last?
- **Q682** — `activity.what-is-running`, `activity.status-bar`: a row of reads waits half a second after a read ended
  for the next read of the same repository, and meanwhile it is among what runs, in the tab and in the activity
  indicator, its spinner turning and its time stopped: a read alone is shown half a second longer than it ran. Reads a
  change asks for after the second it waits (`repo.watch-changes`) are so a row each among what runs, and one row only
  under **Ran**. Should the wait be longer, as long as the longest delay of a change, or should the row say that it
  waits for the next read?
- **Q683** — `activity.what-is-running`: what took between half a second and a second is said under **Ran** as `took
  less than 1 s`, where what runs says its whole seconds, `0 s`, as `activity.describe-task` has it. Should what runs
  say the same, or **Ran** say tenths of a second?
- **Q684** — `activity.what-is-running`, `activity.describe-task`: every read of a repository is titled `Reading
  <name>`, whether it reads the repository, the details of a commit, a diff or more commits, so one row counts them
  together, with the detail of the latest; and the detail of a read a change asked for during another still says
  `Read <n> times in a row`, a count of its own beside the one of the title. Should the row count only the reads of the
  repository itself, and should the sentence of the detail go now that the title counts?
- **Q685** — `activity.what-is-running`: a row under **Ran** has a check whether what it stands for succeeded or
  failed, as the rows of the drawer had, though D64 keeps **Ran** because what failed a moment ago is what is looked
  for. Not built: should a row of something that failed say so, with a link to its lines in the Command log
  (`activity.said` has one)?
- **Q686** — `activity.track`: the engine now says the moment each activity started, whether it is a read and, once,
  what ended; the protocol still gives the extension the number, the words, the cause and the second of the start of
  what runs. Nothing changes in the extension with M18. Should its picker of **Show What Is Running** list what ran
  and count the reads as the tab does, with these in a minor version of the protocol?

### Of the tasks read and their groups, from Q700

Questions of milestone M19 ([D65](#d65--tasks-a-tab-of-the-bottom-panel-with-the-tasks-of-the-repository-and-their-groups)),
asked while building what of it needs no window: the tasks read, the order they run in, their groups, and the file
groups are exported to and imported from. Each is built as it says until the maintainer answers otherwise.

- **Q700** — `tasks.import-groups`, `tasks.export-groups`: the card says the tasks of the file are taken by their source
  and their name, while the file Run My Tasks 0.8.0 writes names a task only as VS Code names it: `build` for a task
  of `tasks.json` and for a script of the `package.json` at the top alike, `build - extension` for a script of a
  folder. Built: on import a name is the task of `tasks.json` with that label when the worktree shown has one, else the
  script VS Code names so, else a task of `tasks.json` the worktree lacks; on export each task is written by that
  name. So a script at the top and a task of `tasks.json` of the same name come back as the task, and a script the
  worktree that imports lacks comes back as a task of `tasks.json`. Should the card say names? And should Gitardo
  write, beside `tasks`, a member of its own with the source of each task, which Run My Tasks leaves aside, so that a
  file exported by Gitardo and imported by Gitardo loses nothing?
- **Q701** — `tasks.import-groups`: **Do the same for the others** is a box to tick in the card, and a question of the
  feature contract has none. Built: for a group named as one of the repository, **Merge**, **Replace** and **Skip**,
  and, when more of the groups chosen are named so, **Merge all**, **Replace all** and **Skip all**, which answer for
  the others too. The answers have twelve keys: at the twelfth such group of one file only the three for all are
  offered. Is this the dialog, or should the Tasks tab draw one with the box?
- **Q702** — `tasks.export-groups`: **Show in folder**, beside where the file was saved, has no follow-up of the
  feature contract that shows a file in the file manager of the system. Built: Gitardo says where the file was saved.
  Should the phase of the tab add the follow-up, for this and for `patch.save`, which could offer the same?
- **Q703** — `tasks.read`: the group of the scripts of a `package.json` is named by its folder (`extension`); the one
  at the top of the worktree has no folder. Built: it is named by the folder of the worktree shown (`app`). Or **npm**
  alone, with no group?
- **Q704** — `tasks.read`: what is read of `tasks.json` beside what the card lists, as VS Code reads version 2.0.0: a
  task with no `type` is a `process`; a task with no `label` is named by its `taskName`, else by its command, and one
  of another type by `<type>: <script>` as VS Code names `npm: build`; `command` and an item of `args` may be
  `{ "value", "quoting" }`; the `options` of the file, and those of the file for one system, hold for every task that
  does not say otherwise, `env` added name by name; `dependsOn` takes a label, the name of a script (`npm: build`,
  `npm: build - extension`) when no task has that label, or `{ "type": "npm", "script", "path" }`. Is all of it
  wanted, or only what the card lists?
- **Q705** — `tasks.read`: a variable only VS Code resolves (`${file}`, `${input:…}`, `${command:…}`, `${config:…}`,
  `${workspaceFolder:name}`, `${defaultBuildTask}` and the others of the editor) stays as written, and the task says
  **It cannot be run with `${input:name}`, which only VS Code resolves.**, naming each once. `${env:NAME}` of a
  variable that is not set is empty, as in VS Code, and `${NAME}` that is no variable of VS Code, which a shell
  resolves, is left to the shell. Are the words and the two cases right?
- **Q706** — `tasks.read`: `.vscode/tasks.json` is read even where git ignores `.vscode`, as many repositories do,
  while a `package.json` counts only where git tracks it or does not ignore it, as the card says. Is the difference
  wanted?
- **Q707** — `tasks.run`: a background task whose problem matcher is one of VS Code's own, named by a string
  (`$tsc-watch`), has no `beginsPattern` nor `endsPattern` Gitardo can read: it is ready once it has printed nothing
  for two seconds after its start. A pattern the regular expressions of Rust cannot take, a look-ahead or a
  back-reference of JavaScript, counts as none too. Should Gitardo carry the patterns of the matchers VS Code ships
  (`$tsc-watch`, `$eslint-stylish`), and say when a pattern was left out?
- **Q708** — `tasks.run`: the card refuses a loop and a task `dependsOn` names that is not there. Built the same way,
  with nothing run: a task among those depended on that Gitardo cannot run, of another type or with a variable only VS
  Code resolves, saying **Nothing ran: `<task>` cannot be run here.** with why. And a task that waits for one that was
  stopped, or could not be started, says **It did not run: `<task>` was stopped.** and **It did not run: `<task>`
  could not be started: `<why>`.** Are these the words?
- **Q709** — `tasks.run`: with `dependsOrder` `sequence`, the tasks the second depends on wait for the first too, so
  that nothing of the second starts before the first ended; a task two tasks depend on runs once, and one already
  wanted by an earlier task of the sequence does not wait again. Is this the order VS Code users expect, or should
  only the second itself wait?
- **Q710** — `tasks.edit-groups`: `gitardo/task-groups.json` is `{ "version": 1, "groups": [{ "name", "tasks": [{
  "source": "Workspace", "name" } | { "source": "npm", "folder", "name" }] }] }`. A file that is not JSON, is not
  this, or has a newer `version` lists no groups and says so, and every change of the groups is refused with **Nothing
  was changed.** rather than written over it. Is refusing right, or should a change start again from no groups?
- **Q711** — `tasks.edit-groups`: the state of a repository has the git folder of the worktree shown, not the common
  one. Built: the operations read `commondir` in that folder and take the folder it names, with no git run. A query
  that asks git (`git rev-parse --git-common-dir`) would also hold where the environment moves the common folder.
  Should the phase of the tab add it to the state or to the queries?
- **Q712** — `tasks.edit-groups`: the words of the refusals, none of them in the card but the first: **There is
  already a group named `<name>`.**, **There is no group named `<name>` any more.** for a group another window deleted
  or renamed, **`<task>` is already in the group `<name>`.**, **The group `<name>` does not have `<task>`.** and
  **The groups are already so.** for a move that moves nothing. A name is taken without the spaces around it, and two
  names that differ by case are two groups. Right?
- **Q713** — `repo.watch-changes`, `tasks.read`: which changes ask for the tasks, and for the groups, to be read again
  is derived apart from which ask for a read of the repository (`model::repo::sort_tasks_change`,
  `model::repo::changes_task_groups`), since a lock file of `yarn` or `bun` asks for no read of the repository and
  still names the package manager. The watcher does not call them yet: it is among the files of milestone M18, and
  the phase of the tab calls them. Should the tasks have a read of their own, as built, or ride on the read of the
  repository with a cause of its own?
- **Q714** — `tasks.view`, `tasks.run`: **Trust this folder** and **Open tasks.json**, where the worktree has none, are
  asked by `tasks.run`, since the Tasks tab runs its operations on a task, a group or one of these two. So the trust
  is asked with words of its own, **Trust this folder?** and what its tasks would run, not with the question of
  `trust.ask`, which is asked for an operation that was refused. Should the tab run `trust.ask`, and making the file
  be an operation of its own with a card?
- **Q715** — `tasks.stop`: the first line of its acceptance names `npm run watch` and the node process it starts. Its
  test runs a task of the shell that starts a process of its own which no interrupt reaches, and looks for that
  process once the task was stopped, since the tests cannot count on npm being there. Is that the same line, or should
  the tests ask for node where the pipeline has it?
- **Q716** — `tasks.stop`: **Stop them and close** stops the tasks as **Stop** does, and the tab or the window closes
  once they ended: at once for a task that hears the interrupt, three seconds later for one that does not, with
  nothing said meanwhile but the rows of the tasks. Should the window close at once and end them as it goes, or say
  that it waits?
- **Q717** — `tasks.view`: the width of the column dragged, the task selected and what is folded are each repository
  tab's until the window closes; `state.json` keeps none of them. Should the width be remembered for the workspace, as
  the height of the panel is?
- **Q718** — `tasks.view`: **Run** and **Stop** on a row are words, not icons, and **Run**, **Restart**, **Collapse
  all** and **Expand all** have no icon in their menus, since the table of the icons has none that says them
  ([D63](#d63--the-icon-of-each-action-in-the-menus)). Which icons of Lucide should they have (`play`, `square`,
  `rotate-cw`, `chevrons-down-up`, `chevrons-up-down`)?
- **Q719** — `tasks.view`: in the terminal of a task that ended, `Enter` runs it again, and Gitardo says so after how
  long it ran, **Press Enter to run it again**; the card has neither. Is the key wanted there, or only **Run** on the
  row?
- **Q740** — `tasks.edit-groups`: the card gives the menu of a task in a group **Rename**, **Delete**, **Move up** and
  **Move down**, as that of a group. Built: a task of a group has **Move up**, **Move down** and **Remove from
  group**, which takes it out of the group and leaves it under its source, since a task has no name of its own to
  change and is not deleted. `F2` renames the group whose heading was clicked last, drawn as a row selected is until a
  task is selected, since a heading does not take the keyboard. Are the words and the key right?
- **Q741** — `tasks.edit-groups`: where what is dragged goes. A task dropped on the heading of a group goes last in
  it, taken out of the group it was dragged from, and one dropped on a task of a group goes before that task; a task
  of a group dropped on the heading of its own group stays where it is. A group dropped on another goes before it,
  and dropped on **Groups** goes last. Nothing is drawn between two rows while a drag is over them: the row it would
  go before is lit. Is a line between the rows wanted, and a way to drag a task out of a group?
- **Q742** — `tasks.import-groups`, `tasks.export-groups`: **Import groups…** and **Export groups…** chosen in Quick
  search show the bottom panel at the Tasks tab before they ask anything, so that the groups imported are seen once
  they are listed; and an import asked before the tasks of the worktree were read waits for them, since they say what
  the names of the file stand for. In the menu of **Groups** the two items have no icon. Is the tab to be shown for an
  export too, which changes nothing in it, and are icons wanted for the two items?
- **Q743** — `tasks.quick-run`: the rows of the picker. Each row is two lines tall, the name over the command; a group
  has its tasks under its name, and each row says at its right where it is from, **Groups**, **Workspace** or **npm**
  and the name of the package, in place of headings between the rows. What is typed leaves the rows whose name and
  source hold every word, as the search of the Tasks tab does, rather than the fuzzy match of Quick search. A task
  that cannot run, and any task in a folder not trusted, is listed as the others, and choosing it says why it did not
  run. Are headings between the rows, the fuzzy match, or those tasks dimmed wanted instead?
- **Q744** — `worktree-setup.command-steps`: the shell of the commands. As tasks of the Tasks tab they run with the
  shell the tasks run with, that of `terminal.shellPath` or the system's own, which is PowerShell on Windows; the
  column of the tab of Activity ran them with `cmd /S /C` on Windows and `sh -c` elsewhere. A command written for
  `cmd`, with `copy`, `%NAME%` or, for Windows PowerShell 5, `&&`, no longer runs on Windows as it did; the extension
  runs them with the shell of VS Code's tasks, PowerShell there too. Should the commands keep `cmd` and `sh`, whatever
  the shell of the terminals?
- **Q745** — `activity.describe-task`, `activity.status-bar`: a command of a new worktree was among what is running
  while it ran, `Running <command> in <worktree>`, in the activity indicator and the tab of Activity. As a task it is
  not, as no task of the Tasks tab is: the count beside **Tasks** says that it runs, and the row of the words of
  `activity.describe-task` went. Should the tasks that run, or these commands alone, be listed among what is running?
- **Q746** — `worktree-setup.command-steps`, `tasks.view`: a command of a new worktree runs once. Its row has **Stop**
  while it runs and no **Run**, its menu **Stop** and **Copy command**, `Enter` in its terminal does not run it
  again, no group has it and **Run Task…** does not list it. The tab lists the commands of the last five worktrees
  made in the session, in each repository tab its own, those of a worktree made again under the same name taking the
  place of the earlier ones, and forgets them when the window closes. Should a command that failed be run again from
  its row, with those after it and what the plan does once they succeeded?
- **Q747** — `worktree-setup.command-steps`: `engine::TaskRunner` still runs `Task` steps itself, through pipes, as the
  column of the tab of Activity needed. The window now gives it only the steps a plan has after its commands, and the
  extension runs the commands as tasks of VS Code, so only the tests of the engine run a task with it. Should that part
  of the engine go?

### Of the Repositories view of the extension, from Q720

Questions of [D70](#d70--the-extension-has-a-repositories-view-of-its-own), asked while planning milestone M22; each
is built as it says until the maintainer answers otherwise.

- **Q720** — `repo.tabs` in the extension: the view is in the Source Control side bar, with Gitardo's other views,
  above them. Or should it be in Gitardo's panel beside the graph, as the side column is beside the timeline in the
  desktop, or in both?
- **Q721** — `repo.tabs` in the extension: no **+** and no **×**, VS Code's workspace saying which folders are open.
  Should **+** run VS Code's **Add Folder to Workspace…**, and the menu of a row **Remove Folder from Workspace**?
- **Q722** — `repo.tabs` in the extension: the view lists every repository Gitardo found in the workspace, the ones
  inside another and the ones VS Code's Git extension has not opened among them, as the picker of the toolbar does.
  Should it list only those VS Code's Source Control lists?
- **Q723** — `repo.select`: the picker of the repository in the toolbar of the graph stays beside the view. Should it
  go once the view is there, or stay only where the view is hidden?
- **Q724** — `repo.tabs` in the extension: the view is named **Gitardo Repositories**, and its command **Gitardo:
  Show Repositories**, since VS Code has a **Repositories** view of its own in the same side bar, as **Gitardo Graph**
  and **Gitardo Changes** are named beside VS Code's **Graph** and **Changes**. D70 and the roadmap call it
  **Repositories**. Should it be named so, with two views of that name one above the other?
- **Q725** — `repo.worktree-summary` in the extension: the engine follows the folders only once the view is opened,
  and is told what changed in them only while the view is in sight, what changed meanwhile being said when it is seen
  again. Each folder followed has a watcher of VS Code on all of it, the worktrees outside the workspace too, and a
  file a build writes in a worktree that is not shown, ignored by git or not, asks for a `git status` there, at most
  one every two seconds. Should git be asked first which paths it ignores, should the folders outside the workspace be
  left unwatched and read only when the view is opened or refreshed, and should the folders be followed from the
  start, so that the rows are there the moment the view is unfolded?
- **Q726** — `repo.tabs` in the extension: the menu of a row has **Open in terminal**, **Reveal in File Explorer**,
  **Show in Gitardo** and **Copy path**, under the names the menus of the worktrees have already, where the roadmap
  says **Open in Integrated Terminal**. A worktree and a submodule have what their menus have in the Branches view
  only when they are of the repository Gitardo shows, whose state those menus are made of and whose folder the engine
  runs their operations in: the row of a worktree of another repository cannot be renamed or removed from its menu
  until that repository is shown. Should the view read the worktrees and the submodules of every repository so that
  each row has its whole menu, the operation run in its own repository?
- **Q727** — `repo.group-tabs` in the extension: a folded row whose worktrees and submodules are not shown stands for
  the folder of its repository, since there is no tab to keep the one last shown, as a tab of the desktop keeps it. Should
  the workspace state remember the member last shown of each repository, a click on its folded row going back to it?
- **Q728** — `repo.worktree-summary` in the extension: the folder Gitardo shows is read by the engine once when the
  view opens and again when it is left, its row saying meanwhile what the state of the views says; and a read of a
  folder that is under way when an operation starts is not stopped, as the desktop does not stop it either. Should
  the folder shown be left out of what the engine follows, and should a read under way be stopped when an operation
  starts in its repository?
- **Q729** — `repo.tabs` in the extension: the view is there with a single repository that has neither worktrees nor
  submodules, one row, as the desktop's section is for its **+**, which the view does not have. Should it be hidden
  then, as the picker of the toolbar is with one repository?

### Of what shows under the pointer, from Q730

Questions asked while building milestone M23, which keeps what a row shows under the pointer there while the pointer
is on it; each is built as it says until the maintainer answers otherwise.

- **Q730** — rule R10.6: `cargo xtask check` refuses a widget declared in the statement that reads `hovered`, the form
  the **×** of **Repositories**, the **…** of the titles of the branch rail and the history button of a file had. It
  reads the text of a statement, not the types, so it does not follow the answer once it is kept in a variable or
  handed to a function, nor a widget declared by a function of the views rather than by the toolkit: two of the places
  of M23 had those forms and it would not have refused them. The test that rests the pointer on every sixteenth pixel
  of the window and compares two frames in a row finds them where it looks. Should the check go further, as by
  refusing every read of `hovered` in the views that a comment does not explain?
- **Q731** — `ui`: a widget is drawn inside another when its rectangle is within the other's, on the same layer, with
  a pixel of slack; the toolkit does not record which widget declared which. A button that sticks further out of its
  row would take the pointer from the row again, and a widget that lies wholly within a row without being of it would
  keep the row lit. No place of the window has either today. Should the toolkit record what is declared inside what
  instead, as a list does for its rows?
- **Q732** — the rows of the timeline, of the files of a commit, of a comparison and of the branch rail, and the
  headings of the side column, are now lit as the row under the pointer while the pointer is on a label, a button or
  a chevron they hold; before, the row went dark there, the label or the button being the topmost widget. The rows of
  the list of all the labels of a commit are lit under the pointer for the same reason, which they never were. Is
  that the look wanted everywhere, or should some of them stay as they were?
- **Q733** — `stash.pane`: the title of the Stashes list is lit whole under the pointer, **Stash all changes…**
  included, as the titles with **…** are; before, the room of the button stayed dark. Is that right?
- **Q734** — `activity.what-is-running`, `activity.said`: the rows of the tasks (`views/src/activity/tasks.rs`) and
  what was said in the status bar (`views/src/activity/said.rs`) were being changed by milestone M18 while M23 was
  built, and moved to `contains_pointer` and `Ui::is_pointer_within` when the two were merged. Neither shows a control
  only under the pointer, so they have no test of the window of their own beyond the one that rests the pointer all
  over it.
- **Q735** — while the main button is held on a widget and the pointer leaves it, nothing it passes over is lit and
  nothing shows its buttons, as nothing is `hovered` then; a button pressed whose row the pointer leaves is drawn no
  more until the release. A browser keeps the row of the press lit. Should a row keep what it showed while a press
  that started on one of its buttons is held?

### Of the Changes section of the side column, from Q760

Questions of [D71](#d71--changes-a-section-of-the-side-column-whose-files-open-their-diffs), asked while planning and
building milestone M24; each is built as it says until the maintainer answers otherwise.

- **Q760** — `changes.pane`: the Changes page stays, opened whole by the Changes view of the bar of views, by
  **Review** in the draft of the timeline and by **Show changes** in Quick search, so that with the page whole and
  the section open the same commit box and the same list are on screen twice. Should the page go now that the section
  is there, the three ways showing the side column at **Changes** instead, with the keyboard in its message box?
- **Q761** — `changes.section`: the commit box, its message, **Commit** or **Amend**, **Amend last commit**, the
  sparkle and the identity, is in the section, as it was in the column of the page. Does it belong there, or should
  the section hold the list alone, the message staying in the draft of the timeline and in the page?
- **Q762** — `changes.pane`: the buttons of the heading of the list that the width does not hold go into **…** at
  its right. Planned: they leave the heading in this order, the first to go first: **View as tree** or **View as
  list**, **Stash only the staged changes…**, **Save all**, **Stash all changes…**, **Discard all changes**, **Open
  all changes in one Diff page**, which goes last; the heading keeps room for its box, its name and its count. Which
  should stay?
- **Q763** — `changes.open`: a click on a file shows its diff in Gitardo Desktop, `changes.openOnClick` being `diff`
  by default there; the extension keeps `gitardo.changes.openOnClick` at `file`, its default since the setting was
  made. Should the extension's default become `diff` too? It would change what a click does for whoever never set
  it.
- **Q764** — `changes.row-menu`: the rows of the **Gitardo Changes** view of the extension keep their buttons, which
  show beside the name. Should they go into the context menu of the row there too, as in the desktop? The card is
  *Planned* in the extension until this is answered.
- **Q765** — `changes.row-menu`: the menu of a row opens by the menu key on the row that has the keyboard, as every
  context menu of the window does (`NamedKey::ContextMenu`); `Shift+F10`, which opens a context menu on Windows and
  Linux where the keyboard has no menu key, opens none in the window today. Should the toolkit read `Shift+F10` as
  the menu key, for every context menu?
- **Q766** — `changes.beside-file`: when the file shown in the middle of the window leaves the list, committed or
  discarded, the Changes page is shown whole in its place, as before M24, beside the section that lists the same
  files. Should the timeline come back instead while the section is what lists them?
- **Q767** — `repo.side-column`: the line that is dragged is the one under an open section that has another open
  section under it, and it sets the height of the section above it; the last open section takes the rest. With
  **Changes** folded between **Repositories** and **Branches** open, the line under **Repositories**, above the
  heading of **Changes**, is the one dragged, and the line above the heading of **Branches** is not. Is that the
  line expected?
- **Q768** — `changes.section`: the section starts 280 logical pixels high, its heading included, or as tall as what
  it shows when that is less, so that a repository with two changed files leaves the rest to **Branches**. Is that
  the height wanted where nothing was dragged?
- **Q769** — `changes.section`: its heading counts the files of the list and the files in conflict together,
  `CHANGES 3`, and says `CHANGES` alone when there are none and while no repository is shown. Should the files in
  conflict be counted apart, or the count be drawn as a number in a circle as VS Code draws it?
- **Q770** — `changes.row-menu`: the menu has **Stage** on a file with something not staged and **Unstage** on a
  file wholly staged, which is what a click on its box does. A file partly staged has **Stage** alone. Should it have
  both?
- **Q771** — `changes.section`: in the narrow layout the section is in the side column opened over the timeline, and
  a file clicked there opens under the column, which stays open until a click outside it or `Escape`, as it does when
  a repository or a branch is chosen there. Should opening a file close the column?
- **Q772** — `changes.row-menu`: each row of a file takes the keyboard by `Tab`, so that `Enter` opens it and the
  menu key opens its menu; a list of two hundred files is two hundred stops of `Tab`. Should the list have a cursor
  moved by the arrows, as the timeline has, and be one stop?
- **Q773** — `changes.section`: the list of the changes, with its tree, is now worked out at every frame while the
  side column is shown, where before it was only while the Changes page was open. It is a pass over the files of the
  working tree, quick for a few hundred files; with tens of thousands changed, should it be kept between frames until
  the repository is read again?
- **Q774** — `changes.section`: with the Changes page shown and the section open, the commit box and the list are
  drawn twice, in the section and in the page, which share what is typed and ticked. Should showing the whole page
  fold the section while it is shown, or should the page, with the section open, show something else?
- **Q775** — `changes.beside-file`: a file opened from the section shows the Changes page with the file alone, and
  its trail reads `Timeline › Changes › a.txt`; **Changes** there shows the whole page, with the list in the section
  too. Should that step of the trail go while the section is open, so that `Alt+Left` comes back to the timeline?
- **Q776** — `changes.section`: tests of the Changes page, of the branch rail and of the stashes in a window 520
  logical pixels high fold the **Changes** section first, since a third open section leaves the rail too little height
  for what they look at. Is 520 still the height the window tests should assume, or should they use a taller window?

### Of how the graph of the extension loads, from Q780

Questions of milestone M25 and of [D72](#d72--the-list-of-commits-keeps-its-length-while-its-commits-are-read-again-proposed),
asked after the graph of the extension was watched loading on a clean build on 2026-11-18; each is built as it says
until the maintainer answers otherwise.

- **Q780** — `graph.load-more` in Gitardo Desktop: a page of a read that is not the rows listed cuts the rows there
  (`Stream::take` of `app/src/store/timeline/stream.rs`), and the list brings where it is scrolled to back within its
  rows at each frame (`ui/src/widget/list/mod.rs`). So after a commit or a fetch the timeline of the desktop, scrolled
  far down, would be left at the end of its first page as the extension's was. Read in the code, not seen in the
  window. Should the desktop keep the length of its list as D72 says? Built so, phase 7 of M25: a window test scrolls
  the timeline to the end of 3,000 commits, makes a commit, and finds it there at each page, where before the fix the
  row **Loading more commits…** under the first page came into sight.
- **Q781** — `graph.read-commits` in the extension: **Refresh**, a repository chosen again and a change of the settings
  read every commit again and send every row to the views again, where the desktop leaves the rows alone while the
  pages of the new read are the rows listed (D54: a read that finds the same commits changes none of the rows). So do
  a branch or a tag made, and a fetch that brings nothing the graph lists: the references moved, the read is another,
  and its 56,000 rows are the same. Built, phase 6 of M25: `EngineGraph` compares the pages of a read that starts
  again with the commits of the read before, and keeps them, with their layout, while they are the same; from the
  first that is not, the rows are cut there and laid out again. Should **Refresh** keep asking git for every commit,
  or only for those of the first page when they are the same?
- **Q782** — D72: under the last commit read, the list that keeps its length shows the rows it had before, dimmed
  after 150 ms as the whole list is until the first page of another history, without their labels and taking no click,
  for the second or two the pages take on 56,000 commits. They are the commits of before the read: after a commit made,
  each is one row further down once it is read again. Built so. Should those rows be empty instead, or keep their
  labels?
- **Q783** — D72: the list keeps the row it is scrolled to, not the commit: after one commit made, what is in sight is
  one row further down, and after a fetch of thirty, thirty. Should the list go to the commit that was at the top of
  what was in sight once it is read, when it was not scrolled meanwhile?
- **Q784** — `graph.fit-width` in the extension: on the first read of a repository the graph gets wider as pages with
  more lanes come (48 px after the first page of the large repository, 62 px after the fifteenth), and the messages
  move to the right with it. Built: nothing for the first read; while the same history is read again the graph keeps
  the width it had (D72). Should the first read keep the graph at the width of its first page until it ends, or the
  width the repository had the last time it was shown?
- **Q785** — Q521: the pages that come within 150 ms go to the views together, and on the large repository they are
  two or three messages of 12,000 to 29,000 rows, each of which the view takes some 100 ms to draw. Should a message
  hold no more than a few thousand rows, so that the list grows evenly? Recommended: no, as long as no frame takes
  longer than 200 ms.
- **Q786** — `graph.load-more` in the extension: a message with the rows of a page carries the whole state of the
  repository, its 2,375 references and its 2,000 changed files on the large repository, which did not change. Built:
  it goes only to the views that list commits. Should the pages have a message of their own, with the rows and
  whether there are more?
- **Q787** — `search.history` in the extension: what a search of the whole history found was asked of git again at
  each message with more commits, while the pages of a read came, since the commits listed changed. Built: it is asked
  again when the commits listed are others, not when more of them come under the same ones.
- **Q788** — `extension/test/perf/vscode.mjs` gave the throwaway VS Code no `gitardo.engine.path`, so that since stage
  10 of the transition it found no engine in a checkout and waited for commits that never came; and it waited for a
  next page of commits after scrolling to the end, which since D54 comes without being asked for, or not at all. Built:
  it takes the engine as the end-to-end suite does (`engineSetting`), and waits for a next page only while the last
  row says more are loading. Its scenarios QA1 to QA4 of [the quality page](extension/12-quality.md) were measured
  before D54: should QA3, the next page in about 300 ms, become the time to the last commit of the large repository?
- **Q789** — `extension/test/perf/graph-load.mjs` prints what it measured and fails nothing. Should it fail when a
  frame of the view takes longer than some time, or when the list is not where it was scrolled to after **Refresh**,
  and run in the pipeline with the window tests?

### Of the search in the files, from Q800

Questions of milestone M26 ([D73](#d73--search-a-page-that-finds-files-folders-and-text-in-the-worktree-shown)), asked
while it is planned and built; each is built as it says until the maintainer answers otherwise.

- **Q800** — `file-search.page`: the mode **Symbols** of Search Here is left out, since its symbols come from the
  language servers of VS Code and Gitardo runs none. Should Gitardo find symbols some other way, as from the
  tokenizers that color its code (`file-view.highlight`), or wait for language servers?
- **Q801** — `file-search.page`: the scopes are **Repository**, **Changes** and the one **Search here** named. Should
  a scope be saved with its filters as a tab, for the repository or for every repository, and should scopes be read
  from a file the team shares, as Search Here reads them from the settings of the workspace: from
  `.gitardo/settings.json`?
- **Q802** — `file-search.page`: the page searches the worktree shown, chosen in the side column, where Search Here
  has a selector of projects. Is a search across every repository open in the window wanted, its results under the
  name of each?
- **Q803** — `file-search.page`: what is found cannot be replaced. Is **Replace** wanted, in one file or in all of
  them, and as an operation with its preview and its undo?
- **Q804** — `file-search.page`: the search is a page. Search Here is also a tab of the bottom panel and a dialog that
  previews in the editor. Is either wanted here: a tab of the bottom panel beside **Terminal**, or the results in the
  picker of Quick search?
- **Q805** — `file-search.page`: the scope of the open files of Search Here is left out. Should the files of the File
  pages open be a scope?
- **Q806** — `file-search.pathspecs`: with **Hidden** off, as it starts, a file or a folder whose name starts with a
  dot is not searched, as in Search Here: `.github`, `.vscode` and `.gitignore` are left out though git tracks them.
  In a program for git, should **Hidden** leave out only the names with a dot that git does not track, or start on?
- **Q807** — `file-search.read-text`: a regular expression is Perl's (`git grep -P`) where git was built with PCRE,
  as Git for Windows and most others are, and POSIX extended (`-E`) elsewhere, where a class such as `\d`, the edge of
  a word `\b` and lookaround are not read; **Find** in a file (`file-view.find`) reads those of the `regex` library,
  with no lookaround. One window has two forms, three on a git without PCRE. Is that acceptable, or should the text
  be matched in one form everywhere, as by a searcher written here over `regex` (rejected in D73 for what it costs)?
- **Q808** — `file-search.pathspecs`: with a folder named by **Search here**, a pattern that is a path from the top
  (`./src`, `src/app`) is from that folder, since git runs there; in Search Here it stays from the top of the
  workspace folder. Should it be from the top of the worktree in every scope?
- **Q809** — `file-search.read-text`: the files of a submodule are not searched, and a submodule is one name in the
  list, the folder git tracks for it, as in the Files page. Should the search enter the submodules that are
  initialized (`git grep --recurse-submodules`, which does not search untracked files)?
- **Q810** — `file-search.read-text`: the text is searched on disk, so that edits not saved in a File page are not
  found, as in Search Here; the preview shows the file as it is on disk too. Should the files open with edits not
  saved be searched as they are in the editor?
- **Q811** — `file-search.read-text`, `file-search.rank-names`: the search stops at 5,000 lines of text, lists at most
  2,000 names, 50 folders and 100 files in **All**, previews a file of at most 1 MB, and follows no symbolic link;
  Search Here has settings for the first, for the size of a file searched and for the links, and a setting of
  patterns always excluded. Should any be a setting of Gitardo?
- **Q812** — `graph.view-bar`: **Search** in the bar of views has the magnifying glass, which the button of Quick
  search has in the header too. Should it have an icon of its own, as Lucide's glass over lines of text?
- **Q813** — `file-search.page`: `Ctrl+Enter` of Search Here opens a result to the side. Gitardo has pages, not sides;
  it is left out. Should it open the file beside the results, in place of the preview, as the Files page opens a file
  beside its tree?
- **Q814** — `file-search.open`: the context menu of the Files page gets **Search here** alone, not **Include in
  search**, **Exclude from search** and **Always exclude** of Search Here. Are they wanted?
- **Q815** — `file-search.preview`: the preview of a folder lists what it holds and is not browsed by clicking, as it
  is in Search Here; `Enter` on a folder shows it in the tree of the Files page, opened. Should the preview be
  browsed, and should `Enter` narrow the search to the folder instead?
- **Q816** — `file-search.read-text`: git marks the matches of a line with the escape sequence of a color of
  Gitardo's own. A line of a file that holds that very sequence would be marked wrongly. No file seen has it; is a
  check wanted all the same?
- **Q817** — `file-search.remember`: what is searched is remembered for each repository of the workspace, by its
  folder, not once for the workspace as Search Here does, since each repository open has its own page. Is that right?
- **Q818** — `file-search.page`: the text is searched again at each key, the search before stopped, with no pause
  after the last key, where Search Here waits a moment. On a very large repository each key starts a git that is
  stopped at the next. Should it wait some 150 ms after the last key?
- **Q819** — `file-search.page`: on Windows and Linux `Alt` with a key now types nothing in any box or editor, so that
  `Alt+C` reaches the page while its box has the keyboard; with `Ctrl` too it still types, as `AltGr` does. On macOS
  the keys of the page are `Ctrl+Option+C` and the like, as the blame's are, since `Option` with a key types a
  character there; not tried on a Mac. Is a keyboard layout known whose characters need `Alt` alone on Windows or
  Linux, which would no longer type?
- **Q820** — `file-search.open`: in the Diff page text is selected only in the side that is edited, the working tree;
  the other side, and both sides of a diff of commits, choose a line and select no text, so the key there leaves what
  the box held. Should the line chosen on such a side become what is looked for, as a selection of it would?
- **Q821** — `file-search.open`: `Ctrl+Shift+F` shows the page wherever no widget uses the key, a File page with the
  keyboard too; the terminal of the bottom panel sends it to the shell while it has the keyboard, as `Ctrl+F`, where
  it lets `Ctrl+K` and `` Ctrl+` `` through to the window. Should the terminal let it through as well?

### Of the images, from Q840

Questions of milestone M27 ([D74](#d74--images-are-drawn-where-their-files-are-shown)), asked while it is planned and
built; each is built as it says until the maintainer answers otherwise.

- **Q840** — `file-view.image`: an SVG opens in **Preview**, and the switch is kept for the page while it is open, as
  for Markdown; there is no setting such as `markdown.openAsPreview`. Should one say whether an SVG opens as its
  picture or as its text?
- **Q841** — `file-view.read-image`: a GIF shows its first frame, and an animated WebP or PNG too. Should an animation
  play in the File page, and stop while the window is in the background?
- **Q842** — `diff.image`: the two versions are side by side. Should the page offer the other ways image tools have: a
  slider that shows one side left of it and the other right of it, one drawn over the other with a weight to choose,
  or the pixels that differ marked?
- **Q843** — `file-view.image`: the ground behind what is transparent is a pattern of squares in two greys close to the
  ground of the page. Should it be chosen, as plain dark, plain light or the squares?
- **Q844** — `file-view.image`: an SVG is either a picture or its text. Should **Source** show the picture beside the
  text, drawn again as it is edited?
- **Q845** — `diff.image`: an SVG opens in the Diff page as its pictures, **Image**, with **Text** for the diff of its
  lines. Is **Text** the better start for a file most people change by its text?
- **Q846** — `commit-page.images`: an SVG shows its lines in the page of a commit, as any text file, with **Show the
  images** on its header. Should its pictures show instead, or above its lines?
- **Q847** — `diff.image`: in the extension a diff of an image opens VS Code's diff editor with its preview of images,
  also when the Flow Diff is on, since the Flow Diff draws lines. Should the Flow Diff draw the two images itself?
- **Q1300** — `file-view.image`: a picture larger than the page is moved by dragging and by the wheel, across with
  `Shift`, with no scroll bars: the scroll bars of the toolkit belong to its scroll areas, which take the wheel that
  `Ctrl` with the wheel zooms with. Should the page have scroll bars of its own around the picture?
- **Q1301** — `commit-page.images`: the page of a commit reads as images only the binary files whose name ends as an
  image does, so that a commit of hundreds of binary files does not read them all, and keeps their place before they
  are read; a PNG named `logo.dat` says **Binary file.** there, while the Diff page, which reads one file, draws it.
  Should the page read every binary file shown, and take the place of a picture only once it is read?

### Of the name, Wayland and GitHub Copilot, from Q860

Questions of milestones M28, M29 and M30
([D75](#d75--gitardo-by-its-name-wayland-of-its-own-github-copilot-as-a-provider)), asked while they are planned and
built; each is built as it says until the maintainer answers otherwise.

- **Q860** — The name: the window, the taskbar and a release say **Gitardo**, while the documents, the comments of the
  code and the CHANGELOG of the desktop keep *Gitardo Desktop* where they tell the window from the extension, as
  AGENTS.md does. Should the documents say *Gitardo* too, and name the window another way, such as *the desktop app*?
- **Q861** — The folder of the settings stays `Gitardo Desktop` (in `%APPDATA%`, `~/.config` and
  `~/Library/Application Support`), and so do the names of the secrets (`Gitardo Desktop/…` on Windows, the service
  `Gitardo Desktop` on macOS, the header of the file on Linux), since they are stored data. Should they move to
  `Gitardo`, with Gitardo moving what it finds under the old name once?
- **Q862** — `ai.copilot`: Gitardo finds the `copilot` program on the `PATH` and does not install it; without it, the
  refusal links to GitHub's page on installing the CLI. Should Gitardo download the CLI itself, as the Copilot SDK can,
  or should a setting give the path of the program?
- **Q863** — Screen readers: `accesskit` is built in, but no one has heard Gitardo with Narrator, Orca or VoiceOver.
  Should a pass with each go into **Before a release**, or into a milestone with what it finds?
- **Q864** — `ai.copilot`: each question to Copilot counts against the requests of the user's subscription, as in
  VS Code. Should the settings page or the review say so before the first question?
- **Q865** — The archives of a release are named `gitardo-<version>-windows-x64.zip`, `gitardo-<version>-linux-x64.tar.gz`
  and `gitardo-<version>-macos-arm64.tar.gz`, no longer `gitardo-desktop-…`. Is that the name?
- **Q1350** — `ai.copilot`: the protocol of the GitHub Copilot CLI was read from the Copilot SDK's client for Rust
  (`github-copilot-sdk` 0.1.0), not from a CLI run, and is tried against a fake: the flags of its server mode, the
  answer to `permission.request` (`kind` `reject`, where older CLIs took `denied-interactively-by-user`) and the
  shape of `models.list` may differ in the CLI a user has. Should **Before a release** try each part against the CLI
  of the day, and the card name the version that passed?
- **Q1380** — The clipboard of Wayland (M29): `arboard`'s Wayland part speaks `ext-data-control` or
  `wlr-data-control`, which KDE Plasma, Sway, Hyprland and the other compositors of wlroots offer, and GNOME's
  (Mutter 51) and Weston do not. There Gitardo falls back to the clipboard of X11, through XWayland, as before; a GNOME
  started without XWayland leaves Gitardo with no clipboard, and copying says so as an error. The core protocol of
  Wayland (`wl_data_device`, which every compositor has, through a library as `smithay-clipboard` on the connection
  `winit` opened) would reach GNOME too, but only while a window of Gitardo has the keyboard, and the clipboard would
  need the window where it is made (`app` makes one on the thread of an operation, which has none, to read what an
  operation is given from the clipboard). Should it come, for
  GNOME without XWayland?
- **Q1381** — `window.title-bar` (M29): on X11 the menu of the window is asked with `_GTK_SHOW_WINDOW_MENU`, which
  the window managers GTK's own windows rely on read, as Mutter and Xfwm; a window manager that does not read it
  leaves the right click with nothing, and no one has tried it on each. GTK reads `_NET_SUPPORTED` first and draws a menu
  of its own when the message is not listed. Should Gitardo do so too, with **Minimize**, **Maximize** and **Close**
  in a menu of its own where the window manager has none?

### Of Ask Gitardo, from Q866

Questions of milestone M31 ([D76](#d76--ask-gitardo-how-to-do-something-answered-from-the-catalog)), asked while it is
planned and built; each is built as it says until the maintainer answers otherwise.

- **Q866** — `help.page`: the page has no key of its own; it is opened from Quick search and the Help menu. Should
  `F1` open it, as many programs open their help?
- **Q867** — `help.page`: the header has no button for it. Should a **?** beside the button of Quick search open it?
- **Q868** — `help.question`: nothing of the repository is sent, so an answer cannot say "your rebase stopped at the
  third commit". Should the page have **Include what the repository is in**, off for each question, that sends the
  branch checked out, the operation in progress and the counts of changed and conflicted files, never a path or a diff?
- **Q869** — `help.page`: the conversation is forgotten when the page closes. Should the last conversations be kept,
  per window, as the Chat of VS Code keeps its own?
- **Q870** — `help.ask`: the questions are asked of the model and with the effort of `ai.model` and `ai.effort`, which
  are set for resolving conflicts and drafting messages; a high effort makes an answer slow. Should Ask Gitardo have
  `help.model` and `help.effort`, empty for those of `ai.*`?
- **Q871** — `help.show-me`: a feature that needs something chosen first opens its place and says what to choose.
  Should the control itself be lit for a moment, a menu opened at its entry, which needs each control to know the card
  it belongs to?
- **Q872** — `help.choose-cards`: at most 12 cards are given to the second request. Is that enough for a question
  that goes across areas, as "how do I move my last three commits to a new branch and push it"?
- **Q873** — `help.page`: in the extension, the Chat needs a model of VS Code, which most users have through GitHub
  Copilot. With none, **Gitardo: Ask How To…** says so, as the draft of a message does. Should the extension then ask
  in a box of its own, with an AI provider as the desktop does?
- **Q874** — `help.guide`: a card Specified is left out of the guide, so a feature planned is answered as one Gitardo
  does not have. Should the answer say it is planned, with its milestone?
- **Q875** — `help.ask`: each question is two requests to the model, and with GitHub Copilot each request counts
  against the user's subscription (Q864). Should the first request be skipped when the question names a feature by its
  title, or be asked of a smaller model?
- **Q1351** — `help.page`: the card put **Ask Gitardo…** in the Help menu, but the window has no menu bar, and its
  title bar draws none (`window.title-bar`). It is the last entry of the **…** menu of the header, after **Theme…**,
  in a group of its own. Should the window have a menu of help, with **Ask Gitardo…**, **Welcome** and the
  documents, in the title bar or behind a **?** (Q867)?
- **Q1352** — `help.page`: the card had the question cancelled from the status bar too, but its activity indicator
  shows the Activity tab when clicked and cancels nothing that runs. **Stop** on the page cancels it. Should the
  indicator, or the row of the Activity tab, offer **Cancel** for what can be cancelled: a question to the AI provider,
  a read, a fetch?
- **Q1353** — `help.page`: an input box of the window has one line, so the box that grows to 6 lines is the editor of
  code, without its numbers of lines, in the font of code. Should the toolkit have a box of several lines in the font
  of the text, for this box and for the message of a commit?
- **Q1354** — `help.show-me`: a page that opens only on something chosen (the Diff, Merge and File pages on a file, the
  page of a rebase's steps while one is under way) cannot be opened by a button with nothing to open it on, so its
  button is **Show where**, which shows the place it is opened from. Should the button open it on the file selected when
  there is one?
- **Q1366** — `help.ask`: the Chat writes the answer as the model writes it, and cannot take back what it wrote, but
  the model writes a feature as `[[` its identifier `]]`, which the engine reads into the title of its card only once
  the answer is whole. So `host/languageModel` of the second request carries `features` (version 1.11), the identifiers
  and titles of the cards chosen, and the extension writes each `[[id]]` as the bold title as it comes, holding back a
  `[[` not closed yet; the engine's answer then adds only what came after. Should the engine rather stream the read
  answer itself, with a notification of its pieces, so that the extension reads nothing of the answer?
- **Q1367** — `help.show-me`: the desktop has at most 4 buttons under an answer; the card of the extension has a
  button for each feature named that has a command, so the Chat has as many as the answer names. Should it have 4 at
  most too?

### Of cloning and creating a repository, and of a shallow clone, from Q1050

Questions of milestone M32 ([D77](#d77--clone-and-create-a-repository-and-the-history-of-a-shallow-clone-proposed)),
asked while it is planned; each is built as it says until the maintainer answers otherwise.

- **Q1050** — `repo.clone`: the window has no menu bar and the title bar it draws has no **File** menu, so **Clone a
  repository…** and **Create a repository…** go into the menu of **+** in the heading of **Repositories**, after
  **Open folder…**, as well as on the Welcome page and in Quick search. Should they be in the **…** menu of the header
  too, or should the title bar get a menu of its own for what opens a repository?
- **Q1051** — `repo.clone`: clone and create are operations of the engine, given the context of no repository, their
  steps run in the folder chosen, so that they have the command preview, the log and the **Activity** tab as every
  operation has. Should they rather be functions of the store, as **Open folder…** is (Q43), with their one git
  command run by the store?
- **Q1052** — `repo.clone`: the URL box starts with the text of the clipboard when it is one line that looks like the
  URL of a repository, as many clients do; reading the clipboard is a host question. Is that wanted, or should the box
  start empty?
- **Q1053** — `repo.clone`: credentials are git's own; with `GIT_TERMINAL_PROMPT=0` a repository that needs a password
  git's helper does not have fails with git's message. Should Gitardo say more in that case, such as how to set up a
  credential helper or an SSH key, or ask for a token and give it to git for that clone alone?
- **Q1054** — `repo.clone`: the clone is added to the workspace open and shown in a tab, without asking, where **Open
  folder…** asks **Replace the workspace** or **Add to the workspace**. Should the clone ask the same, or open in a new
  window?
- **Q1055** — `repo.clone`: a shallow clone fetches only the branch checked out, as `--depth` makes git do; the question
  of the depth says so. Should it add `--no-single-branch`, so that every branch is fetched to the same depth, and
  `--shallow-submodules` for the submodules?
- **Q1056** — `repo.clone`: the last line of progress git prints is the detail of the row of the clone in the
  **Activity** tab. Should the fetch, the pull, the push, `sync.deepen` and `sync.unshallow` ask git for their progress
  too, which costs nothing but the reading of what git prints, and should the row draw a bar of the percentage?
- **Q1057** — `repo.clone`: once it runs, a clone cannot be stopped from the window, as no operation can. Should the row
  of the **Activity** tab have **Stop**, which ends git and deletes the folder of the clone, since git does not always
  take it away when it is ended?
- **Q1058** — `repo.folder-from-url`: `submodule.add` has its own code for the same rule. Should it use this function,
  in the phase that builds it?
- **Q1059** — `repo.init`: **Create a repository here**, on a workspace of several folders none of which is a
  repository, creates it in the first. Should it ask which, among the folders of the workspace?
- **Q1060** — `repo.init`: a folder inside a repository is asked about, then a repository is created in it; the files
  the repository around it tracks there stay tracked by it. Should Gitardo refuse instead, or say which files the
  repository around it tracks in that folder?
- **Q1061** — `repo.init`: without `init.defaultBranch`, the first branch is asked, `main` by default, where git 2.53
  says `master` and suggests setting the key. Should Gitardo set `init.defaultBranch` in the user's configuration of
  git when asked, so that the question is not asked again?
- **Q1062** — `graph.shallow-end`: the line of a commit whose parents were not fetched goes on under its dot, dashed, to
  the bottom of its row. Is that the mark wanted, or a mark beside the dot, or a label **shallow** on the row, as git
  decorates such a commit `grafted`?
- **Q1063** — `sync.deepen`: **Load more history** asks how many commits, 100 by default. Should it ask nothing and
  fetch 100, or as many as `graph.pageSize`, at each click?
- **Q1064** — `repo.clone`: the depth is a number of commits; `git clone --shallow-since=<date>` and
  `--shallow-exclude=<ref>` are left out, and so is `--filter=blob:none`, a partial clone that fetches the files only
  when they are needed. Are any of them wanted?
- **Q1065** — `graph.shallow-end`: in a shallow clone, the comparison of two branches, the blame and the history of a
  file stop at the commits fetched, and say nothing of it. Should those pages say that the history is shallow, with
  **Load the whole history**?

### Of staging the lines selected, from Q1070

Questions of milestone M33 ([D78](#d78--stage-unstage-and-revert-the-lines-selected-in-a-diff-proposed)), asked
while it is planned; each is built as it says until the maintainer answers otherwise.

- **Q1070** — `diff.select-lines`: on a side that is not edited a click chooses a line, and `Shift` with a click or an
  arrow selects rows without selecting text, so that nothing can be copied from that side. Should the side that is
  not edited select text as the other does, its rows taken from the text selected?
- **Q1071** — `diff.select-lines`: the keys are `Alt+S`, `Alt+U` and `Alt+R` on Windows and Linux, and `Ctrl+Option`
  with them on macOS. VS Code has `Ctrl+K Ctrl+Alt+S` for **Stage Selected Ranges** and no default for the other two.
  Are these the keys wanted, and should the three be buttons on the band of a change too while lines of it are
  selected?
- **Q1072** — `diff.lines-patch`: in a diff of the working tree against `HEAD` with part of the file staged, the rows
  selected are placed in the index by the lines of the working tree to stage, and by those of `HEAD` to unstage, as a
  change is. A line staged and then changed again in the working tree is staged as it is now when its row is
  selected. Is that what is expected?
- **Q1073** — `diff.stage-lines`: as for a change, the lines of a renamed file are not staged. Should they be, the patch
  made against the new name in the index once the rename is staged?
- **Q1074** — `diff.revert-lines`: the lines are reverted by an edit of the side of the working tree, then saved, as a
  change is; the maintainer asked for `git apply --reverse` on the working tree. The edit keeps `Ctrl+Z` and what is
  typed and not saved, and works against a commit or the index alike. Is the edit acceptable, or should the plan be a
  git command, so that the command preview and the log show it?
- **Q1075** — `diff.stage-lines`: after the lines are staged the selection is cleared. Should it stay, so that
  **Unstage lines** takes them back at once?
- **Q1076** — `diff.lines-patch`: the lines of an untracked file are staged by a patch that creates the file in the index
  with mode `100644`, or `100755` when git sees it as executable. Is `git add --intent-to-add -- <file>` before the
  patch wanted instead, so that the file is in the index, empty, first?
- **Q1302** — `diff.lines-patch`: the rows selected in a diff of the working tree against `HEAD` are placed in the
  index by the lines of `HEAD` that the index has unchanged, and a line of `HEAD` changed in the index by the line it
  faces there. Should a selection that touches a line staged already be refused, rather than placed so?
- **Q1303** — `diff.stage-lines`: the lines of a file the index does not have create it there with mode `100644`, since
  the versions an operation reads are bytes without the mode git gives the file; a script staged by lines loses its
  executable bit until it is staged whole. Should the read give the mode, so that `100755` is used as Q1076 says?

### Of the signature of a commit and the options of the commit box, from Q1090

Questions of milestone M34 ([D79](#d79--the-signature-of-a-commit-shown-and-the-options-of-the-commit-box-proposed)),
asked while it is planned; each is built as it says until the maintainer answers otherwise.

- **Q1090** — `details.read-signature`: the signature is checked for the commit selected alone, after its details are
  shown, and checked again each time it is selected. Should what git said of a commit be kept for the session, since a
  commit does not change, and what git says of its signature changes only with the keys or the allowed signers?
- **Q1091** — `details.signature`: a commit not signed has no line **Signature**. In a repository where every commit is
  signed, a commit that is not is the one to notice. Should **Not signed** be said when `commit.gpgSign` is on, or
  when the commits around it are signed?
- **Q1092** — `details.signature`: nothing is drawn in the timeline for a signature, since `%G?` checks every signature
  of every page. A mark of the commits that carry a signature, without checking it, could be read from their objects
  with `git cat-file --batch`. Is such a mark wanted, and is a check of the signatures of the commits in sight, in the
  background, worth what it costs?
- **Q1093** — `commit.options`: a tick changed holds for the next commit alone. Should **Sign this commit** and **Add
  Signed-off-by** rather keep what was ticked for the repository, in `state.json`, and only **Skip the hooks** go back
  after each commit?
- **Q1094** — `commit.options`: the co-authors are emptied after each commit, so that a pair that works together for a
  day chooses them again for each commit. Should they stay until taken away, said under the box all the while?
- **Q1095** — `commit.option-arguments`: the line is `Co-authored-by`, which GitHub reads in any case; some write
  `Co-Authored-By`. Is the form chosen right, and should a line of the message in another case count as the same?
- **Q1096** — `commit.read-authors`: the authors are those of the last 10,000 commits of the branches, the remote
  branches and the tags. Is that enough for a large repository, and should the authors be kept between the times the
  picker opens?
- **Q1097** — `commit.options`: only `Co-authored-by` and `Signed-off-by` are added. Should other trailers be offered,
  as `Reviewed-by` and `Fixes`, or those that `trailer.*` of git's configuration defines?
- **Q1098** — `commit.options`: the options are of commits alone. Should **Create a tag** (`tag.create`) offer to sign
  the tag, `git tag -s`, and the details of a tag say its signature?
- **Q1099** — `commit.options`: signing every commit is set in git's configuration, which Gitardo reads and does not
  write. Should **Sign this commit** offer **Always sign in this repository**, which runs `git config commit.gpgSign
  true`?
- **Q1100** — `commit.options`: **Skip the hooks** has no danger, and the commit runs without asking when
  `commandPreview` is `off`. Should a commit that skips the hooks always show its plan first, since a hook may be what
  keeps a secret out of the repository?

### Of upstreams, the tags of a remote and branches with no history, from Q1110

Questions of milestone M35 ([D80](#d80--upstreams-set-and-taken-away-the-tags-of-a-remote-checked-branches-with-no-history-proposed)),
asked while it was planned; each is built as it says until the maintainer answers otherwise.

- **Q1110** — `branch.set-upstream`: the pick lists the remote branches as of the last fetch, and a branch whose remote
  branch does not exist yet gets its upstream from its first push. Should the pick end with **Push to `<remote>` as
  `<branch>`…**, which runs the first push of `sync.push`?
- **Q1111** — `branch.set-upstream`: local branches are not listed, though git lets a branch follow another local branch
  (with `.` as its remote, which `branch.fast-forward` already reads). Should they be listed, after the remote
  branches?
- **Q1112** — `branch.set-upstream`, `branch.unset-upstream`: neither is taken back by Undo, as `branch.rename` is not.
  Should the journal keep the upstream before, so that Undo right after sets it again or takes it away, as it deletes a
  branch created only?
- **Q1113** — `tag.remote-marks`: proposed, as the maintainer asked to be asked. Once a remote was checked, a tag it
  lacks has `cloud-off` after its name, one it has under another object `cloud-alert`, and the title of the **Tags**
  list counts them; nothing is marked before a check. Are the marks wanted, and is the count in the title?
- **Q1114** — `tag.read-remote-tags`: the remote is asked for its tags only when the user asks for something that needs
  them, never with a fetch, so the marks may be old. Should a fetch of that remote ask for its tags too, at the cost of
  one more connection, and of credentials asked again where the remote asks for them?
- **Q1115** — `tag.push-all`: with every tag the remote lacks ticked, the plan is `git push <remote> --tags`, which would
  also send a tag made between the pick and the push. Should the tags always be named one by one, so that only those
  shown are pushed?
- **Q1116** — `tag.push-all`: a tag the remote has under another object is listed and cannot be ticked. Should it be
  offered with `--force`, as a destructive plan that replaces the remote's tag for everyone?
- **Q1117** — `tag.delete`: unchanged; its warning still says that a remote that has the tag keeps it, and **Delete here
  and from `<remote>`** is a separate entry of the menu. Should the warning of **Delete** offer it as a second button
  instead, when the remote is known to have the tag?
- **Q1118** — `sync.push`: a push never sends tags. Should a setting add `--follow-tags`, which sends the annotated tags
  on the commits pushed?
- **Q1119** — `tag.push-all`, `tag.delete-remote`: with several remotes they ask which, the remote of `remote.default`
  first. Should **Push tags…** also offer every remote at once?
- **Q1120** — `tag.remote-marks`: only the remote of `remote.default` is checked, and the marks say what it lacks. With
  several remotes, should the check ask which, and the tooltip say each remote that lacks the tag?
- **Q1125** — `branch.create-orphan`: the pick of what the working tree keeps starts on **Start with no files**, what
  `git switch --orphan` does and what a branch of the pages of a site wants. Should it start on **Keep the files,
  staged** instead?
- **Q1126** — `branch.create-orphan`: until its first commit the timeline lists the other branches with nothing checked
  out, the header names the branch with **No commits yet**, and the uncommitted changes, if any, are the first row as
  ever. Should the branch with no commit have a row of its own at the top of the timeline?
- **Q1127** — `branch.create-orphan`: a worktree with no history, `git worktree add --orphan` (git 2.42), is not offered.
  Should **Create worktree…** offer it, with the same question about the files?
- **Q1128** — `branch.create-orphan`: checking out another branch while the branch with no commit is checked out makes
  that branch go, since git has no reference for it until its first commit; nothing says so. Should that checkout
  say it first?
- **Q1129** — `branch.unset-upstream`: after it, **Push** pushes the branch as a first push, to the remote of
  `remote.default` under its name, and makes that its upstream again without asking, as `sync.push` does for a new
  branch. Should a push of a branch whose upstream was taken away ask first?

### Of the branches of a stack and what a rewrite changed, from Q1130

Questions of milestone M36 ([D81](#d81--the-branches-of-a-stack-move-with-a-rewrite-and-what-a-rewrite-changed-is-shown-commit-by-commit-proposed)),
asked while it was planned; each is built as it says until the maintainer answers otherwise.

- **Q1130** — `rebase.update-refs`: with neither Gitardo's `rebase.updateRefs` nor git's set, the branches of a stack
  move with a rewrite, where git's own default is not to move them. Is that the default wanted?
- **Q1131** — `rebase.todo-page`: the rows show the branches on each commit, marked as moving with it, and they all move.
  Should each be a box to untick, so that one branch of the stack stays where it is?
- **Q1132** — `rebase.update-refs`: a branch of the stack checked out in another worktree stays on the old commits, and
  the plan says so and asks first. Should the rewrite be refused instead, until that worktree has another branch?
- **Q1133** — `undo.moved-branches`: with no journal, after the engine started again, Undo goes by the reflog and takes
  back the branch rewritten alone; the others, whose reflogs say `rewritten during rebase`, stay. Should Undo read
  their reflogs and put them back too?
- **Q1134** — `rebase.update-refs`: `git pull --rebase` (`sync.pull`, `sync.sync`) rewrites the commits not pushed, and
  is not given the option: git's own setting decides there. Should a pull follow the same rule as a rebase?
- **Q1135** — `rebase.update-refs`: an amend of the last commit (`commit.amend`, `message.edit`) is not a rebase, and a
  branch on the commit amended stays on the old one. Should the amend move it too, with `git update-ref`?
- **Q1136** — `rebase.update-refs`: Gitardo's setting is named `rebase.updateRefs`, as git's is, the way `pull.rebase` is
  named as git's. Is that name right, or should it be one that says it is Gitardo's?
- **Q1137** — `range-diff.ranges`: a branch and its upstream with no rebase from the upstream are compared by the commits
  each has that the other has not, so the commits that a rebase onto a newer base brought in are listed as added.
  Should the base of the branch be found another way, as its merge base with the default branch of the remote?
- **Q1138** — `range-diff.read-pairs`: more than 1,000 commits on either side are not compared, since git pairs every
  commit of one side with every commit of the other. Is 1,000 the right limit?
- **Q1139** — `range-diff.read-pairs`: `git range-diff` has no form made for programs, so the read parses what it prints
  for people, against R9.3. Should R9.3 name it as an exception, as D81 proposes, or should the pairs be made by
  Gitardo from `git patch-id` and the diffs of each commit?
- **Q1140** — `range-diff.compare`: **Compare first** is a third button of the warning of a force push, which closes it,
  runs nothing and opens the page; a plan has had **Run** and **Cancel** alone until now (`preview.confirm`). Is a
  button of a feature in that dialog acceptable, or should **Compare with `<upstream>` commit by commit** be in the menu
  of **Sync** only?
- **Q1141** — `range-diff.page`: the pairs that are the same are listed, dimmed. Should they be hidden, or folded into
  one row that says how many there are?
- **Q1142** — `range-diff.compare`: **See what changed** is offered after every rewrite that made a commit again, a
  squash and a fixup included, after which most commits are changed. Should it be offered after a rebase onto another
  base alone?
- **Q1143** — `range-diff.read-pairs`: git pairs two commits when their diffs are close enough, by its creation factor of
  60. Should a setting change it?
- **Q1144** — `range-diff.page`: the diff of diffs is shown as git prints it, its two marks side by side in one column.
  Should a changed pair open the two diffs side by side in the Diff page instead?

### Of pull requests on every hosting service, from Q1150

Questions of milestone M37 ([D82](#d82--pull-requests-on-every-hosting-service-and-checked-out-proposed)), asked while
it was planned; each is built as it says until the maintainer answers otherwise.

- **Q1150** — `hosting.detect-remote`: the cards of `hosting.` are in `15-github.md`, after those of GitHub, and its row
  in the index of the catalog says **GitHub**. Should the area be named **GitHub and other hosting services** there,
  the file keeping its name for its links, or should the cards have a file of their own?
- **Q1151** — `hosting.checkout-pull-request`: the local branch of a pull request from a fork is named
  `<owner of the fork>/<branch>` to start with, and `pull/<n>` (`merge-request/<n>` on GitLab) when its branch is not
  known. Are those the names wanted?
- **Q1152** — `hosting.checkout-pull-request`: the branch of a pull request from a fork has no upstream, and what is said
  warns that a push would make a branch of that name on the main remote. Should Gitardo add the fork as a remote and
  make the branch follow its branch there, so that a push goes to the pull request when its author lets maintainers
  push to it?
- **Q1153** — `hosting.checkout-pull-request`: on Bitbucket and Azure DevOps it is not offered, since they keep no
  reference for the head of a pull request. Should it be offered there for the pull requests from a branch of the
  repository itself, which are the checkout of that branch?
- **Q1154** — `hosting.detect-remote`: GitHub Enterprise Server stays out, as `github.detect-remote` says. Should
  `hosting.selfHosted` take `github` as a kind, its API at `https://<host name>/api/graphql`?
- **Q1155** — `hosting.detect-remote`: `hosting.selfHosted` is an object from a host name to `gitlab` or `gitea`, or to
  the kind and the address of the web pages when they are on another name than the remote's (as for a remote reached
  by `ssh.git.example.com`). Is that form right, and should a repository's own `.gitardo/settings.json` be able to set
  it?
- **Q1156** — `hosting.web-links`: the addresses were taken from the pages of each service as they are in November 2026,
  and none is opened by a test. Should each be opened by hand on the service in **Before a release**?
- **Q1157** — `hosting.open-pull-request`, `hosting.read-pull-request-list`: nothing is read of the pull requests of
  Bitbucket, Azure DevOps, Gitea and Forgejo, so their labels show none and the pick of a pull request to check out
  lists none there. Which of them should be read, each with a token of its own?
- **Q1158** — `hosting.web-links`: the page that creates a pull request on Azure DevOps is given the branch alone, and
  the service chooses the target; on Gitea and Forgejo the default branch of the remote is the target. Should
  Gitardo give the target on every service, and which?
- **Q1159** — `hosting.token`: in the extension, VS Code has no sign-in to GitLab, so the token is asked in an input box
  and kept in the secret storage of the extension. Should the extension use the sign-in of the GitLab extension for VS
  Code when it is installed?
- **Q1160** — `hosting.read-pull-request-list`: the pick reads the 100 pull requests updated last, each time it opens.
  Should more pages be read, or what is typed be sent to the service as a search?
- **Q1161** — `graph.pull-request-badge`: on GitLab a label shows `!12`, and the menus say **merge request**. The glossary
  says a pull request is "a pull request of GitHub". Should it say a pull request or a merge request of a hosting
  service, with GitLab's words on GitLab alone, as planned?
- **Q1162** — `hosting.checkout-pull-request`: Gitardo does not remember which local branch it made from which pull
  request, so the label of that branch shows no number and the pick does not say it is checked out. Should it keep it
  in the configuration of the branch, a key of `.git/config` that git ignores?
- **Q1163** — `hosting.checkout-pull-request`: the pull request is checked out in the worktree shown. Should it be offered
  in a worktree of its own too, as `worktree.open-in-worktree` does for a branch?
- **Q1500** — `hosting.checkout-pull-request`: the search of the window takes only one of its choices, so a number that
  is not listed is typed after **Type its number…**, the last choice of the pick, in a box of its own; with nothing
  listed (Gitea, Forgejo, no token kept) the box comes at once and says why. Should the search take what is typed when
  it is a number, as the card plans?
- **Q1501** — `hosting.checkout-pull-request`: a number with no pull request is said in git's words, "couldn't find remote
  ref refs/pull/99/head", under **Check out pull request #99**, since a plan has no way to say other words for some of
  git's. Should plans have one, as `OfferWhenFailed` has for an offer?
- **Q1502** — `hosting.checkout-pull-request`: a pull request from a branch of the repository whose local branch exists
  is fetched by the reference of the service into that branch, which git does only as a fast-forward, rather than by the
  plan of `branch.checkout-remote`, whose question of the way is asked before the fetch, on what was fetched last.
  Should it fetch first, then ask the way?
- **Q1503** — `hosting.read-pull-request-list`: the pick reads with the token kept for the service and never runs git's
  credential helper; with none kept, nothing is listed and the box says to sign in. Should the pick offer **Sign in to
  GitHub** or **Sign in to GitLab** there?
- **Q1504** — Answered: yes, as phase 5 of M37 planned. The extension asks the engine for the service and the project
  of the main remote (`read/hosting.detect-remote`) and for the page that creates a pull request
  (`read/hosting.web-link`), in place of `parseGitHubRemote` and `compareUrl`, gone with `src/shared/github.ts`; the
  merge requests of a GitLab come in `read/github.read-pull-requests`. Its labels show `!12` in the color of the
  pipeline, the menus of its branches open or create merge requests and pull requests on every service and check one
  out from a remote branch, the offer after a first push is made on every service, and its Compare tab has **Open on
  `<service>`**.
- **Q1505** — `hosting.token`: the extension is asked for the token of a GitLab with `host/githubToken`, which names the
  host since 1.11, rather than with a host question of its own. Should it have one, `host/hostingToken`?
- **Q1164** — `compare.open-on-service`: Bitbucket, Gitea and Forgejo compare only since the two diverged, so the entry
  is not there in **Everything that differs**. Should it open the comparison since they diverged there, saying so?

### Of what git leaves alone, from Q1170

Questions of milestone M38 ([D83](#d83--ignoring-files-files-git-does-not-look-at-and-locked-worktrees-from-the-window-proposed)),
asked while it is planned; each is built as it says until the maintainer answers otherwise.

- **Q1170** — `changes.ignore`: the pattern proposed first is **This file**, the path of the file alone. For a file
  such as `debug.log` the pattern wanted is often **All `.log` files**. Should the extension be the default when the
  file has one, and the file alone otherwise?
- **Q1171** — `changes.ignore`: the place proposed first is the `.gitignore` of the repository, also when the folder of
  the file has a `.gitignore` of its own. Should the `.gitignore` nearest the file be the default when it exists?
- **Q1172** — `changes.ignore-patterns`: a path is written with `/` before it, `/logs/today.log`, which ignores that
  file only; VS Code's **Add to .gitignore** writes `logs/today.log`, which git reads the same since it has a slash,
  and the name alone for a file at the top, `debug.log`, which ignores a file of that name in every folder. Is the
  leading `/` the right way, for a file at the top too?
- **Q1173** — `changes.ignore`: it acts on one file or one folder. Should several files selected in the Files page, or
  ticked in the changes, be ignored at once, each by its own path in one `write`?
- **Q1174** — `changes.stop-tracking`: it is offered on any tracked file. Git can list the files it tracks that a pattern
  ignores, which were committed before the pattern (`git ls-files -ci --exclude-standard -z`). Should those be shown
  somewhere, with **Stop tracking** on each?
- **Q1175** — `changes.ignore`: after it, the `.gitignore` written is a change of the working tree like any other, to be
  staged with the rest; with **Stop tracking it**, the deletion is staged and the `.gitignore` is not. Should the
  `.gitignore` be staged too, so that the next commit has both?
- **Q1176** — `changes.skip`: **Skip it in the working tree** is the default, as git's documentation recommends for
  changes kept out of commits; **Assume it is unchanged** is offered beside it. Should the second be offered at all?
- **Q1177** — `changes.read-skipped`: `git ls-files -v -z` prints every file of the index, read with the repository
  whenever the index changed. Not measured on a repository of 100,000 files. Should it be read only when the group or
  the Files page is shown, or on **Refresh**?
- **Q1178** — `changes.skipped-list`: the group is unfolded when a repository is first shown, and what is folded is not
  remembered, so that the files are seen at least once each time. Should it be remembered for the workspace, under a
  new key of the side column, or should the heading of **Changes** count the hidden files too?
- **Q1179** — `changes.read-skipped`: in a sparse checkout the files marked skip-worktree are left out, those being the
  checkout's; a file hidden by hand there with `--skip-worktree` is not listed either. Should a sparse checkout be
  shown as such, and the files it leaves out, as a milestone of its own?
- **Q1180** — `changes.skip`: a pull or a checkout that changes a file skipped in the working tree stops, and git's
  message names the file. Should Gitardo say that the file is hidden from git and offer **Show its changes to git
  again** in the message of the failure?
- **Q1181** — `worktree.lock`: a worktree is locked after it is made. Should **Create worktree…** offer to lock it as
  it is made (`git worktree add --lock --reason`), for a worktree made on a removable drive?
- **Q1182** — `worktree.locked`: **Remove…** on a locked worktree asks with its reason and offers **Unlock and
  remove**. Should it rather refuse, with **Unlock** as the only way on, so that removing it takes two steps?
- **Q1183** — `worktree.locked`: `branch.clean-up` lists the branch of a locked worktree unticked. Should such branches
  be left out of its list?
- **Q1184** — `changes.skip`: it is not offered on a folder. Should **Hide its changes from git…** on a folder of the
  Files page hide every file git tracks in it, and list them under the folder in **Hidden from git**?
- **Q1185** — `changes.ignore`, `changes.stop-tracking`, `changes.skip`: in the extension the entries are planned in the
  **Gitardo Changes** view and in the context menu of VS Code's Explorer. Should they be in the Explorer, where VS Code
  and other extensions have many entries already, or in Gitardo's views alone?
- **Q1450** — `changes.ignore`: the message after it says which pattern ignores the path, in which file, without
  **Open `<file>`**: the messages after an operation have no button that opens a file at a line, only the operations
  offered after it (`FollowUp::OfferRun`). Should a follow-up that says something with a button that opens a file be
  added, for this and for the other operations that write a file?
- **Q1452** — `worktree.lock`: the rows of the worktrees in **Repositories** have no context menu, so **Lock…** and
  **Unlock** are only in the Worktrees list. Should those rows get the menu of a worktree, as the Worktrees list has it?
- **Q1455** — `upkeep.clean-up`: the message after says the room the repository took, not the room it takes after
  `git gc`, since a plan cannot read once its steps ended; and Quick search has no **Clean Up the Repository…** yet.
  Should a plan get a follow-up that reads the size again, and Quick search the entry?
- **Q1453** — `worktree.unlock`: **Lock…** after **Unlock** does not propose the reason the worktree had, since git
  forgets it. Should the window keep the reason of each worktree it unlocked, while it is open, to propose it again?
- **Q1454** — `worktree.locked`: in the extension, the rows of the **Gitardo Repositories** view do not draw the lock
  of a worktree, since the summaries of that view are read apart from the state that carries `locked`. Should the
  summary of a worktree carry its lock too?
- **Q1456** — `archive.save`: Quick search has no **Save as Archive…**, which would ask the commit first, and the
  message **Saved `<file>`** has no **Reveal in the file manager**, since the messages after an operation offer only
  operations (`FollowUp::OfferRun`). Should Quick search get the entry, and a follow-up a button that reveals a file, as
  Q1450 asks for one that opens a file?
- **Q1451** — `changes.skipped-list`: a click on a file hidden from git opens its diff between the last commit and the
  disk even when the two are the same, since the list knows only how the file is hidden, not whether it differs. Should
  the read of the hidden files compare each with the last commit, so that one as committed opens its File page?
- **Q1457** — `note.read`: the text of a note is read with the details of its commit, `git notes show <hash>`, rather
  than `git cat-file blob` of the id that `git notes list` gives, since the details are read, in the window and for the
  extension, without the list in hand; a commit with no note costs one run of git more when it is selected. Should the
  read of the details be given the id of the note instead, read with the state?
- **Q1458** — `note.fetch`, `note.push`: **Fetch notes** says **Fetched the notes of `<remote>`.** without how many
  commits have a note, since a plan says what it planned and cannot read the repository once its steps ended; the
  inspector shows the notes fetched. When the remote refuses **Push notes**, the message is git's own, under
  **Fetch notes** (`note.fetch`), since a message the plan gives for its failure would show whatever git said.
  **Fetch Notes…** and **Push Notes…** in Quick search run on the only remote and, with several, are refused with
  where to choose one, the branch rail, rather than asking which. Should a follow-up read the count, the refusal be
  matched on what git said, and Quick search ask the remote?
- **Q1459** — notes and upkeep in the extension: the entries are in sentence case, as the other entries of the menus of
  the webviews (**Add note…**, **Clean up…**), not in the title case the cards planned. The references list the remote
  branches under one title, with no row for each remote, so **Fetch notes from `<remote>`** and **Push notes to
  `<remote>`** are in the menu of that title, one for each remote. A note is asked in VS Code's input box, which takes
  one line: a note of several lines is written in Gitardo Desktop. The block **Note** has a pencil and a bin rather
  than a pencil and **…**, as the details have no menu button of their own. The upkeep is on the row of the repository
  shown alone, as in Gitardo Desktop, since the engine runs on that one. Should the extension ask a note in an editor
  tab, and should the references get a row for each remote?
- **Q1480** — `changes.unskip`: in the extension, VS Code's Explorer offers **Show Its Changes to Git Again** in place of
  **Hide Its Changes from Git…** on the files hidden from git of the repository the views show only, told it by the
  context key `gitardo.hiddenFromGit`, since the extension has the state of that repository alone; a file hidden in
  another repository of the workspace offers **Hide Its Changes from Git…**, which the engine refuses as hidden
  already. Should the hidden files of every repository of the workspace be read for the Explorer?
- **Q1481** — `changes.ignore`, `changes.stop-tracking`, `changes.skip`: in the extension, the context menu of VS Code's
  Explorer cannot know which files git tracks or ignores, so **Ignore…**, **Stop Tracking, Keep on Disk…** and **Hide
  Its Changes from Git…** are offered on every file of a repository (the last not on a folder), and the engine refuses
  what does not apply, saying why, with **Ignore…** on an untracked file. Should the extension tell the Explorer which
  files git tracks, a context key that would list every file of a large repository?

### Of large files and remembered resolutions, from Q1190

Questions of milestone M39 ([D84](#d84--large-files-stored-with-git-lfs-and-resolutions-git-remembers-shown-where-the-files-are-proposed)),
asked while it is planned; each is built as it says until the maintainer answers otherwise.

- **Q1190** — `lfs.read-files`: the files stored with Git LFS are listed when the **Large files** page opens, not with
  the reads of the repository, since `git lfs ls-files` reads the whole tree of the commit. So the tree of the Files
  page does not mark a file left as a pointer until it is opened. Should the tree mark them, reading them again when
  `HEAD` moves?
- **Q1191** — `lfs.show-in-pages`: a file is shown as stored with Git LFS when its bytes are a pointer and git says its
  path has `filter=lfs`. A repository that stopped storing a pattern with Git LFS still has pointers committed for it,
  which are then shown as text. Should a pointer be shown as such whatever the attributes say?
- **Q1192** — `lfs.download`: `--include` takes patterns separated by commas, so that a path holding `,`, `*`, `?` or
  `[` cannot be named alone; such a file is refused, with the advice to download them all. Should Gitardo download
  it by its id instead (`git lfs fetch` of the commit, then the content put in place by Gitardo)?
- **Q1193** — `lfs.store-committed`: the files committed before a pattern are stored with Git LFS from the next commit;
  the commits before keep them, and the repository keeps their size. Is `git lfs migrate import`, which rewrites every
  branch, wanted, as an operation of its own with its warnings?
- **Q1194** — `lfs.set-up`: Git LFS is set up for one repository at a time, with `--local`. Most people run
  `git lfs install` once for their account. Should Gitardo offer that instead, or as well?
- **Q1195** — `lfs.read-locks`: the locks are read only on the **Large files** page. A file that `.gitattributes`
  marks `lockable` is read-only on disk until it is locked. Should the File page say so when such a file is opened,
  with **Lock**, reading the locks then?
- **Q1196** — `lfs.unlock`: someone else's lock is taken away after a warning, with `--force`. Should it be offered at
  all, or left to the server's page?
- **Q1197** — `lfs.page`: a page of its own, from the menu of the row of the repository and from Quick search. Should it
  be a section of the Files page instead, or, in the extension, a view of the side bar rather than an editor tab?
- **Q1198** — tests: the tests of `lfs.` need the program Git LFS, which the runners of the pipeline have on every
  system; where it is missing they are skipped and say so. Should the pipeline fail when they are skipped?
- **Q1199** — `rerere.turn-on`: it is offered in the menu of the row of the repository and in Quick search. Should the
  message of an operation that stopped on conflicts offer it too, while it is off, the first time only?
- **Q1200** — `rerere.read-resolved`: `git rerere remaining` has no `-z`, and prints each path as it is on a line of its
  own; a path with a line ending in it is taken as not resolved. Acceptable?
- **Q1201** — `review.recorded`: what git wrote from a recorded resolution is a card of its own in the review, not a
  proposal: **Clear** does not take it back, and **Accept all proposed** does not accept it. Should it be a proposal
  of a third kind, **Recorded**, beside **Rules** and **AI**, accepted with them?
- **Q1202** — `rerere.forget`: a resolution is forgotten only while its conflict is there. Should the resolutions git
  recorded be listed and forgotten at any time, or cleared with `git rerere gc`?
- **Q1203** — `rerere.turn-off`: the resolutions recorded stay in the folder `rr-cache`, unused. Should turning it off
  offer to delete them?
- **Q1204** — `review.write`: with rerere on, what Gitardo writes, the resolutions of the rules and of the AI
  included, is recorded by git at the next commit and written again at the next same conflict, without the review.
  Should the review say so when rerere is on?
- **Q1205** — `lfs.show-in-pages`: the content of a file stored with Git LFS is diffed as text, or said binary. Should
  an image stored with Git LFS be shown as images are, once the window shows images?
- **Q1400** — `rebase.update-refs`: Gitardo's `rebase.updateRefs` has three states, `true`, `false` and not set, and
  the settings page draws a setting of `true` or `false` as a switch, which cannot say "not set". The page gives it a
  choice of three, **Move them**, **Leave them** and **As git says**, the last taking it out of the file of the tab
  shown. Is that right, or should it be a switch, off meaning not set?
- **Q1425** — `undo.moved-branches`: a rewrite that stopped on a conflict or to edit a commit moves the other
  branches of the stack only once it is continued, and the plan that continued it, **Continue** of
  `conflicts.continue-operation` or of the banner of `rebase.edit-stop`, is taken back by the reflog, so that the branch rewritten goes back alone. Should the journal
  keep the branches of the rewrite across the stop, so that one Undo puts them back too?

### Of notes, archives and upkeep, from Q1210

Questions of milestone M40 ([D85](#d85--notes-in-the-details-of-a-commit-archives-of-a-commit-and-the-upkeep-of-a-repository-from-its-row-proposed)),
asked while it is planned; each is built as it says until the maintainer answers otherwise.

- **Q1210** — `note.read`: only the notes of the reference git uses are read, `refs/notes/commits` unless
  `core.notesRef` names another. `git log` also shows those of the references `notes.displayRef` names. Should those be
  shown too, each under the name of its reference?
- **Q1211** — `note.show`: the rows of the timeline have no mark for a commit with a note. Should they have one, a
  small icon at the end of the message, or the note in the tooltip of the row?
- **Q1212** — `note.show`: a note is shown as it was written, its lines kept, where the lines of a message are joined
  (`details.message-unwrap`). Should notes be joined the same way?
- **Q1213** — `note.fetch`, `note.push`: notes are fetched and pushed only on demand. Should **Fetch** and **Push**
  bring the notes too when the remote has some, or a setting say so, or the refspec of notes be added to a remote?
- **Q1214** — `note.fetch`: notes that both sides changed are merged with the strategy `cat_sort_uniq`, which keeps
  every line of both once. Should the user choose instead between ours, theirs and both?
- **Q1215** — `note.edit`, `note.remove`, `note.fetch`: **Undo** puts the reference of notes back from its reflog,
  where the other operations take back what moved `HEAD` or a branch. Should Undo take back notes, or say that they are
  not taken back?
- **Q1216** — `note.edit`: a note stays with the commit it was given to, and git leaves it behind when the commit is
  amended or rebased, unless `notes.rewriteRef` names the reference. Should Gitardo set it, so that notes follow their
  commits through **Amend**, **Edit message** and rebases?
- **Q1217** — `archive.save`: zip by default on Windows and tar.gz elsewhere; the folder inside the archive is
  `<repository>-<name>/`; the dialog starts in the folder that holds the repository. Are those the defaults wanted?
- **Q1218** — `archive.save`: the files stored with Git LFS are put in the archive as their pointers, as `git archive`
  does. Should their content go in, when it is downloaded, which `git archive` cannot do?
- **Q1219** — `archive.save`: an archive is of a commit. Should the working tree be archived too, with what is not
  committed?
- **Q1220** — `upkeep.clean-up`: it runs `git gc`. Should it run `git maintenance run` with the tasks of git's
  maintenance instead, or offer a thorough clean-up (`--aggressive`) beside it?
- **Q1221** — `upkeep.read-size`: the size is said only in the question of **Clean up…** and after it. Should it be in
  the tooltip of the row of the repository, or on a page about the repository?
- **Q1222** — `upkeep.stop-background`: unregistering the last repository leaves git scheduled on the system, doing
  nothing. Should Gitardo run `git maintenance stop` then?
- **Q1223** — `upkeep.start-background`: git's scheduled maintenance fetches each remote every hour into hidden
  references, which the graph does not show. Should the window say, on the row of the repository, that it is looked
  after in the background?
- **Q1224** — `upkeep.clean-up`: in the extension it is in the menu of the rows of the **Gitardo Repositories** view.
  Should it be in the Command Palette too, on the repository shown?

### Of the labels under the message, from Q1230

Questions of milestone M41 ([D86](#d86--on-two-lines-the-labels-of-a-commit-start-the-line-under-its-message-proposed)),
asked while it is planned; each is built as it says until the maintainer answers otherwise.

- **Q1230** — `graph.labels`: the labels start the line under the message, so that they no longer line up with the
  messages of the rows around. Should the labels keep the start of the first line when the message is short enough to
  leave them room?
- **Q1231** — `graph.label-overflow`: the author and the date keep up to a third of the second line, and the labels
  the rest. Should a long name of an author be shortened sooner, to leave the labels more room?
- **Q1232** — `graph.columns`: with neither the author nor the date shown, a commit with no label has an empty second
  line. Should such a row be one line, as tall as before?

### Of the SDKs of GitHub Copilot and Claude, from Q1510

Questions of milestone M43
([D87](#d87--github-copilot-through-its-sdk-claude-through-its-api-as-anthropics-sdks-ask-it-proposed)), asked while
it is planned; each is built as it says until the maintainer answers otherwise.

- **Q1510** — `ai.copilot`: on 2026-11-21 the version of `copilot-sdk` is `2.0.2-preview.3`, a preview, and the
  versions of before are those of the deprecated `github-copilot-sdk`. M43 pins the preview of the day it is built. Should
  it wait for a version that is not a preview? *Answered by the maintainer on 2026-11-23*: no; M43 pins
  `2.0.2-preview.7`, the preview of that day, and moving it is a change of its own.
- **Q1511** — `ai.copilot`: a CLI whose protocol the SDK does not speak is refused with *too old* or *too new*, and the
  version of the CLI the SDK was published with is the one named in the card. Should **How to install** be offered
  with *too old*, since installing again updates it? *Answered by the maintainer on 2026-11-23*: yes; *too old* offers
  **How to install**, as *not installed* does.
- **Q1512** — `ai.ask-conflict`, `commit.draft-message`: a request is sent again up to twice, as Anthropic's and
  OpenAI's SDKs do, for both providers over HTTP. Should a setting give the number of tries, or none for a provider
  that bills a request that failed?
- **Q1513** — Claude with the sign-in of a Claude subscription is left out, since Anthropic does not allow it to the
  programs of others unless it approved them. Should the maintainer ask Anthropic for that approval, and plan a
  provider of its own if it is given?
- **Q1514** — `ai.copilot`: the SDK keeps the protocol, but the CLI a user has may still be older or newer than the one
  the SDK was published with. Should **Before a release** keep its check by hand with the CLI of the day (Q1350), or
  should the pipeline install the CLI and run one question against it, with a token of the maintainer kept as a
  secret?

### Of the reads that cost less, from Q1515

Questions of milestone M44
([D88](#d88--gits-commit-graph-file-offered-and-the-extensions-views-sent-only-what-changed-proposed)), asked while
it is planned; each is built as it says until the maintainer answers otherwise.

- **Q1515** — `upkeep.offer-commit-graph`: the notice comes once the whole history is read and counts 10,000 commits
  or more, where the file saves about a quarter of a second at each read. Is 10,000 the line, or should the notice
  come from the time the read took, say more than 300 ms for its first page?
- **Q1516** — `upkeep.write-commit-graph`: commits made or fetched after the file was written are not in it, and git
  walks them as before; `git gc`, run by git itself now and then and by **Clean up…**, writes the file again. Should
  Gitardo also write it again after a fetch that brought many commits, or leave that to git's maintenance
  (`upkeep.start-background`)?
- **Q1517** — `upkeep.offer-commit-graph`: **Not for this repository** is kept for the repository, in the desktop's
  state and in the workspace state of the extension. Should it be kept for every repository, as **Don't ask again**?
- **Q1518** — D88: a view of the extension that comes back after it was out of sight keeps what it showed, since every
  view is made with `retainContextWhenHidden`; each costs the memory of its page while hidden. Should the views of the
  side bar let VS Code drop their page while hidden, and draw again from the state when they come back, losing their
  scroll and what was unfolded?
- **Q1519** — D88: the times of [12-quality.md](extension/12-quality.md) are targets no test enforces. Should M44 make
  `test/perf/vscode.mjs` fail above them, on the pipeline's machines, whose times differ from the maintainer's?

### Of a repository for each tab, from Q1520

Questions of milestone M45
([D89](#d89--in-the-extension-each-tab-of-the-graph-shows-a-repository-of-its-own-proposed)), asked while it is
planned; each is built as it says until the maintainer answers otherwise.

- **Q1520** — `repo.tab-repository`: the title of a tab names its repository, and its worktree or submodule after
  `›`. With two tabs on the same repository, should their titles differ, by the branch checked out or by a number?
- **Q1521** — `repo.follow-tab`: the panel and the side bar follow the tab of the graph last in focus. Should a tab of
  a commit or of a comparison, which belongs to a repository too, move them as well? Since D94 no tab moves them, and
  the card is no longer in the catalog.
- **Q1522** — `repo.tab-repository`: a command of the Command Palette that runs on "the repository shown", such as
  **Gitardo: Fetch**, runs on the repository of the panel and of the side bar, which was that of the tab last in
  focus and since D94 is the repository chosen. Is that the reading, or should it ask which, when tabs show different repositories?
- **Q1523** — `repo.keep-tabs`: a tab whose repository is gone after a reload says so, with **Close**. Should it be
  closed without a word instead?
- **Q1524** — D89: the tabs of the graph in the editor are made with `retainContextWhenHidden`, as every view now. Ten
  tabs open keep ten pages in memory. Should a tab out of sight let its page go, and draw again from its state when it
  comes back?

### Of the extension doing what the desktop does, and of the checks, from Q1525

Questions of milestones M46 to M48
([D90](#d90--the-extension-does-what-gitardo-desktop-does-and-the-differences-left-are-settled-proposed)) and M49
([D91](#d91--the-checks-pass-on-every-system-and-what-was-found-weak-is-checked-again-proposed)), asked while they are
planned; each is built as it says until the maintainer answers otherwise.

- **Q1525** — `diff.stage-lines`: the desktop stages, unstages and reverts the lines selected with `Alt+S`, `Alt+U`
  and `Alt+R`. In the Flow Diff, which is a page of VS Code, should the same keys be bound while it has the focus, or
  only the context menu offered, leaving the keys to VS Code and to the user's own bindings?
- **Q1526** — `rerere.turn-on`: in the extension it is in the menu of a row of the **Gitardo Repositories** view and in
  the Command Palette. Should the message of an operation that stopped on conflicts offer it too, while it is off, as
  Q1199 asks for the desktop?
- **Q1527** — `lfs.track`: **Store with Git LFS…** in the context menu of a file of VS Code's Explorer asks a pattern
  from its extension. On a folder, should it offer the pattern of the folder (`assets/**`), or not be offered?
- **Q1528** — `lfs.page`: the desktop reads the locks when the page opens and on **Refresh**. The tab of the extension
  stays open while hidden: should it read them again when it comes back into sight, or only on **Refresh**?
- **Q1529** — `graph.compact-rows`: with `gitardo.graph.compactRows` off, the wide **Graph** view gets two lines, as
  the desktop does. Should **Compact rows** be in a menu of the toolbar of the graph, as the desktop has it in the menu
  of its view (`graph.view-menu`), or only in VS Code's settings?
- **Q1530** — `worktree-setup.save`: when the engine plans the settings of new worktrees under the extension, the
  place they are written is the one the page chose (the workspace folder, the workspace file or the user). Should a
  workspace with a single folder still offer the workspace file, which VS Code writes only when one is open?
- **Q1531** — D91: a test that cannot pass on a system is skipped there with its reason. Should the pipeline list the
  tests skipped in the summary of its run, so that one skipped by mistake is seen?
- **Q1532** — D91: the risks of the extension that are still true once tried against the engine are fixed in the
  engine. Should their rows move to a page of risks of both apps, in `docs/transition/` or beside the decisions, since
  they are no longer the extension's alone?
- **Q1590** — D91: `test/perf/vscode.mjs --limits` fails above one and a half times the times of QA1 to QA3 of
  [12-quality.md](extension/12-quality.md); QA4, typing a message, says "no key waits" and has no time to multiply, so
  it is printed and not checked. Should QA4 be given a time, such as the 32 letters typed in under a second, and QA2
  be measured as now, a new file shown less the second the working tree's changes wait?
- **Q1620** — M48: the extension sends `setup`, what VS Code sets for new worktrees in the repository's folder, only
  with the features `worktree-setup.*`; `worktree.create` and the others read the settings sent at `initialize`, those
  of the workspace, not of a folder of it. Should every `feature/run` send it, so that a new worktree of a repository in
  another folder of a workspace of several gets that folder's settings?
- **Q1700** — D91: `test/fileLength.test.ts` keeps every file of TypeScript of the extension's `src` under 1,000 lines
  (R5.2), and leaves the stylesheets out: `src/webview/styles.css`, the one stylesheet of every view and tab, is 4,664
  lines. Should it be split by view, one stylesheet beside each component of `src/webview` and imported by it, which
  esbuild bundles into the same `dist/webview/index.css`, and then checked as the TypeScript is? Until answered, it
  stays one file, and RS1 says so.

### Of Git LFS in the extension, from Q1560

Questions of milestone M47, asked while it was built; each is built as it says until the maintainer answers otherwise.

- **Q1560** — `lfs.track`: the state of a repository has the version of Git LFS only once the repository has patterns
  or is set up (`read_repository_status`), so that a repository that stores nothing starts no process of Git LFS. In
  such a repository **Track a pattern…** of the **Large files** page and tab, which read the version themselves and
  offer it, is refused with **Git LFS is not installed**, in both apps. Should the operations of Git LFS read the version
  when the state has none, or should the state always have it? Until answered, the tab offers it and the engine refuses.
- **Q1561** — `lfs.show-in-pages`: in the extension, each version not downloaded that a tab opens says so once in its
  own message with **Download**, so a diff of a commit with ten such files gives ten messages. Should the messages of
  one repository be said as one, **10 files stored with Git LFS are not downloaded** with **Download all**?
- **Q1562** — `lfs.page`: the **Large files** tab of the extension keeps nothing across a reload of the window and is
  not opened again, as the tab of what new worktrees get is not. Should it come back after a reload, as the tabs of the
  graph do (`repo.keep-tabs`)?
- **Q1563** — `lfs.read-locks`: the note of the locks names the remote of `remote.default`, while Git LFS asks the
  server of the remote it chooses itself (`lfs.url`, then the upstream's remote, then `origin`). Should the engine ask
  the locks of the remote it names, so that the name and the server are always the same one?
- **Q1564** — `lfs.page`: the menu of a file of the tab has **Reveal in Explorer View** in place of the desktop's
  **Show in the Files page**, and a double-click opens the file. Should it also have **Open the file at this revision**
  and **Show history** of Gitardo, as the files of a commit have?

### Of a repository shown at once, from Q1740

Questions of milestone M50
([D92](#d92--a-repository-chosen-is-shown-at-once-and-read-behind-what-it-shows-proposed)), asked while it is planned;
each is built as it says until the maintainer answers otherwise.

- **Q1740** — `repo.keep-open`: with `gitardo.repositories.keepOpen` on by default, the extension keeps the state, the
  rows and two watchers of every repository shown since the window opened. Should it keep them all, as the tabs of
  Gitardo Desktop do, or let go of the one shown longest ago past a number, such as eight? Until answered, all.
- **Q1741** — `repo.read-first`: the first step reads what is not committed in this worktree, so that the row of the
  uncommitted changes is there with the first commits and no row moves after. In a working tree of very many files
  `git status` is the slowest of its reads. Should it move to the second step when the read before took long, the row
  then coming after the commits? Until answered, it stays in the first.
- **Q1742** — `repo.watch-hidden`: the extension reads ahead the repositories of its list, one after the other. Should
  their worktrees and submodules be read ahead too, or only when their repository is shown, and should a workspace of
  very many repositories read ahead only some? Until answered, the repositories of the list, all of them, and a
  worktree or a submodule when it is first shown.
- **Q1743** — `repo.share-history`: a worktree shown for the first time takes the rows its repository has read, and
  its own read then moves what is checked out and the uncommitted changes. Should the rows be dimmed until that read
  ends, as the rows of a history being read again are (D54)? Until answered, they are not: they are its history.
- **Q1744** — `repo.read-state`: a repository chosen no longer counts every other worktree again, as Q462 had it:
  each keeps its count while nothing changed in its git folder, and **Refresh** counts them all. A worktree changed
  while its repository was neither shown nor kept, with `keepOpen` off, is then counted at the next change seen there
  or at **Refresh**. Is that enough, or should a repository that was not watched count them all when it is chosen?
  Until answered, one that was not watched counts them all when it is chosen, and one that was kept does not.
- **Q1745** — D92: the times of QA15 to QA17 are checked by `test/perf/vscode.mjs --limits` at one and a half times,
  as QA1 to QA3 are. Should they fail the pipeline's job `performance`, whose machines start a process of git more
  slowly than the maintainer's?
- **Q1790** — `repo.share-history`, `graph.lanes`: the row of the uncommitted changes takes the first lane, down to
  the commit they are made on, so the same commits are laid out otherwise with it than without it from the first row
  to that commit, and with other colors after it. Between two worktrees of which one alone has changes not committed,
  or which have them on two commits, the extension lays the rows out again and sends the graph those drawn otherwise:
  the row of the newest commit alone when the changes are made on it, every row, a page and then pieces, when they
  are made on an older one. Should the row of the uncommitted changes be laid out apart from the commits, in a lane
  after theirs, so that the rows of the commits are the same in every worktree and none is ever sent again? It would
  change where that row is drawn in both apps when the commit checked out is not the newest. Built as today: the
  layout is the one of Gitardo Desktop.
- **Q1791** — QA6, `repo.keep-open`: a graph pointed at a repository whose long history is read is sent its first
  page, and the rest behind it in pieces of 5,000 commits. A list that was scrolled further down than the first page
  keeps its length and its scroll, and shows the rows there once their piece comes, a moment later, empty until
  then. Should the first message carry the rows in sight instead, which the extension host does not know, or the
  page keep the rows of the repositories it showed, some megabytes for each? Built with the first page.

### Of changes seen at once, and of the graph that follows, from Q1792

Questions of milestone M52 ([D93](#d93--the-engine-hears-of-the-git-folder-itself-and-looks-again-for-what-it-was-not-told-proposed), [D94](#d94--in-the-extension-one-graph-follows-the-repository-chosen-and-a-tab-opened-on-a-repository-keeps-it-proposed)), asked while it is planned; each is built as it says until the
maintainer answers otherwise.

- **Q1792** — D93: the engine looks at the git folder of each repository a view shows every two seconds. Is that
  often enough, and is it too often on a disk of the network or on battery? Built at two seconds, as a constant.
- **Q1793** — D93: the watcher is in the crate `platform`, with what draws the window of Gitardo Desktop, and the crate
  `server` must not bring the libraries of a window into the engine. Should the watcher move to a crate of its own
  that both use? Built that way if `platform` cannot be used without them. Built on 2026-11-26 by moving the watcher
  to the crate `system`, which is the operating system without a window and which `engine` uses already; `platform`
  hands it on to the window under the same names, and `server` may use `system`
  ([the architecture](desktop/02-architecture.md#who-may-use-whom)). `gitardo-engine` grew by half a megabyte in a
  build for development, and links no library of a window.
- **Q1794** — D93: a file of the working tree edited outside, whose change VS Code's watcher drops, is not seen until
  another change, the focus or **Refresh**. Should the engine also compare `git status` now and then while the
  **Gitardo Changes** view is in sight, one process of git each time? Not built.
- **Q1795** — D93: should the extension say, in the status bar or in the log, that VS Code is dropping changes of the
  workspace, with a pointer to `files.watcherExclude`? It cannot know it from VS Code; it can know that the engine
  found a change it was told nothing of. Built as a line in the log, at the debug level.
- **Q1796** — D94: a tab kept on a repository, in focus, does not move the side bar. Should **Gitardo Changes** at
  least follow it, so that one can commit in the repository one is looking at? Built as said: nothing follows it; its
  own uncommitted row and its menus act on its repository.
- **Q1797** — D94: the toolbar of a tab kept on a repository still chooses another repository for that tab alone.
  Should it instead show its repository with nothing to choose, so that only the tab that follows changes? Built as
  D89 has it.
- **Q1798** — D94: the tab that follows is titled `Gitardo`, since what it shows changes. Should it name the
  repository too, as the tabs kept on one do, and tell itself from them by an icon? Built as `Gitardo`.
- **Q1799** — D94: `repo.follow-tab`, the panel and the side bar following the tab in focus, goes. Should it stay as
  a setting, off by default, for whoever worked that way? Not built.

### Of the blame of a line of a conflict, from Q1800

Questions of milestone M53 ([D95](#d95--the-blame-of-a-line-of-a-conflict-is-a-hint-asked-when-the-pointer-rests-proposed)), asked while it is planned; each is built as it says until the
maintainer answers otherwise.

- **Q1800** — `review.blame-places`: the 3 lines of the file shown around a conflict, faded, have no blame, since the
  file on disk is in no commit and each of them may come from either side. Should they be blamed in the side that has
  them, the current one first? Not built.
- **Q1801** — `review.blame-places`: a line both sides have is blamed in the current side. When the two sides wrote
  the same line with different commits, should the hint say both? Built with the current side alone.
- **Q1802** — `review.line-blame`: the Merge page, and the Flow Merge of the extension, show the same sides in their
  columns. Should a line there have the same hint? Not built: the maintainer asked for the review of the resolutions.
- **Q1803** — `review.blame-places`: the incoming side of a stash and of a patch of `git am`, and the base of a merge
  with more than one merge base, have no commit and so no blame. Should the stash be looked for among the stashes by
  what it has, and the hint of a patch say the author the patch names? Not built.
- **Q1804** — D95: the hint has no setting of its own and does not ask `blame.enabled`. Should a setting turn it off?
  Not built.
- **Q1805** — `ai.conflict-question`: should what the AI is asked about a conflict say, for the lines of each side,
  the summary and the date of the commit that last changed them, so that it can weigh a recent fix against an old
  line? Not built: it sends the names of authors and the words of commits to the provider, and wants a decision of
  its own.
- **Q1890** — `blame.read-lines`: its card gave the answer as `Vec<Option<BlameLine>>`, which has no room for the
  text of each line that its rules ask for. Built as `Vec<BlamedLine>`, each with the text of the line and its blame,
  and the card says so.
- **Q1891** — `review.line-blame`: the link of the hint says **Show `<short hash>` in the timeline** in Gitardo
  Desktop. The extension has no timeline: should its link say the same words? Built as **Show `<short hash>` in the
  graph**, the word of the extension for where it shows the commit.
- **Q1892** — `review.line-blame`: the end-to-end suite of the extension speaks to the views with their messages, and
  cannot move a pointer over a page. Its step asks what the page asks when the pointer rests on a line of the current
  side, and reads the author in the words the hint is made of; the pointer itself, the 400 ms and the place of the
  hint are not tested in the extension. Should `npm run test:ui` rest on a line? Not built.


### Of Explain with AI, from Q1836

Questions of milestone M57 ([D99](#d99--the-ai-says-what-commits-do-from-their-messages-and-their-diff-on-a-page-that-says-what-was-sent-proposed)), asked while it is
planned; each is built as it says until the maintainer answers otherwise.

- **Q1836** — `explain.changes`: where a branch started is asked, and the default is a branch named `main` or
  `master`, then the branch checked out. Should the default be read instead from the branch the remote says is its
  first (`origin/HEAD`), or from the branch under it in a stack (D81)? Built with the names.
- **Q1837** — `explain.question`: at most 100 commits and 40,000 characters of diff, for every model. Should the
  limits follow the model, where the host says how much it takes, as VS Code does? Built with fixed limits.
- **Q1838** — `explain.page`: an explanation is forgotten when the page closes, and asked again costs a request.
  Should the last ones be kept while the window is open, by what they explain? Not built.
- **Q1839** — `explain.release-notes`: a tag has no entry. Should **Draft release notes with AI** on a tag take the
  commits since the tag before it? Not built: the comparison of the two tags drafts them.
- **Q1840** — D99: nothing asks before the request is sent; the entry says where it sends and the page what was sent.
  Should the first request of a repository show what will be sent and ask, as M56 does for the authors of the lines
  of a conflict? Built without a question, as the draft of a commit message.
- **Q1841** — `explain.ask`: in the extension the first language model of VS Code is asked, with no effort, as for
  the draft of a commit message. Should it be the one chosen to resolve conflicts, or one chosen for this? Built with
  the first.
- **Q1842** — `explain.changes`: the uncommitted changes, and a comparison with the working tree, are not explained.
  Should they be, from the diff alone? Not built: the draft of a commit message already says what they do.
- **Q1843** — `explain.question`: no name of an author is sent. Should release notes be able to thank the authors,
  with a switch on the page that sends their names? Not built.
- **Q1844** — `explain.changes`: it is in the menus and on the comparison page, not in Quick search nor in the
  Command Palette of VS Code. Should **Explain the branch checked out with AI** be there? Not built.
- **Q1845** — `explain.read-material`: the diff of a range is read whole from git before it is cut, which for a range
  of years is many megabytes read to send 40,000 characters. Should git be stopped once enough is read? Built reading
  it whole.


### Of the checks and the review comments of a pull request, from Q1846

Questions of milestone M58 ([D100](#d100--checks-and-review-comments-are-read-from-github-and-shown-as-marks-with-hints-read-only-proposed)),
asked while it is planned; each is built as it says until the maintainer answers otherwise.

- **Q1846** — `github.checks-in-details`: the checks are listed in the inspector, and in the details of the
  extension. Should the page of a commit, and the tab of a commit of the extension, list them too, under
  **Signature**? Not built.
- **Q1847** — D100: nothing is asked without a token kept, and there is no setting. Should a setting turn the checks
  and the review comments off for whoever wants the pull requests on the labels and nothing more asked of GitHub?
  Not built.
- **Q1848** — `github.review-comments`: a thread is a mark with a hint. Should a click open it in a card that stays,
  with its text to select and its Markdown drawn, in place of opening GitHub? Built with the hint, in plain text,
  and the click that opens GitHub.
- **Q1849** — `github.place-review-comments`: a thread whose line was changed or moved since has no mark anywhere.
  Should the header of its file count them, "2 review comments on lines changed since", with a click that opens the
  pull request? Not built.
- **Q1850** — `github.review-comments`: in the extension the Diff page is VS Code's diff editor, where Gitardo draws
  nothing on the lines. Should the threads be given to VS Code as comments of the file (its Comments API, with no
  reply), which the extension GitHub Pull Requests also does when it is installed? Not built: the tab of a commit
  has the marks.
- **Q1851** — `hosting.read-pipelines`, `hosting.read-discussions`: GitLab numbers the lines of a discussion by the
  three commits of its position, and gives no text of the line. Is the text read from the commit of the position
  with git, when it is in the repository, the right way to place it? Specified so; not built.
- **Q1852** — `github.read-review-comments`: a pull request from a fork checked out by
  `hosting.checkout-pull-request` is not among those read by the name of a branch, and has no comments shown. Should
  the branch remember the number it was checked out from? Not built.
- **Q1853** — `github.read-commit-checks`: the first 50 checks of a commit, the first 100 threads of a pull request
  and the first 30 comments of a thread are read, and what is beyond is not said. Should the lines say "and more on
  GitHub"? Not built.
- **Q1854** — `github.checks-to-ask`: checks that run are asked again after 60 seconds, only while the timeline is
  drawn again for another reason. Should a timer ask while a mark says they run? Not built: the window draws when
  something happens.
- **Q1855** — `github.check-mark`: the mark is after the message. Should it be on the dot of the commit, or a column
  of its own in the rows on one line? Built after the message.


### Of staged changes absorbed, from Q1856

Questions of milestone M59 ([D101](#d101--staged-changes-are-absorbed-as-fixup-commits-by-blame-and-squashed-in-when-the-user-says-so-proposed)), asked while it is planned; each is built as it says until the
maintainer answers otherwise.

- **Q1856** — `fixup.absorb-targets`: lines added between the last line of one commit not pushed and the first line
  of another stay staged, since either could be meant. Should they go to the later of the two, which a rebase takes
  without a conflict? Built so that they stay.
- **Q1857** — `fixup.absorb-targets`: a change whose lines are of several commits not pushed stays whole. Should it
  be cut, each line going to its commit? Not built: the lines of one change are often one thought.
- **Q1858** — `fixup.read-unpushed-line`: a commit counts as pushed when any remote branch of any remote has it, as
  `rebase.read-pushed` reads it, not only the upstream of the branch as the ring of `graph.unpushed` does. Should a
  commit that is only on a remote branch of the user's own, such as a backup, be a target with a warning? Built
  without: it is never a target.
- **Q1859** — `fixup.read-unpushed-line`: the line ends at the first merge, so the lines of the commits a merge not
  pushed brought in stay staged. Should the squash rebase with `--rebase-merges` and the line go past merges? Not
  built.
- **Q1860** — `fixup.read-staged-lines`: the read runs `git write-tree`, which adds one tree object to the
  repository for what is in the index and changes nothing else; reads otherwise change nothing. Is that accepted, or
  should the tree be made by a first plan of its own? Built as a read.
- **Q1861** — `fixup.absorb`: its entry of the journal is in memory, as all are (Q4). Once Gitardo started again,
  Undo goes by the reflog and takes back the last fixup commit alone. Should the absorb leave what Undo needs in the
  git folder? Not built.
- **Q1862** — `fixup.absorb`: the question has **Absorb** alone, and the squash is offered after. Should it also have
  **Absorb and squash**, which would run the rebase in the same plan? Not built: D101 keeps the rewrite a step of its
  own.
- **Q1863** — `fixup.autosquash`: a `squash!` or an `amend!` commit among the commits it would make again wants a
  message typed in an editor, which a plan cannot answer, so it is refused with *Use the interactive rebase*. Should
  the messages be joined as `squash.join-messages` does? Not built.
- **Q1864** — `fixup.read-staged-lines`: a file staged as renamed, with lines changed, stays staged whole, since the
  blame is asked of the name it has in `HEAD`. Should its changes be followed across the rename? Not built.
- **Q1865** — `fixup.absorb`: `git reset --quiet` forgets a file marked to be added later (`git add -N`), which is
  untracked again after an absorb; its content is untouched. Should the absorb refuse while such a file is there, or
  reset only the files that are staged? Built as it is.

### Of the blame of a line in the Merge page and in the Flow Merge, from Q1806

Questions of milestone M54 ([D96](#d96--the-hint-of-who-last-changed-a-line-in-the-merge-page-and-in-the-flow-merge-too-proposed)), asked while it is planned; each is built as it says until the
maintainer answers otherwise.

- **Q1806** — `merge-view.line-blame`: a line of the result that a side wrote, between the markers of a conflict or in
  a region accepted, could have the hint of its line in that side. Should it? Not built: the result is the file on
  disk, and the maintainer asked for the sides and the base.
- **Q1807** — `merge-view.read-line-blame`: the lines are blamed in runs of 200, lines 1 to 200, 201 to 400 and so
  on. Should the run be the lines in sight, or the whole version once, read behind the page? Built with runs of 200.
- **Q1808** — `merge-view.line-blame`: every line of a column has the hint, those no side changed too. Should only the
  lines of a region have it, as in the review only the lines of a conflict do? Built on every line.
- **Q1809** — `merge-view.line-blame`: the hint opens under the pointer alone. Should the line of the cursor have it
  from the keyboard, with a key or an entry of its context menu (**Who last changed this line**), in the Merge page
  and in the review? Not built.
- **Q1810** — `merge-view.line-blame`: in the Flow Merge the hint is the page's own, the one of the review, not the
  hover of Monaco. Should it be Monaco's, to look like the hovers of the editor? Built as the page's own.
- **Q1811** — `merge-view.read-line-blame`: each read finds again the operation that stopped and its merge base
  before its one blame, since the page does not keep them. Should the page read them once, with its versions? Built
  as read each time.
- **Q1812** — `merge-view.line-blame`: the end-to-end suite of the extension cannot move a pointer over the Flow
  Merge. Its step asks what the page asks when the pointer rests on a line of the current side and reads the author
  in the words of the hint, as for the review (Q1892). Should `npm run test:ui` rest on a line? Not built.

### Of what the AI is told of the commits of the lines of a conflict, from Q1826

Questions of milestone M56 ([D98](#d98--the-ai-is-told-the-date-and-the-summary-of-the-commits-of-the-lines-of-a-conflict-when-the-user-turns-it-on-proposed)), asked while it is planned; each is built as it says until the
maintainer answers otherwise.

- **Q1826** — `ai.conflict-history`: the names of the authors are not sent. Should a second setting send them, for a
  team that wants the model to know whose a line is? Not built.
- **Q1827** — `ai.conflict-history`: only the lines of the two sides between the markers are said. Should the lines of
  the base, and the 40 lines before and after, have their commits too? Not built.
- **Q1828** — `ai.conflict-history`: the dates are said as they are, and the model compares them with each other.
  Should the question say today's date too, so that "recent" has a measure? Not built: the derivation reads no clock.
- **Q1829** — `ai.history-notice`: what is sent is agreed to once for the user, in every repository and with every
  provider. Should it be asked again for each repository, or when `ai.provider` changes? Built once for the user.
- **Q1830** — `ai.history-notice`: the question has **Send** and **Cancel**, and **Cancel** asks nothing. Should a
  third answer ask the AI this once without the commits? Not built.
- **Q1831** — `conflicts.aiHistory`: `conflicts.ai` is **Experimental**, and this setting, which does nothing without
  it, is not marked so, since the list of the experimental settings is the two that offer something by themselves.
  Should it be? Built not marked.
- **Q1832** — `ai.conflict-history`: the short hash of a commit is not sent, since the model can do nothing with it.
  Should it be, so that the reason of an answer can name the commit it weighed? Not built.
- **Q1833** — D98: the draft of a commit message and Ask Gitardo are told nothing of the history. Should the draft of
  a message be? Not built: the maintainer asked for the conflicts.
- **Q1834** — `ai.ask-conflict`: with the setting on, each question runs up to two `git blame` before it is sent,
  and under the extension the engine finds the conflict in the file again first. Should the blames the hint already
  read for the page be used? Not built: the question is written away from the page.

### Of the keys of the review and of the conflicts that are the same, from Q1816

Questions of milestone M55 ([D97](#d97--the-review-has-its-keys-and-conflicts-that-are-the-same-are-accepted-together-only-when-asked-proposed)), asked while it is planned; each is built as it says until the
maintainer answers otherwise.

- **Q1816** — `review.keyboard`: the keys are `F7`, `Shift+F7` and `Alt` with a letter, fixed in Gitardo Desktop,
  which has no setting for keys, and commands with keys that can be changed in VS Code. Should Gitardo Desktop have
  a page that lists its keys, and lets them be changed? Not built.
- **Q1817** — `review.keyboard`: a button of a card used with the pointer puts the focus on its card; a click on an
  empty part of a card does not. Should any click on a card do it? Built with the buttons alone in Gitardo Desktop;
  in the extension any click on a card does it.
- **Q1818** — `review.keyboard`: after `Alt+A` the focus stays on the conflict accepted, folded, and `F7` goes on.
  Should accepting go to the next conflict not accepted by itself? Built staying.
- **Q1819** — `review.keyboard`: `F7` past the last conflict goes round to the first, as in the Merge page. Should
  it stop at the last? Built going round.
- **Q1820** — `review.accept-same`: **Accept all N** puts the resolution of its card in place of a choice the user
  made on another of the same conflicts, since it was asked to; **Drop your choice** on that one brings back what
  was proposed, not the choice it had before. Should a conflict with a choice of its own be left out instead? Built
  replacing it.
- **Q1821** — `review.same`: across files the AI is asked about each of the same conflicts with the lines around it
  in its file, and one answer serves them all only once **Accept all N** is asked. Should **Ask the AI about the
  rest** ask once for the same conflict wherever it is? Built asking for each file.
- **Q1822** — `review.accept`: Gitardo Desktop kept what is accepted by file and fingerprint, so that of two
  conflicts that are the same in one file **Accept** on one took both, without saying it. Built by the place of
  the conflict among those of its file that are the same, which a conflict resolved above it does not move. A
  fold made by hand, and the sides and the base shown, are still kept by file and fingerprint: should they be of
  one card as well?
- **Q1823** — `review.keyboard`: the end-to-end suite of the extension does not press keys in a page: its step runs
  the commands the keys are bound to and reads what the tab was told to do; what the tab then does with the
  conflict in focus is tested as the function `reviewKey`. Should `npm run test:ui` press them in a window? Not
  built.


### Of the numbers of a repository, from Q1876

Questions of milestone M61 ([D103](#d103--the-numbers-of-a-repository-counted-from-one-git-log-as-it-prints-on-a-page-of-their-own-proposed)), asked while it is planned; each is built as it says until the
maintainer answers otherwise.

- **Q1876** — D103: the page of a repository counts the history of what is checked out, and a branch is chosen on the
  page. Should a repository be every branch (`--branches`, or what the timeline shows), so that work not merged yet
  is counted? Built with what is checked out.
- **Q1877** — `insights.read-numbers`: the span and the weeks go by the time a commit was committed, which is what
  `git log --since` reads, so that a commit written long ago and rebased last week is of last week. Should they go by
  the time it was written (`%at`), as the timeline dates its rows, at the price of commits of the span that fall
  outside its weeks? Built with the time of the commit.
- **Q1878** — `insights.count`: people are told apart by their name as `.mailmap` gives it, as `git shortlog` does,
  so that two people with one name are one. Should they be told apart by email, which splits whoever committed with
  two addresses and has no `.mailmap`? Built by name.
- **Q1879** — `insights.read-numbers`: the page of a file counts the commits of its path, and not those of the names
  it had before. Should it read the names first (`file-history.read-names`) and count them too, as the history of a
  file does? Not built.
- **Q1880** — `insights.week-bars`: a week is Monday to Sunday in UTC. Should it be the week of the time zone of the
  computer, and start on the day the system says weeks start? Built in UTC from Monday.
- **Q1881** — `insights.page`: the lists are the first 100 files and the first 100 people. Should the page list all of
  them, as it scrolls, or have a box that finds a file or a person among them? Not built.
- **Q1882** — `insights.page`: the branch is chosen on the page. Should the menu of a branch in the branch rail, and
  of a label in the timeline, have **Insights** too? Not built.
- **Q1883** — `insights.page`: files that are generated or vendored, lock files among them, come first in *changed
  most often* and in the lines of whoever committed them. Should the page leave out what a pattern names, or what
  `.gitattributes` marks `linguist-generated`? Not built.
- **Q1884** — `insights.page`: the numbers are those of when the page was opened, until **Refresh**. Should a commit
  made while the page is open read them again? Not built: the read is not a short one.
- **Q1885** — D103: the cap is 100,000 commits and has no setting. Should the page offer to go on past it, as the
  timeline loads more? Not built.


### Of a bisect that runs a test, from Q1866

Questions of milestone M60 ([D102](#d102--a-bisect-runs-a-test-by-git-bisect-run-shown-first-logged-as-it-prints-and-stopped-when-asked-proposed)), asked while it is planned; each is built as it says until the
maintainer answers otherwise.

- **Q1866** — `bisect.run`: the command is a line of `sh`, on Windows the `sh` of Git for Windows, since that is the
  shell `git bisect run` gives it to. The commands of a new worktree run with `cmd` there
  (`worktree-setup.command-steps`). Should the test run with `cmd`, or with `terminal.shellPath`, on Windows? Built
  with `sh`.
- **Q1867** — `bisect.test-of-task`: a task with `dependsOn`, with `options.env`, with `options.shell` or that is a
  background task is not offered as a test, and says why. Should the tasks it depends on run before each test, and its
  environment be set? Not built.
- **Q1868** — `bisect.run`: the test is typed each time. Should the last test of a repository be remembered, in the
  file of the workspace and in the workspace state of the extension, and proposed in the box? Not built: it needs a
  stored key in each app.
- **Q1869** — `bisect.run`: **Bisect with a test…** takes the commit it is asked on as the bad one and asks the name
  of a good one. Should it be offered on a selection of two commits, the older one good, and on a commit known to be
  good? Not built.
- **Q1870** — `bisect.run`: it is refused with changes of tracked files not committed. Should it offer to stash them
  and put them back when the bisect ends? Not built.
- **Q1871** — `bisect.banner`: while the test runs the banner says so, without the commit being tested nor how many
  are left, which the repository read at the end says; the log has them as git prints them. Should the repository be
  read after each commit tested, so that the banner counts down and the marks appear one by one? Not built.
- **Q1872** — `bisect.run`: a run that ends with only skipped commits left, or with an exit code of 128 or more, is
  said as git says it, in the words of the step that failed. Should Gitardo say it in its own words, with what to do
  next? Not built.
- **Q1873** — `bisect.run`: **Stop** ends the processes at once. Should it send an interrupt first and wait three
  seconds, as `tasks.stop` does, for a test that cleans up after itself? Not built.
- **Q1874** — `bisect.run`: in the extension the pick lists the tasks of VS Code whose run is a command of a shell;
  a task of another kind (`process`, or one an extension runs itself) is not listed. Should a `process` task be
  turned into a line of a shell? Not built.
- **Q1875** — `bisect.run`: should a test be given a time after which the commit is skipped, for a test that hangs
  on some commits? Not built: **Stop** ends it, and **Skip** marks the commit.
