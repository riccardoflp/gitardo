//! The tests of `bisect.run` as a function: contexts and answers in, outcomes out.

#![allow(non_snake_case, reason = "tests are named <feature>__<what they check>")]

use std::path::PathBuf;
use std::sync::Arc;

use model::contract::{Answer, Answers, Context, Danger, FollowUp, Outcome, Query, Target};
use model::state::Operation;
use model::tasks::{Background, Task, TaskChoice, TaskKind, TaskReference, TaskTarget, Tasks, Word};
use model::trust::Trust;

use super::{COMMAND, GOOD, GOOD_BEFORE, GOOD_COMMIT, run};
use crate::bisect::testing::{bisecting, marked};
use crate::testing::{commit, lines, modified, plan, question};

/// A bisect with `1` good, `e` bad and four commits left, the banner asking.
fn waiting() -> Context {
    bisecting(Some(marked(Some('e'), &['1'], Some(4))), Target::Head)
}

fn refused(outcome: Outcome) -> String {
    match outcome {
        Outcome::Refuse(refusal) => refusal.message.as_str().to_owned(),
        other => panic!("refused, not {other:?}"),
    }
}

fn with_command(command: &str) -> Answers {
    Answers::new().with(COMMAND, Answer::Text(command.to_owned()))
}

/// The same context with the repository changed.
fn changed(mut context: Context, change: impl FnOnce(&mut model::state::RepositoryState)) -> Context {
    let mut state = (*context.repository).clone();
    change(&mut state);
    context.repository = Arc::new(state);
    context
}

/// The Tasks tab asking with a task of the worktree `repository`.
fn on_task(task: Task, trust: Trust) -> Context {
    let reference = task.reference.clone();
    let target = TaskTarget {
        tasks: Tasks {
            workspace: vec![task],
            ..Tasks::default()
        },
        choice: TaskChoice::Task(reference),
        running: Vec::new(),
    };
    let mut context = bisecting(Some(marked(Some('e'), &['1'], Some(4))), Target::Task(Box::new(target)));
    context.settings.trust = trust;
    context
}

fn shell_task(command: &str) -> Task {
    Task {
        kind: TaskKind::Shell,
        command: Some(Word::plain(command)),
        ..Task::named(TaskReference::workspace("test"), PathBuf::from("repository"))
    }
}

#[test]
fn bisect_run__on_a_bisect_with_both_marks_the_plan_is_one_git_bisect_run_always_confirmed() {
    let asked = question(run(&waiting(), &Answers::new()));
    assert_eq!(asked.key, COMMAND);
    assert_eq!(asked.title.as_str(), "The test to run at each commit");
    assert!(asked.detail.unwrap().as_str().contains("125 skips it"));
    let plan = plan(run(&waiting(), &with_command(" make test ")));
    assert_eq!(plan.title.as_str(), "Bisect with `make test`");
    assert_eq!(lines(&plan), ["git bisect run sh -c \"make test\""]);
    let Danger::Confirm(reason) = &plan.danger else {
        panic!("shown first whatever commandPreview says")
    };
    assert_eq!(reason.as_str(), "It runs `make test` at every commit git checks out.");
    assert_eq!(plan.after, [FollowUp::CheckBisect]);
}

#[test]
fn bisect_run__on_a_commit_with_no_bisect_it_starts_marks_both_and_runs() {
    let context = bisecting(None, Target::Commit(commit('e')));
    let asked = question(run(&context, &Answers::new()));
    assert_eq!(asked.key, GOOD);
    assert_eq!(asked.title.as_str(), "The last commit known to be good");
    let named = with_command("make test").with(GOOD, Answer::Text(String::from("v1")));
    let Outcome::Read(key, Query::Revision { revision }) = run(&context, &named) else {
        panic!("the name is read")
    };
    assert_eq!((key, revision.as_str()), (GOOD_COMMIT, "v1"));
    let read = named.with(GOOD_COMMIT, Answer::Commit(Some(commit('1'))));
    let Outcome::Read(key, Query::IsAncestor { ancestor, descendant }) = run(&context, &read) else {
        panic!("whether it is an ancestor is read")
    };
    assert_eq!(key, GOOD_BEFORE);
    assert_eq!(
        (ancestor, descendant),
        (commit('1').to_string(), commit('e').to_string())
    );
    let plan = plan(run(&context, &read.with(GOOD_BEFORE, Answer::Flag(true))));
    assert_eq!(
        lines(&plan),
        [
            String::from("git bisect start"),
            format!("git bisect bad {}", commit('e')),
            format!("git bisect good {}", commit('1')),
            String::from("git bisect run sh -c \"make test\""),
        ]
    );
}

#[test]
fn bisect_run__a_name_git_does_not_know_and_a_good_commit_not_before_the_bad_one_are_refused() {
    let context = bisecting(None, Target::Commit(commit('e')));
    let named = with_command("make test").with(GOOD, Answer::Text(String::from("v9")));
    let unknown = named.clone().with(GOOD_COMMIT, Answer::Commit(None));
    assert_eq!(refused(run(&context, &unknown)), "Git knows no commit named `v9`.");
    let after = named
        .clone()
        .with(GOOD_COMMIT, Answer::Commit(Some(commit('f'))))
        .with(GOOD_BEFORE, Answer::Flag(false));
    assert_eq!(
        refused(run(&context, &after)),
        "`v9` is not before `eeeeeee`: the good commit has to be an ancestor of the bad one."
    );
    let same = named.with(GOOD_COMMIT, Answer::Commit(Some(commit('e'))));
    assert!(refused(run(&context, &same)).starts_with("`v9` is not before"));
}

#[test]
fn bisect_run__changes_not_committed_refuse_it_and_an_untracked_file_does_not() {
    let modified_file = changed(waiting(), |state| state.working_tree.unstaged = vec![modified("a.txt")]);
    assert_eq!(
        refused(run(&modified_file, &with_command("make test"))),
        "Commit or stash your changes first: the test judges each commit as git checks it out."
    );
    let staged = changed(waiting(), |state| state.working_tree.staged = vec![modified("a.txt")]);
    assert!(matches!(run(&staged, &with_command("make test")), Outcome::Refuse(_)));
    let untracked = changed(waiting(), |state| {
        state.working_tree.untracked = vec![String::from("notes.txt")];
    });
    assert!(matches!(run(&untracked, &with_command("make test")), Outcome::Run(_)));
}

#[test]
fn bisect_run__without_both_marks_once_found_and_during_another_operation_it_is_refused() {
    let command = with_command("make test");
    let no_good = bisecting(Some(marked(Some('e'), &[], None)), Target::Head);
    assert_eq!(refused(run(&no_good, &command)), "Mark a good and a bad commit first.");
    let found = bisecting(Some(marked(Some('e'), &['1'], Some(1))), Target::Head);
    assert_eq!(
        refused(run(&found, &command)),
        "The bisect found the first bad commit already."
    );
    assert_eq!(
        refused(run(&bisecting(None, Target::Head), &command)),
        "No bisect is in progress."
    );
    let rebasing = changed(waiting(), |state| state.operation = Some(Operation::Rebase));
    assert_eq!(refused(run(&rebasing, &command)), "Finish or abort the rebase first.");
}

#[test]
fn bisect_run__a_task_is_the_test_without_a_question_in_a_folder_trusted_when_it_can_be_one() {
    let plan = plan(run(&on_task(shell_task("npm test"), Trust::Trusted), &Answers::new()));
    assert_eq!(plan.title.as_str(), "Bisect with `npm test`");
    assert_eq!(lines(&plan), ["git bisect run sh -c \"npm test\""]);
    assert_eq!(
        refused(run(
            &on_task(shell_task("npm test"), Trust::NotTrusted),
            &Answers::new()
        )),
        "Tasks run commands of the repository: trust this folder to run them."
    );
    let mut watch = shell_task("npm run watch");
    watch.background = Some(Background {
        begins_pattern: None,
        ends_pattern: None,
    });
    let said = refused(run(&on_task(watch, Trust::Trusted), &Answers::new()));
    assert!(
        said.ends_with("A background task never ends, so it cannot be a test."),
        "{said}"
    );
}
