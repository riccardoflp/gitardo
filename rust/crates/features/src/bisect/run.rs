//! `bisect.run`: has git test each commit of a bisect by itself with a command of the user's or a task of the
//! repository, `git bisect run`, from where a bisect is or together with its start.

use model::CommitId;
use model::bisect::{run_arguments, test_of_task};
use model::contract::{
    AnswerKey, Answers, Context, Danger, FollowUp, Outcome, Plan, Query, Question, QuestionKind, Refusal, Step, Target,
    Text, Undo, Validation,
};
use model::tasks::TaskChoice;
use model::trust::Trust;

use super::{END_FIRST, NO_BISECT, refuse_while_operation};

/// The name of the last commit known to be good, when the run starts the bisect: a tag, a branch or a hash.
pub const GOOD: AnswerKey = AnswerKey("good");
/// The test: a command for `sh`.
pub const COMMAND: AnswerKey = AnswerKey("command");
/// The commit the name of the good one stands for.
const GOOD_COMMIT: AnswerKey = AnswerKey("good-commit");
/// Whether the good commit is an ancestor of the bad one.
const GOOD_BEFORE: AnswerKey = AnswerKey("good-before-bad");

/// What is said with changes of tracked files not committed.
const CHANGES_FIRST: &str = "Commit or stash your changes first: the test judges each commit as git checks it out.";

/// Runs `git bisect run sh -c <command>`: git checks out each commit left, runs the test there and marks the commit
/// by its exit code, 0 good, 125 skipped, any other from 1 to 127 bad, until one commit is left. On a bisect with a
/// good and a bad commit it runs from where the bisect is; on a commit with no bisect under way it takes the commit as
/// the bad one, asks the name of a good one, and starts the bisect in the same plan. The test is a command asked, or
/// the task of the Tasks tab it was invoked on. The plan is always shown first, since it runs a command at every
/// commit; it is refused with changes not committed, and for a task in a folder not trusted.
///
/// Feature: bisect.run
#[must_use]
pub fn run(context: &Context, answers: &Answers) -> Outcome {
    if let Some(refusal) = refuse_while_operation(context) {
        return refusal;
    }
    let bad = match bad_to_start_from(context) {
        Ok(bad) => bad,
        Err(refusal) => return *refusal,
    };
    let tree = &context.repository.working_tree;
    if !(tree.staged.is_empty() && tree.unstaged.is_empty() && tree.conflicted.is_empty()) {
        return refuse(CHANGES_FIRST);
    }
    let marks = match bad {
        Some(bad) => match good_commit(answers, bad) {
            Ok(good) => Some((bad, good)),
            Err(outcome) => return *outcome,
        },
        None => None,
    };
    let command = match test(context, answers) {
        Ok(command) => command,
        Err(outcome) => return *outcome,
    };
    Outcome::Run(plan(context, marks, &command))
}

fn refuse(said: &str) -> Outcome {
    Outcome::Refuse(Refusal::saying(said))
}

/// The commit a run that starts the bisect takes as the bad one: the commit it was invoked on, while no bisect is
/// under way; none during a bisect that has a good and a bad commit and has not found the first bad one, which the run
/// goes on from.
fn bad_to_start_from(context: &Context) -> Result<Option<&CommitId>, Box<Outcome>> {
    let Some(bisect) = &context.repository.bisect else {
        return match &context.target {
            Target::Commit(commit) => Ok(Some(commit)),
            // The banner and the Tasks tab offer it during a bisect only.
            _ => Err(Box::new(refuse(NO_BISECT))),
        };
    };
    if bisect.bad.is_none() || bisect.good.is_empty() {
        return Err(Box::new(refuse("Mark a good and a bad commit first.")));
    }
    if bisect.remaining == Some(1) {
        return Err(Box::new(refuse("The bisect found the first bad commit already.")));
    }
    Ok(None)
}

/// The good commit of a run that starts the bisect: the one the name asked stands for, which has to be an ancestor of
/// the bad one.
fn good_commit(answers: &Answers, bad: &CommitId) -> Result<CommitId, Box<Outcome>> {
    let Some(name) = answers.text(GOOD).map(str::trim).filter(|name| !name.is_empty()) else {
        return Err(Box::new(Outcome::Ask(good_question(bad))));
    };
    let Some(commit) = answers.commit(GOOD_COMMIT) else {
        let revision = name.to_owned();
        return Err(Box::new(Outcome::Read(GOOD_COMMIT, Query::Revision { revision })));
    };
    let Some(commit) = commit else {
        return Err(Box::new(refuse(&format!("Git knows no commit named `{name}`."))));
    };
    let not_before = || {
        let short = bad.short();
        Box::new(refuse(&format!(
            "`{name}` is not before `{short}`: the good commit has to be an ancestor of the bad one."
        )))
    };
    if commit == bad {
        return Err(not_before());
    }
    match answers.flag(GOOD_BEFORE) {
        Some(true) => Ok(commit.clone()),
        Some(false) => Err(not_before()),
        None => Err(Box::new(Outcome::Read(
            GOOD_BEFORE,
            Query::IsAncestor {
                ancestor: commit.as_str().to_owned(),
                descendant: bad.as_str().to_owned(),
            },
        ))),
    }
}

/// **The last commit known to be good**.
fn good_question(bad: &CommitId) -> Question {
    Question {
        key: GOOD,
        kind: QuestionKind::Text {
            placeholder: Some(Text::from("v1.2.0")),
            validation: Validation::Required(Text::from("Name a commit: a tag, a branch or a hash.")),
        },
        title: Text::from("The last commit known to be good"),
        detail: Some(Text::from(format!(
            "{} is the bad one: git tests the commits between the two.",
            bad.short()
        ))),
        default: None,
    }
}

/// The test: the command of the task the run was invoked on, in a folder trusted, or the command asked.
fn test(context: &Context, answers: &Answers) -> Result<String, Box<Outcome>> {
    if let Target::Task(target) = &context.target {
        let task = match &target.choice {
            TaskChoice::Task(reference) => target.tasks.find(reference),
            TaskChoice::Group(_) | TaskChoice::Trust | TaskChoice::MakeFile => None,
        };
        let Some(task) = task else {
            return Err(Box::new(refuse("Choose a task in the Tasks tab.")));
        };
        if context.settings.trust != Trust::Trusted {
            return Err(Box::new(refuse(crate::tasks::run::NOT_TRUSTED)));
        }
        return test_of_task(task, &context.repository.folder).map_err(|why| {
            let said = format!("`{}` cannot be the test of a bisect. {}", task.reference, why.said());
            Box::new(refuse(&said))
        });
    }
    match answers
        .text(COMMAND)
        .map(str::trim)
        .filter(|command| !command.is_empty())
    {
        Some(command) => Ok(command.to_owned()),
        None => Err(Box::new(Outcome::Ask(test_question(context)))),
    }
}

/// **The test to run at each commit**.
fn test_question(context: &Context) -> Question {
    Question {
        key: COMMAND,
        kind: QuestionKind::Text {
            placeholder: Some(Text::from("npm test")),
            validation: Validation::Required(Text::from("Type the command that tests a commit.")),
        },
        title: Text::from("The test to run at each commit"),
        detail: Some(Text::from(format!(
            "A command for sh, run in {}. Exit code 0 marks a commit good, 125 skips it, any other from 1 to 127 \
             marks it bad.",
            context.repository.folder.display()
        ))),
        default: None,
    }
}

/// The plan: the start of the bisect and its two marks, when the run starts it, then `git bisect run`. Undo does not
/// take it back while the bisect is under way.
fn plan(context: &Context, marks: Option<(&CommitId, CommitId)>, command: &str) -> Plan {
    let folder = &context.repository.folder;
    let mut steps = Vec::new();
    if let Some((bad, good)) = marks {
        steps.push(Step::git(folder.clone(), ["bisect", "start"]));
        steps.push(Step::git(folder.clone(), ["bisect", "bad", bad.as_str()]));
        steps.push(Step::git(folder.clone(), ["bisect", "good", good.as_str()]));
    }
    steps.push(Step::git(folder.clone(), run_arguments(command)));
    Plan {
        title: Text::from(format!("Bisect with `{command}`")),
        steps,
        danger: Danger::Confirm(Text::from(format!(
            "It runs `{command}` at every commit git checks out."
        ))),
        undo: Undo::Impossible(Text::from(END_FIRST)),
        after: vec![FollowUp::CheckBisect],
        on_failure: Vec::new(),
    }
}

#[cfg(test)]
#[path = "run_tests.rs"]
mod tests;
