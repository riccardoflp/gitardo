//! `fixup.absorb`: puts each staged change, as a fixup commit, on the commit not pushed that last changed its lines.

mod said;

use std::ffi::OsString;

use model::contract::{
    AnswerKey, Answers, Context, Danger, FeatureId, FollowUp, Outcome, Plan, Query, Question, QuestionKind, Step, Text,
    Undo, UndoRecord,
};
use model::fixup::{Absorption, StagedLines, absorb_patches, absorb_targets};

use crate::rebase::{refuse, refuse_under_way};

/// What is staged, with who last changed its lines, as read before the question.
pub const STAGED: AnswerKey = AnswerKey("staged");

/// The question that says what goes where and what runs.
pub const ABSORB: AnswerKey = AnswerKey("absorb");

/// What is staged, read again once the question is answered.
pub const CHECKED: AnswerKey = AnswerKey("checked");

/// Said while a file is in conflict.
pub(super) const RESOLVE_FIRST: &str = "Resolve the conflicts first.";
/// Said with nothing staged.
const STAGE_FIRST: &str = "Stage the changes to absorb first.";
/// Said before the first commit.
const NO_COMMIT: &str = "There is no commit to absorb into yet.";
/// Said when what is staged is not what the question showed.
const CHANGED: &str = "The staged changes are no longer what was shown. Try again.";
/// Said when a step failed, once the index was put back.
const PUT_BACK: &str = "What was not absorbed is staged as it was.";

/// Reads what is staged with the commits that last changed its lines (`fixup.read-staged-lines`), finds the commit
/// each change goes to (`fixup.absorb-targets`) and asks, saying what goes where, what stays and the commands. Once
/// answered, it reads what is staged again, and runs only when nothing changed: the index emptied of what is staged,
/// then for each commit, oldest first, the patch of its changes (`fixup.absorb-patches`) applied to the index and
/// committed with `git commit --fixup`, and last the index put back to the tree it had, which leaves staged exactly
/// what was not absorbed. That last step runs also when one before it failed or the plan was cancelled.
///
/// Feature: fixup.absorb
#[must_use]
pub fn absorb(context: &Context, answers: &Answers) -> Outcome {
    if let Some(refusal) = refuse_under_way(context) {
        return refusal;
    }
    let working_tree = &context.repository.working_tree;
    if !working_tree.conflicted.is_empty() {
        return refuse(RESOLVE_FIRST);
    }
    if context.repository.head.commit.is_none() {
        return refuse(NO_COMMIT);
    }
    if working_tree.staged.is_empty() {
        return refuse(STAGE_FIRST);
    }
    let Some(staged) = answers.staged_lines(STAGED) else {
        return Outcome::Read(STAGED, Query::StagedLines);
    };
    let absorption = absorb_targets(staged);
    if absorption.targets.is_empty() {
        return refuse(&said::nothing_to_absorb(&absorption));
    }
    let title = said::title(&absorption);
    let (steps, put_back) = steps(context, staged, &absorption);
    if !answers.is_confirmed(ABSORB) {
        let detail = said::detail(staged, &absorption, (&steps, &put_back));
        return Outcome::Ask(Question {
            key: ABSORB,
            kind: QuestionKind::Confirm {
                accept: Text::from("Absorb"),
            },
            title: Text::from(format!("{title}?")),
            detail: Some(Text::from(detail)),
            default: None,
        });
    }
    match answers.staged_lines(CHECKED) {
        None => Outcome::Read(CHECKED, Query::StagedLines),
        Some(checked) if checked != staged => refuse(CHANGED),
        Some(_) => Outcome::Run(plan(staged, &absorption, (title, steps, put_back))),
    }
}

/// The steps of the absorb, and the step that puts the index back, which the engine runs once they ended.
fn steps(context: &Context, staged: &StagedLines, absorption: &Absorption) -> (Vec<Step>, Step) {
    let folder = &context.repository.folder;
    let mut steps = vec![Step::git(folder.clone(), ["reset", "--quiet"])];
    let apply = ["apply", "--cached", "--unidiff-zero", "--whitespace=nowarn", "-"];
    for (target, patch) in absorption.targets.iter().zip(absorb_patches(staged, absorption)) {
        steps.push(Step::Git {
            arguments: apply.into_iter().map(OsString::from).collect(),
            directory: folder.clone(),
            input: Some(patch),
        });
        let fixup = format!("--fixup={}", target.commit.id);
        steps.push(Step::git(folder.clone(), ["commit", fixup.as_str()]));
    }
    // Every path of the index is given what the tree has for it: `git read-tree -m` refuses a file changed on disk.
    let put_back = Step::git(folder.clone(), ["reset", "--quiet", staged.tree.as_str(), "--", ":/"]);
    (steps, put_back)
}

/// The plan: the question was its confirmation, and Undo takes the fixup commits back from the journal.
fn plan(staged: &StagedLines, absorption: &Absorption, (title, steps, put_back): (String, Vec<Step>, Step)) -> Plan {
    let undo = match &staged.head {
        Some(head) => Undo::Journal(UndoRecord::Absorbed {
            head_before: head.clone(),
        }),
        None => Undo::ByReflog, // Refused before the first commit: never here.
    };
    Plan {
        title: Text::from(title),
        steps,
        // The question said what goes where and what runs: it was the confirmation, whatever `commandPreview` says.
        danger: Danger::Agreed,
        undo,
        after: vec![
            FollowUp::Cleanup(put_back),
            FollowUp::Say(Text::from(said::absorbed(absorption))),
            FollowUp::Offer(FeatureId("fixup.autosquash"), Text::from("Squash the fixups in")),
        ],
        on_failure: vec![FollowUp::Say(Text::from(PUT_BACK))],
    }
}

#[cfg(test)]
#[allow(non_snake_case, reason = "tests are named <feature>__<what they check>")]
mod tests;
