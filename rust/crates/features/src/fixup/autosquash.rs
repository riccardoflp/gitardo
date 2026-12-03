//! `fixup.autosquash`: folds every `fixup!` commit not pushed into the commit it is for, with one rebase.

use model::commit::Commit;
use model::contract::{AnswerKey, Answers, Context, Danger, Outcome, Plan, Query, Step, Text, Undo};

use super::absorb::RESOLVE_FIRST;
use crate::rebase::{refuse, refuse_under_way, stack};

/// The commits not pushed, newest first.
pub const UNPUSHED: AnswerKey = AnswerKey("unpushed");

/// What the subject of a fixup commit starts with.
const FIXUP: &str = "fixup! ";
/// What the subjects of the commits that want a message typed start with.
const WANT_A_MESSAGE: [&str; 2] = ["squash! ", "amend! "];

/// Said when no fixup has its commit in the line.
const NO_FIXUP: &str = "No fixup commit has its commit among the commits not pushed.";
/// Said when the rebase would stop to ask for a message.
const WANTS_A_MESSAGE: &str =
    "A squash! or amend! commit is among them, which wants a message typed: use the interactive rebase.";
/// Said in the confirmation when something is staged.
const STAGED_COMES_BACK: &str = "What is staged is set aside meanwhile and comes back not staged.";

/// Reads the commits not pushed (`fixup.read-unpushed-line`), finds the oldest of them a `fixup!` commit is for, and
/// runs `git rebase -i --autosquash --autostash` from its parent with the todo list git prepares itself, which moves
/// each `fixup!` commit under its commit. The other branches on the commits made again move with it by
/// `--update-refs`, as `rebase.update-refs` decides. A fixup of a commit that is pushed, or before a merge, stays a
/// commit.
///
/// Feature: fixup.autosquash
#[must_use]
pub fn autosquash(context: &Context, answers: &Answers) -> Outcome {
    if let Some(refusal) = refuse_under_way(context) {
        return refusal;
    }
    if !context.repository.working_tree.conflicted.is_empty() {
        return refuse(RESOLVE_FIRST);
    }
    let Some(line) = answers.commits(UNPUSHED) else {
        return Outcome::Read(UNPUSHED, Query::UnpushedLine);
    };
    let fixups = fixups(line);
    let Some(target) = fixups.oldest.and_then(|oldest| line.get(oldest)) else {
        return refuse(NO_FIXUP);
    };
    let made_again = line.iter().take(fixups.oldest.map_or(0, |oldest| oldest + 1));
    let wants_a_message = |commit: &Commit| WANT_A_MESSAGE.iter().any(|start| commit.subject.starts_with(start));
    if made_again.into_iter().any(wants_a_message) {
        return refuse(WANTS_A_MESSAGE);
    }
    let parent = format!("{}^", target.id);
    let base = (!target.parents.is_empty()).then_some(parent.as_str());
    let tip = stack::checked_out_tip(context);
    let decided = match stack::decide(context, answers, (base, &tip)) {
        Ok(decided) => decided,
        Err(read) => return *read,
    };
    let mut arguments = vec![
        "-c",
        "sequence.editor=true",
        "rebase",
        "-i",
        "--autosquash",
        "--autostash",
    ];
    arguments.extend(decided.option);
    arguments.push(base.unwrap_or("--root"));
    let plan = Plan {
        title: Text::from(title(fixups.count, target)),
        steps: vec![Step::git(context.repository.folder.clone(), arguments)],
        danger: Danger::Confirm(Text::from(warning(context, target))),
        undo: Undo::ByReflog,
        after: crate::range_diff::see_what_changed_here(context).into_iter().collect(),
        on_failure: Vec::new(),
    };
    Outcome::Run(stack::with_todo_stack(plan, answers, &decided))
}

/// The fixups of a line of commits that have their commit in it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
struct Fixups {
    /// How many there are.
    count: usize,
    /// The place in the line of the oldest commit one of them is for.
    oldest: Option<usize>,
}

/// The fixups of the line, newest first, that have their commit among the commits older than them: a commit whose
/// subject is what the fixup names, or starts with it, or whose hash starts with it, as git matches them.
fn fixups(line: &[Commit]) -> Fixups {
    let mut found = Fixups::default();
    for (place, commit) in line.iter().enumerate() {
        let Some(mut wanted) = commit.subject.strip_prefix(FIXUP) else {
            continue;
        };
        while let Some(rest) = wanted.strip_prefix(FIXUP) {
            wanted = rest;
        }
        let is_wanted = |older: &Commit| {
            !wanted.is_empty() && (older.subject.starts_with(wanted) || older.id.as_str().starts_with(wanted))
        };
        let oldest = line
            .iter()
            .enumerate()
            .skip(place + 1)
            .filter(|(_, older)| is_wanted(older))
            .map(|(older, _)| older)
            .next_back();
        if let Some(oldest) = oldest {
            found.count += 1;
            found.oldest = found.oldest.max(Some(oldest));
        }
    }
    found
}

/// *Squash 3 fixups into their commits*, or *Squash the fixup into `<short>`* for one.
fn title(count: usize, target: &Commit) -> String {
    match count {
        1 => format!("Squash the fixup into {}", target.id.short()),
        count => format!("Squash {count} fixups into their commits"),
    }
}

/// What the confirmation warns of: what is rewritten, and what becomes of what is staged.
fn warning(context: &Context, target: &Commit) -> String {
    let mut warning = format!(
        "This rewrites {} and every commit after it. If a fixup does not fit there, the rebase stops with conflicts.",
        target.id.short()
    );
    if !context.repository.working_tree.staged.is_empty() {
        warning.push(' ');
        warning.push_str(STAGED_COMES_BACK);
    }
    warning
}

#[cfg(test)]
#[allow(non_snake_case, reason = "tests are named <feature>__<what they check>")]
mod tests;
