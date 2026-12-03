use super::{ABSORB, CHECKED, STAGED, absorb};
use crate::testing::{commit as id, context, lines, modified, plan, question, state};
use model::Timestamp;
use model::commit::Commit;
use model::contract::{Answer, Answers, Danger, FeatureId, FollowUp, Outcome, Query, Step, Target, Undo, UndoRecord};
use model::fixup::{
    ChangeBlame, ChangeLines, LineChanges, StagedChange, StagedContent, StagedFile, StagedLines, WholeFile,
};
use model::state::RepositoryState;

/// A commit of the line, named by a letter.
fn of_line(letter: char, subject: &str) -> Commit {
    Commit {
        id: id(letter),
        parents: Vec::new(),
        author_name: String::new(),
        author_email: String::new(),
        author_date: Timestamp(0),
        subject: subject.to_owned(),
    }
}

/// A file with one line changed at a line, last changed by a commit.
fn file(path: &str, line: usize, by: char) -> StagedFile {
    StagedFile {
        path: path.to_owned(),
        content: StagedContent::Lines(LineChanges {
            head: format!("diff --git a/{path} b/{path}\n--- a/{path}\n+++ b/{path}\n").into_bytes(),
            changes: vec![StagedChange {
                place: ChangeLines {
                    old_start: line,
                    old_count: 1,
                    new_start: line,
                    new_count: 1,
                },
                lines: b"-old\n+new\n".to_vec(),
                blame: ChangeBlame {
                    removed: vec![id(by)],
                    before: None,
                    after: None,
                },
            }],
        }),
    }
}

/// What is staged over the line *Add b* (`b`), *Add a* (`c`), with `HEAD` at `b`.
fn staged(files: Vec<StagedFile>) -> StagedLines {
    StagedLines {
        head: Some(id('b')),
        tree: String::from("7ee7ee7"),
        line: vec![of_line('b', "Add b"), of_line('c', "Add a")],
        files,
    }
}

/// `a.txt` of *Add a* and `b.txt` of *Add b*, both staged.
fn two_files() -> StagedLines {
    staged(vec![file("a.txt", 2, 'c'), file("b.txt", 7, 'b')])
}

/// A repository with something staged.
fn with_staged() -> RepositoryState {
    let mut state = state();
    state.working_tree.staged.push(modified("a.txt"));
    state
}

/// The answers once what is staged was read.
fn read(staged: &StagedLines) -> Answers {
    Answers::new().with(STAGED, Answer::StagedLines(Box::new(staged.clone())))
}

/// The answers once the question was accepted and what is staged read again.
fn agreed(staged: &StagedLines, checked: &StagedLines) -> Answers {
    read(staged)
        .with(ABSORB, Answer::Confirmed)
        .with(CHECKED, Answer::StagedLines(Box::new(checked.clone())))
}

#[test]
fn fixup_absorb__asks_naming_both_commits_and_plans_a_fixup_for_each() {
    let context = context(with_staged(), Target::Head);
    assert_eq!(
        absorb(&context, &Answers::new()),
        Outcome::Read(STAGED, Query::StagedLines)
    );
    let asked = question(absorb(&context, &read(&two_files())));
    assert_eq!(asked.title.as_str(), "Absorb 2 of 2 staged changes into 2 commits?");
    let detail = asked.detail.unwrap().to_string();
    assert!(
        detail.contains("ccccccc Add a: a.txt line 2\nbbbbbbb Add b: b.txt line 7\n"),
        "{detail}"
    );
    assert!(detail.ends_with(&format!(
        "Runs:\ngit reset --quiet\ngit apply --cached --unidiff-zero --whitespace=nowarn -\ngit commit \
         --fixup={}\ngit apply --cached --unidiff-zero --whitespace=nowarn -\ngit commit --fixup={}\ngit reset --quiet \
         7ee7ee7 -- :/",
        id('c'),
        id('b')
    )));
    let accepted = read(&two_files()).with(ABSORB, Answer::Confirmed);
    assert_eq!(absorb(&context, &accepted), Outcome::Read(CHECKED, Query::StagedLines));
    let plan = plan(absorb(&context, &agreed(&two_files(), &two_files())));
    assert_eq!(
        lines(&plan),
        [
            String::from("git reset --quiet"),
            String::from("git apply --cached --unidiff-zero --whitespace=nowarn -"),
            format!("git commit --fixup={}", id('c')),
            String::from("git apply --cached --unidiff-zero --whitespace=nowarn -"),
            format!("git commit --fixup={}", id('b')),
        ]
    );
    let Some(Step::Git { input: Some(patch), .. }) = plan.steps.get(1) else {
        panic!("the patch of the first commit")
    };
    assert_eq!(
        String::from_utf8_lossy(patch),
        "diff --git a/a.txt b/a.txt\n--- a/a.txt\n+++ b/a.txt\n@@ -2,1 +2,1 @@\n-old\n+new\n"
    );
    let put_back = Step::git(
        context.repository.folder.clone(),
        ["reset", "--quiet", "7ee7ee7", "--", ":/"],
    );
    assert_eq!(plan.after.first(), Some(&FollowUp::Cleanup(put_back)));
}

#[test]
fn fixup_absorb__says_what_stays_staged_and_why() {
    let mut files = two_files().files;
    files.push(file("c.txt", 4, 'e'));
    files.push(StagedFile {
        path: String::from("logo.png"),
        content: StagedContent::Whole(WholeFile::Binary),
    });
    let staged = staged(files);
    let context = context(with_staged(), Target::Head);
    let asked = question(absorb(&context, &read(&staged)));
    assert_eq!(asked.title.as_str(), "Absorb 2 of 4 staged changes into 2 commits?");
    let detail = asked.detail.unwrap().to_string();
    assert!(
        detail.contains(
            "Stay staged:\nc.txt line 4: its lines are of a commit that is pushed, or before a merge\nlogo.png: a \
             binary file\n"
        ),
        "{detail}"
    );
    let plan = plan(absorb(&context, &agreed(&staged, &staged)));
    assert!(plan.after.contains(&FollowUp::Say(
        "Absorbed 2 changes into 2 fixup commits. 2 stay staged.".into()
    )));
    assert!(plan.after.contains(&FollowUp::Offer(
        FeatureId("fixup.autosquash"),
        "Squash the fixups in".into()
    )));
    assert_eq!(
        plan.on_failure,
        [FollowUp::Say("What was not absorbed is staged as it was.".into())]
    );
}

#[test]
fn fixup_absorb__one_change_of_one_names_its_commit_in_the_title() {
    let staged = staged(vec![file("a.txt", 2, 'c')]);
    let asked = question(absorb(&context(with_staged(), Target::Head), &read(&staged)));
    assert_eq!(asked.title.as_str(), "Absorb the staged change into ccccccc?");
}

#[test]
fn fixup_absorb__undo_is_the_entry_of_the_journal_with_where_head_was() {
    let plan = plan(absorb(
        &context(with_staged(), Target::Head),
        &agreed(&two_files(), &two_files()),
    ));
    assert_eq!(plan.undo, Undo::Journal(UndoRecord::Absorbed { head_before: id('b') }));
    assert_eq!(plan.title.as_str(), "Absorb 2 of 2 staged changes into 2 commits");
}

#[test]
fn fixup_absorb__refuses_when_what_is_staged_changed_after_the_question() {
    let mut changed = two_files();
    changed.tree = String::from("0ther");
    let Outcome::Refuse(refusal) = absorb(&context(with_staged(), Target::Head), &agreed(&two_files(), &changed))
    else {
        panic!("refused")
    };
    assert_eq!(
        refusal.message.as_str(),
        "The staged changes are no longer what was shown. Try again."
    );
}

#[test]
fn fixup_absorb__refuses_with_nothing_staged_during_a_merge_and_a_bisect() {
    let refused = |state: RepositoryState| match absorb(&context(state, Target::Head), &Answers::new()) {
        Outcome::Refuse(refusal) => refusal.message.to_string(),
        other => panic!("refused: {other:?}"),
    };
    assert_eq!(refused(state()), "Stage the changes to absorb first.");
    let mut merging = with_staged();
    merging.operation = Some(model::state::Operation::Merge);
    assert_eq!(refused(merging), "Finish or abort the merge first.");
    let mut bisecting = with_staged();
    bisecting.bisect = Some(model::bisect::Bisect::default());
    assert_eq!(refused(bisecting), "End the bisect first.");
    let mut conflicted = with_staged();
    conflicted.working_tree.conflicted.push(model::state::ConflictedFile {
        path: String::from("c.txt"),
        kind: model::state::ConflictKind::BothModified,
    });
    assert_eq!(refused(conflicted), "Resolve the conflicts first.");
    let mut unborn = with_staged();
    unborn.head.commit = None;
    assert_eq!(refused(unborn), "There is no commit to absorb into yet.");
}

#[test]
fn fixup_absorb__refuses_when_every_change_is_of_a_pushed_commit_and_says_why() {
    let staged = staged(vec![file("a.txt", 2, 'e'), file("b.txt", 7, 'f')]);
    let Outcome::Refuse(refusal) = absorb(&context(with_staged(), Target::Head), &read(&staged)) else {
        panic!("refused")
    };
    assert_eq!(
        refusal.message.as_str(),
        "No staged change has one commit not pushed that last changed its lines. Its lines are of a commit that is \
         pushed, or before a merge."
    );
}

#[test]
fn fixup_absorb__the_question_is_the_confirmation() {
    let plan = plan(absorb(
        &context(with_staged(), Target::Head),
        &agreed(&two_files(), &two_files()),
    ));
    assert_eq!(plan.danger, Danger::Agreed);
    assert!(!engine_confirms(&plan));
}

/// Whether the engine would show the plan again with `commandPreview` set to `all`: an agreed plan never is.
fn engine_confirms(plan: &model::contract::Plan) -> bool {
    !matches!(plan.danger, Danger::Agreed | Danger::None)
}
