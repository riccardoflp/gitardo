//! The Undo of an operation of Gitardo that the reflog does not see, from what the engine's journal kept of it.

use std::ffi::OsString;

use model::changes::pathspec;
use model::contract::{Context, Danger, FollowUp, JournalEntry, Plan, Step, Text, Undo, UndoRecord};
use model::state::Head;

/// The plan that takes back the operation of an entry of the journal.
pub(super) fn plan(context: &Context, entry: &JournalEntry) -> Plan {
    if let UndoRecord::StashDropped { message, commit } = &entry.record {
        return crate::stash::restore_plan(context, entry, (message, commit));
    }
    if entry.record == UndoRecord::SquashMerge {
        return crate::merge::undo_squash_plan(context, entry);
    }
    if matches!(entry.record, UndoRecord::ConflictsResolved { .. }) {
        return crate::conflicts::restore_plan(context, entry);
    }
    if let UndoRecord::NotesMoved {
        reference,
        before,
        after,
    } = &entry.record
    {
        return crate::note::restore_plan(context, entry, (reference, before.as_ref(), after.as_ref()));
    }
    let (what, arguments) = what_and_arguments(entry);
    let title = Text::from(format!("Undo {what}"));
    // Making a deleted branch again loses nothing, so it is only confirmed; the others move or delete what is there.
    let danger = match entry.record {
        UndoRecord::BranchDeleted { .. } => Danger::Confirm(Text::from(format!(
            "{title}. The branch does not get its upstream back."
        ))),
        // Nothing is lost: the fixup commits hold only what was staged.
        UndoRecord::Absorbed { .. } => Danger::Confirm(Text::from(format!(
            "{title}. The fixup commits go, and what they hold is staged again."
        ))),
        _ => Danger::Destructive(title.clone()), // Nothing more to say than what it takes back.
    };
    Plan {
        title,
        steps: vec![Step::git(context.repository.folder.clone(), arguments)],
        danger,
        undo: Undo::TakesBack(entry.number),
        after: vec![
            FollowUp::SelectHead,
            FollowUp::Say(Text::from(format!("Undid {what}."))),
        ],
        on_failure: Vec::new(),
    }
}

/// `git checkout <branch>` back to the branch checked out before, or `git checkout --detach <hash>` back to the commit
/// that was.
fn back_to(before: &Head) -> Vec<OsString> {
    let branch = before
        .branch
        .as_deref()
        .and_then(|full| full.strip_prefix("refs/heads/"));
    match (branch, &before.commit) {
        (Some(branch), _) => vec![OsString::from("checkout"), OsString::from(branch)],
        (None, Some(commit)) => ["checkout", "--detach", commit.as_str()].map(OsString::from).to_vec(),
        // The branch with no history is refused before the first commit, so that `HEAD` was always somewhere.
        (None, None) => Vec::new(),
    }
}

/// What the entry did, in words, and the arguments of the git command that takes it back.
fn what_and_arguments(entry: &JournalEntry) -> (String, Vec<OsString>) {
    let words = |list: &[&str]| list.iter().map(OsString::from).collect::<Vec<_>>();
    match &entry.record {
        UndoRecord::BranchDeleted { name, commit } => (
            format!("the deletion of branch {name}"),
            words(&["branch", name, commit.as_str()]),
        ),
        UndoRecord::BranchWithNoHistory { name, before } => (
            format!("the creation of branch {name} with no history"),
            back_to(before),
        ),
        UndoRecord::BranchCreated { name } => {
            (format!("the creation of branch {name}"), words(&["branch", "-D", name]))
        }
        UndoRecord::StashDropped { message, commit } => (
            format!("the drop of the stash \"{message}\""),
            words(&["stash", "store", "-m", message, commit.as_str()]),
        ),
        UndoRecord::ConflictsResolved { files } => {
            let mut arguments = words(&["checkout", "--merge", "--"]);
            arguments.extend(files.iter().map(|file| pathspec(file)));
            let count = match files.len() {
                1 => String::from("1 file"),
                count => format!("{count} files"),
            };
            (format!("the resolution of the conflicts in {count}"), arguments)
        }
        UndoRecord::SquashMerge => (String::from("the squash merge"), words(&["reset", "--merge"])),
        UndoRecord::Series { head_before } => (
            format!("\"{}\"", entry.title),
            words(&["reset", "--keep", head_before.as_str()]),
        ),
        UndoRecord::Absorbed { head_before } => (
            format!("\"{}\"", entry.title),
            words(&["reset", "--soft", head_before.as_str()]),
        ),
        UndoRecord::SplitLast { commit } => (
            format!("the split of {}", commit.short()),
            words(&["reset", "--mixed", commit.as_str()]),
        ), // `undo.last` takes these back by the reflog or refuses, and the notes have a plan of their own: never here.
        UndoRecord::Reflog
        | UndoRecord::Rewrite { .. }
        | UndoRecord::NotUndoable { .. }
        | UndoRecord::NotesMoved { .. } => (format!("\"{}\"", entry.title), Vec::new()),
    }
}
