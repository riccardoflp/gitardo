//! What Undo needs to take back an operation of Gitardo that the reflog does not see: kept by the engine in its journal,
//! as each plan said when it ran (`undo.journal`).

use crate::CommitId;
use crate::state::Head;

use super::Text;

/// What a plan leaves for Undo: how it is taken back, or why it is not.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UndoRecord {
    /// A move of `HEAD` or of the branch checked out: Undo takes it back by the reflog (`undo.last`).
    Reflog,
    /// What Undo cannot take back, a push, a fetch, a tag, a stash or a worktree: Undo refuses with the reason, rather
    /// than take back the operation before it, until `HEAD` moves.
    NotUndoable {
        /// Why, as the plan says it.
        reason: Text,
    },
    /// A branch was created and not checked out: Undo deletes it.
    BranchCreated {
        /// Its name, without `refs/heads/`.
        name: String,
    },
    /// A branch with no history was checked out, which git writes in no reflog: Undo checks out again what was checked
    /// out before, and the branch, which has no commit, is gone with it (`branch.create-orphan`).
    BranchWithNoHistory {
        /// Its name, without `refs/heads/`.
        name: String,
        /// What was checked out before.
        before: Head,
    },
    /// A branch was deleted: Undo creates it again at the same commit, without its upstream.
    BranchDeleted {
        /// Its name, without `refs/heads/`.
        name: String,
        /// The commit it was at.
        commit: CommitId,
    },
    /// A stash was dropped: Undo stores it again with its message.
    StashDropped {
        /// Its message.
        message: String,
        /// Its commit.
        commit: CommitId,
    },
    /// The conflicts of these files were resolved: Undo marks them again, staged ones included.
    ConflictsResolved {
        /// The files, relative to the top of the working tree.
        files: Vec<String>,
    },
    /// A squash merge, which leaves its changes staged and nothing committed: Undo resets them away.
    SquashMerge,
    /// A series of commits made at once (cherry-picks, a patch applied as commits, a squash, the split of an older
    /// commit): Undo takes them all back to where `HEAD` was before.
    Series {
        /// Where `HEAD` was before the series.
        head_before: CommitId,
    },
    /// Staged changes absorbed as fixup commits (`fixup.absorb`): Undo moves `HEAD` back with `git reset --soft`, so
    /// that the fixup commits go and what they hold is staged again.
    Absorbed {
        /// Where `HEAD` was before the fixup commits.
        head_before: CommitId,
    },
    /// The reference of notes moved, a note written, removed, fetched or merged: Undo puts it back where it was, or
    /// deletes it when there was none, as its reflog has it (`note.edit`, `note.remove`, `note.fetch`, Q1215).
    NotesMoved {
        /// The reference: `refs/notes/commits`.
        reference: String,
        /// Where it was before; none when it was not there.
        before: Option<CommitId>,
        /// Where the plan left it, which the engine fills from the read after it; none when it is gone, or not known.
        after: Option<CommitId>,
    },
    /// The last commit was split: Undo resets to it, keeping the files it added, which are untracked now.
    SplitLast {
        /// The commit that was split.
        commit: CommitId,
    },
    /// A rewrite of the branch checked out that moved the other branches of a stack with it (`rebase.update-refs`):
    /// Undo takes the branch rewritten back by the reflog, then puts the others back in one `git update-ref --stdin`
    /// (`undo.moved-branches`).
    Rewrite {
        /// The branches it moved, with the commit each was on before, and, once it ran, the one it left each on.
        moved: Vec<super::MovedBranch>,
    },
}

impl UndoRecord {
    /// Whether the entry is kept also when the plan stopped half way on a conflict: a squash merge, a series of
    /// commits and the fixup commits of an absorb are taken back whole, also from where they stopped.
    #[must_use]
    pub fn holds_after_a_stop(&self) -> bool {
        matches!(
            self,
            UndoRecord::SquashMerge | UndoRecord::Series { .. } | UndoRecord::Absorbed { .. }
        )
    }
}

/// An entry of the journal: what a plan of Gitardo left for Undo, and where `HEAD` was once it ran.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JournalEntry {
    /// Its number, in the order the entries were made, so that the plan of Undo can say which one it takes back.
    pub number: u64,
    /// What the plan did, in words: its title.
    pub title: Text,
    /// What Undo needs.
    pub record: UndoRecord,
    /// What was checked out once the plan ran. The entry holds only while it still is.
    pub head: Head,
}
