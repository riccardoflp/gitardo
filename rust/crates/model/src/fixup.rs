//! The staged changes an absorb reads, where each of them goes, and the patches that take them there
//! (`docs/features/07-history-rewriting.md`, D101).

mod absorb_patches;
mod absorb_targets;

pub use absorb_patches::absorb_patches;
pub use absorb_targets::{AbsorbTarget, Absorption, ChangePlace, StayReason, Staying, absorb_targets};

use crate::CommitId;
use crate::commit::Commit;

/// What is staged, cut into changes of lines, with who last changed the lines of each (`fixup.read-staged-lines`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct StagedLines {
    /// The commit checked out; none before the first commit.
    pub head: Option<CommitId>,
    /// The tree of the index as `git write-tree` wrote it, by its hash.
    pub tree: String,
    /// The commits not pushed a fixup can go to, newest first (`fixup.read-unpushed-line`).
    pub line: Vec<Commit>,
    /// The staged files, in git's order.
    pub files: Vec<StagedFile>,
}

/// A staged file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StagedFile {
    /// Its path from the top of the working tree, with `/`.
    pub path: String,
    /// What is staged of it.
    pub content: StagedContent,
}

/// What is staged of a file: changes of lines, or the file whole.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StagedContent {
    /// A file with no changes of lines to go by.
    Whole(WholeFile),
    /// The changes of the lines of a file both `HEAD` and the index have.
    Lines(LineChanges),
}

/// Why a staged file has no changes of lines.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WholeFile {
    /// It is new.
    Added,
    /// It is deleted.
    Deleted,
    /// It is binary.
    Binary,
    /// Anything else: its mode or its type changed, or it is a submodule.
    Other,
}

/// The changes of the lines of one file.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LineChanges {
    /// The lines that head the diff of the file as git printed them, `diff --git`, `---` and `+++`, each with its line
    /// break: what heads its patches.
    pub head: Vec<u8>,
    /// The changes, from the top of the file.
    pub changes: Vec<StagedChange>,
}

/// One run of lines changed, as git reports it with no line of context.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct StagedChange {
    /// Where it is in the file of `HEAD` and in the staged file.
    pub place: ChangeLines,
    /// Its lines as git printed them, each with its mark and its line break, the mark of a file with no line break at
    /// its end among them.
    pub lines: Vec<u8>,
    /// Who last changed the lines it removes and those beside it.
    pub blame: ChangeBlame,
}

/// Where a change is, as the `@@` line of git says it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ChangeLines {
    /// The first line it removes in the file of `HEAD`, from 1; when it removes none, the line it comes after, 0 for
    /// the top.
    pub old_start: usize,
    /// How many lines it removes.
    pub old_count: usize,
    /// The first line it adds in the staged file, from 1; when it adds none, the line its removal comes after.
    pub new_start: usize,
    /// How many lines it adds.
    pub new_count: usize,
}

/// Who last changed, as of `HEAD`, the lines a change removes and the lines right beside them.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ChangeBlame {
    /// The commits of the lines it removes, each once, in the order of the lines.
    pub removed: Vec<CommitId>,
    /// The commit of the line right before the lines it removes, or of the line it comes after; none at the top of the
    /// file, or with no blame.
    pub before: Option<CommitId>,
    /// The commit of the line right after the lines it removes, or of the line it comes before; none at the end of the
    /// file, or with no blame.
    pub after: Option<CommitId>,
}
