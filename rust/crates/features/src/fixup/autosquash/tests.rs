use super::{UNPUSHED, autosquash};
use crate::testing::{commit as id, context, lines, modified, plan, state};
use model::Timestamp;
use model::commit::Commit;
use model::contract::{Answer, Answers, Danger, Outcome, Query, Target, Undo};
use model::state::RepositoryState;

/// A commit named by a letter, on top of another.
fn of_line(letter: char, parent: Option<char>, subject: &str) -> Commit {
    Commit {
        id: id(letter),
        parents: parent.map(id).into_iter().collect(),
        author_name: String::new(),
        author_email: String::new(),
        author_date: Timestamp(0),
        subject: subject.to_owned(),
    }
}

/// `fixup! Add a` on *Add b* on *Add a*, whose parent is pushed.
fn line() -> Vec<Commit> {
    vec![
        of_line('c', Some('b'), "fixup! Add a"),
        of_line('b', Some('a'), "Add b"),
        of_line('a', Some('e'), "Add a"),
    ]
}

/// The answers once the commits not pushed and the branches of the stack were read.
fn read(line: Vec<Commit>) -> Answers {
    crate::rebase::stack::no_stack(Answers::new().with(UNPUSHED, Answer::Commits(line)))
}

/// What it refuses with.
fn refused(state: RepositoryState, answers: &Answers) -> String {
    match autosquash(&context(state, Target::Head), answers) {
        Outcome::Refuse(refusal) => refusal.message.to_string(),
        other => panic!("refused: {other:?}"),
    }
}

#[test]
fn fixup_autosquash__rebases_from_the_parent_of_the_commit_the_fixup_is_for_and_asks_first() {
    let context = context(state(), Target::Commit(id('c')));
    assert_eq!(
        autosquash(&context, &Answers::new()),
        Outcome::Read(UNPUSHED, Query::UnpushedLine)
    );
    let plan = plan(autosquash(&context, &read(line())));
    assert_eq!(
        lines(&plan),
        [format!(
            "git -c sequence.editor=true rebase -i --autosquash --autostash {}^",
            id('a')
        )]
    );
    assert_eq!(plan.title.as_str(), "Squash the fixup into aaaaaaa");
    assert_eq!(
        plan.danger,
        Danger::Confirm(
            "This rewrites aaaaaaa and every commit after it. If a fixup does not fit there, the rebase stops with \
             conflicts."
                .into()
        )
    );
    assert_eq!(plan.undo, Undo::ByReflog);
}

#[test]
fn fixup_autosquash__counts_the_fixups_and_starts_at_the_oldest_commit_one_is_for() {
    let line = vec![
        of_line('d', Some('c'), "fixup! fixup! Add b"),
        of_line('c', Some('b'), &format!("fixup! {}", id('a').short())),
        of_line('b', Some('a'), "Add b"),
        of_line('a', Some('e'), "Add a"),
    ];
    let plan = plan(autosquash(&context(state(), Target::Head), &read(line)));
    assert_eq!(plan.title.as_str(), "Squash 2 fixups into their commits");
    assert!(lines(&plan)[0].ends_with(&format!("--autostash {}^", id('a'))));
}

#[test]
fn fixup_autosquash__on_the_first_commit_rebases_from_the_root() {
    let mut line = line();
    line[2].parents.clear();
    let plan = plan(autosquash(&context(state(), Target::Head), &read(line)));
    assert!(lines(&plan)[0].ends_with("--autostash --root"), "{:?}", lines(&plan));
}

#[test]
fn fixup_autosquash__a_fixup_of_a_pushed_commit_alone_is_refused() {
    let line = vec![
        of_line('c', Some('b'), "fixup! Add the readme"),
        of_line('b', Some('a'), "Add b"),
    ];
    assert_eq!(
        refused(state(), &read(line)),
        "No fixup commit has its commit among the commits not pushed."
    );
    assert_eq!(
        refused(state(), &read(Vec::new())),
        "No fixup commit has its commit among the commits not pushed."
    );
}

#[test]
fn fixup_autosquash__a_squash_commit_among_those_made_again_is_refused() {
    let mut line = line();
    line.insert(1, of_line('d', Some('b'), "squash! Add b"));
    assert_eq!(
        refused(state(), &read(line)),
        "A squash! or amend! commit is among them, which wants a message typed: use the interactive rebase."
    );
}

#[test]
fn fixup_autosquash__with_something_staged_says_it_comes_back_not_staged() {
    let mut state = state();
    state.working_tree.staged.push(modified("a.txt"));
    let plan = plan(autosquash(&context(state, Target::Head), &read(line())));
    let Danger::Confirm(warning) = plan.danger else {
        panic!("asked first")
    };
    assert!(
        warning
            .as_str()
            .ends_with("What is staged is set aside meanwhile and comes back not staged."),
        "{warning}"
    );
}

#[test]
fn fixup_autosquash__refuses_during_a_rebase_and_a_bisect() {
    let mut rebasing = state();
    rebasing.operation = Some(model::state::Operation::Rebase);
    assert_eq!(refused(rebasing, &Answers::new()), "Finish or abort the rebase first.");
    let mut bisecting = state();
    bisecting.bisect = Some(model::bisect::Bisect::default());
    assert_eq!(refused(bisecting, &Answers::new()), "End the bisect first.");
}
