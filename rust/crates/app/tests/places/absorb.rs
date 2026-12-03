//! Staged changes absorbed into the commits not pushed that last changed their lines, the fixups squashed in, and one
//! Undo of each (`fixup.absorb`, `fixup.autosquash`, `undo.last`), run as the window runs them on throwaway
//! repositories.

use app::store::{Message, State};
use model::contract::{Answer, FeatureId, Target};
use testkit::{Remote, Repository};
use views::Intent;
use views::feature::FeatureIntent;

use super::showing;
use super::support::OperationsDriver;

/// What `a.txt` holds once *Add a* and *Change a* are made.
const A_COMMITTED: &str = "one\ntwo\nthree\nfour\nfive\nsix\nseven\neight\nnine\nten\n";

/// *Add the readme*, pushed, then *Add a*, *Add b* and *Change a*, which changes line 9 of `a.txt`, none pushed.
pub(super) fn three_ahead() -> Repository {
    let mut repository = Repository::new();
    let _ = repository.commit("Add the readme", &[("README.md", "Gitardo\nA Git client\n")]);
    let _remote = Remote::new(&repository);
    let added = A_COMMITTED.replace("nine", "9");
    let _ = repository.commit("Add a", &[("a.txt", added.as_str())]);
    let _ = repository.commit("Add b", &[("b.txt", "one\ntwo\n")]);
    let _ = repository.commit("Change a", &[("a.txt", A_COMMITTED)]);
    repository
}

/// Writes a file of the working tree.
pub(super) fn write(repository: &Repository, name: &str, content: &str) {
    std::fs::write(repository.path().join(name), content).unwrap();
}

/// Writes files and stages them.
pub(super) fn stage(repository: &Repository, files: &[(&str, &str)]) {
    for (name, content) in files {
        write(repository, name, content);
        let _ = repository.git(&["add", "--", name]);
    }
}

/// Line 2 of `a.txt`, of *Add a*, line 9, of *Change a*, and line 1 of `b.txt`, of *Add b*, changed and staged.
fn stage_three_changes(repository: &Repository) {
    let a = A_COMMITTED.replace("two", "2").replace("nine", "NINE");
    stage(repository, &[("a.txt", a.as_str()), ("b.txt", "1\ntwo\n")]);
}

/// The subjects of the commits, newest first.
pub(super) fn subjects(repository: &Repository) -> Vec<String> {
    repository
        .git(&["log", "--format=%s"])
        .lines()
        .map(str::to_owned)
        .collect()
}

/// Runs an operation as a click on its entry does, accepting its questions and its plan, until it ended. `asked` is
/// called when it first asks, before the answer is given.
pub(super) fn run_until_ended(
    (driver, state): (&OperationsDriver, &mut State),
    feature: &'static str,
    asked: impl FnOnce(&model::contract::Question),
) -> Message {
    let run = FeatureIntent::Run(FeatureId(feature), Target::Head);
    driver.intent(state, Intent::Feature(run));
    let mut asked = Some(asked);
    loop {
        match driver.next(state) {
            Message::FeatureAsks(question) => {
                if let Some(asked) = asked.take() {
                    asked(&question);
                }
                let answer = FeatureIntent::Answer(Some(Answer::Confirmed));
                driver.intent(state, Intent::Feature(answer));
            }
            Message::FeatureConfirms(_) => driver.intent(state, Intent::Feature(FeatureIntent::Confirm(true))),
            ended @ Message::FeatureEnded { .. } => return ended,
            _ => {}
        }
    }
}

/// The diff a commit makes, without its head.
fn changes_of(repository: &Repository, revision: &str) -> String {
    repository.git(&["show", "--format=", "--unified=0", revision])
}

#[test]
fn fixup_absorb__leaves_a_fixup_commit_for_each_commit_with_its_change_alone() {
    let repository = three_ahead();
    stage_three_changes(&repository);
    let on_disk = std::fs::read_to_string(repository.path().join("a.txt")).unwrap();
    let mut state = showing(repository.path().to_path_buf());
    let driver = OperationsDriver::new();
    let mut title = String::new();
    let _ended = run_until_ended((&driver, &mut state), "fixup.absorb", |question| {
        title = question.title.to_string();
    });
    assert_eq!(title, "Absorb 3 of 3 staged changes into 3 commits?");
    assert_eq!(
        subjects(&repository)[..4],
        ["fixup! Change a", "fixup! Add b", "fixup! Add a", "Change a"]
    );
    let of_add_a = changes_of(&repository, "HEAD~2");
    assert!(
        of_add_a.contains("-two\n+2\n") && !of_add_a.contains("NINE"),
        "{of_add_a}"
    );
    let of_change_a = changes_of(&repository, "HEAD");
    assert!(
        of_change_a.contains("-nine\n+NINE\n") && !of_change_a.contains("+2\n"),
        "{of_change_a}"
    );
    assert!(changes_of(&repository, "HEAD~1").contains("b.txt"));
    assert_eq!(repository.git(&["status", "--porcelain"]), "");
    assert_eq!(
        std::fs::read_to_string(repository.path().join("a.txt")).unwrap(),
        on_disk
    );
}

#[test]
fn fixup_absorb__a_change_of_a_pushed_line_stays_staged() {
    let repository = three_ahead();
    stage_three_changes(&repository);
    stage(
        &repository,
        &[("README.md", "Gitardo\nA client for Git\n"), ("new.txt", "new\n")],
    );
    let mut state = showing(repository.path().to_path_buf());
    let driver = OperationsDriver::new();
    let mut detail = String::new();
    let _ended = run_until_ended((&driver, &mut state), "fixup.absorb", |question| {
        detail = question.detail.as_ref().map(ToString::to_string).unwrap_or_default();
    });
    assert!(
        detail.contains(
            "Stay staged:\nREADME.md line 2: its lines are of a commit that is pushed, or before a merge\nnew.txt: a \
             new file\n"
        ),
        "{detail}"
    );
    assert_eq!(repository.git(&["status", "--porcelain"]), "M  README.md\nA  new.txt\n");
    assert_eq!(
        repository.git(&["rev-list", "--count", "origin/main..HEAD"]).trim(),
        "6"
    );
}

#[test]
fn fixup_absorb__a_file_changed_again_after_it_was_staged_keeps_both() {
    let repository = three_ahead();
    stage(&repository, &[("b.txt", "1\ntwo\n")]);
    write(&repository, "b.txt", "1\ntwo\nthree, not staged\n");
    let mut state = showing(repository.path().to_path_buf());
    let driver = OperationsDriver::new();
    let _ended = run_until_ended((&driver, &mut state), "fixup.absorb", |_| {});
    assert_eq!(subjects(&repository)[0], "fixup! Add b");
    assert_eq!(repository.git(&["show", "HEAD:b.txt"]), "1\ntwo\n");
    assert_eq!(repository.git(&["status", "--porcelain"]), " M b.txt\n");
    assert_eq!(
        std::fs::read_to_string(repository.path().join("b.txt")).unwrap(),
        "1\ntwo\nthree, not staged\n"
    );
}

#[test]
fn fixup_absorb__when_a_commit_fails_what_was_not_absorbed_is_staged_as_it_was() {
    let repository = three_ahead();
    stage_three_changes(&repository);
    stage(&repository, &[("new.txt", "new\n")]);
    // A hook that lets one commit through and refuses the ones after it.
    let hook = repository.path().join(".git/hooks/pre-commit");
    std::fs::create_dir_all(hook.parent().unwrap()).unwrap();
    std::fs::write(
        &hook,
        "#!/bin/sh\nif [ -f .git/committed-once ]; then echo refused by the hook >&2; exit 1; fi\ntouch \
         .git/committed-once\n",
    )
    .unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&hook, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    let mut state = showing(repository.path().to_path_buf());
    let driver = OperationsDriver::new();
    let _ended = run_until_ended((&driver, &mut state), "fixup.absorb", |_| {});
    assert_eq!(subjects(&repository)[..2], ["fixup! Add a", "Change a"]);
    assert_eq!(
        repository.git(&["status", "--porcelain"]),
        "M  a.txt\nM  b.txt\nA  new.txt\n"
    );
    let staged = repository.git(&["diff", "--cached", "--unified=0"]);
    assert!(staged.contains("+NINE\n") && staged.contains("+1\n"), "{staged}");
    assert!(
        !staged.contains("+2\n"),
        "the first change is in its fixup commit: {staged}"
    );
}

#[test]
fn fixup_absorb__undo_stages_everything_again_with_no_fixup_commit() {
    let repository = three_ahead();
    stage_three_changes(&repository);
    let before = repository.git(&["rev-parse", "HEAD"]);
    let staged_before = repository.git(&["diff", "--cached"]);
    let mut state = showing(repository.path().to_path_buf());
    let driver = OperationsDriver::new();
    let _ended = run_until_ended((&driver, &mut state), "fixup.absorb", |_| {});
    assert_eq!(repository.git(&["diff", "--cached"]), "");
    let ended = run_until_ended((&driver, &mut state), "undo.last", |_| {});
    let Message::FeatureEnded { log, .. } = ended else {
        panic!("the undo ended")
    };
    let soft = format!("git reset --soft {}", before.trim());
    assert!(log.iter().any(|entry| entry.line.contains(&soft)), "{log:?}");
    assert_eq!(repository.git(&["rev-parse", "HEAD"]), before);
    assert_eq!(repository.git(&["diff", "--cached"]), staged_before);
    assert_eq!(repository.git(&["status", "--porcelain"]), "M  a.txt\nM  b.txt\n");
}

#[test]
fn fixup_absorb__when_the_index_changed_after_the_question_nothing_runs() {
    let repository = three_ahead();
    stage_three_changes(&repository);
    let before = repository.git(&["rev-parse", "HEAD"]);
    let mut state = showing(repository.path().to_path_buf());
    let driver = OperationsDriver::new();
    let _ended = run_until_ended((&driver, &mut state), "fixup.absorb", |_| {
        stage(&repository, &[("later.txt", "later\n")]);
    });
    assert_eq!(repository.git(&["rev-parse", "HEAD"]), before);
    assert_eq!(
        repository.git(&["status", "--porcelain"]),
        "M  a.txt\nM  b.txt\nA  later.txt\n"
    );
}

#[test]
fn fixup_autosquash__after_an_absorb_leaves_the_commits_with_their_fixes_and_no_fixup_commit() {
    let repository = three_ahead();
    stage_three_changes(&repository);
    let staged = repository.git(&["show", ":a.txt"]);
    let mut state = showing(repository.path().to_path_buf());
    let driver = OperationsDriver::new();
    let _absorbed = run_until_ended((&driver, &mut state), "fixup.absorb", |_| {});
    let _squashed = run_until_ended((&driver, &mut state), "fixup.autosquash", |_| {});
    assert_eq!(subjects(&repository), ["Change a", "Add b", "Add a", "Add the readme"]);
    assert_eq!(repository.git(&["show", "HEAD:a.txt"]), staged);
    let added = repository.git(&["show", "HEAD~2:a.txt"]);
    assert!(added.contains("\n2\n") && added.contains("\n9\n"), "{added}");
    assert_eq!(repository.git(&["show", "HEAD~1:b.txt"]), "1\ntwo\n");
    assert_eq!(repository.git(&["status", "--porcelain"]), "");
}

#[test]
fn fixup_autosquash__what_stayed_staged_comes_back_not_staged_and_undo_brings_the_fixups_back() {
    let repository = three_ahead();
    stage_three_changes(&repository);
    stage(&repository, &[("README.md", "Gitardo\nA client for Git\n")]);
    let mut state = showing(repository.path().to_path_buf());
    let driver = OperationsDriver::new();
    let _absorbed = run_until_ended((&driver, &mut state), "fixup.absorb", |_| {});
    let with_fixups = repository.git(&["rev-parse", "HEAD"]);
    let _squashed = run_until_ended((&driver, &mut state), "fixup.autosquash", |_| {});
    assert_eq!(subjects(&repository).len(), 4);
    assert_eq!(repository.git(&["status", "--porcelain"]), " M README.md\n");
    let _undone = run_until_ended((&driver, &mut state), "undo.last", |_| {});
    assert_eq!(repository.git(&["rev-parse", "HEAD"]), with_fixups);
    assert_eq!(subjects(&repository)[0], "fixup! Change a");
}

#[test]
fn fixup_autosquash__squashes_a_fixup_made_in_a_terminal_and_leaves_one_of_a_pushed_commit() {
    let repository = three_ahead();
    stage(&repository, &[("b.txt", "1\ntwo\n")]);
    let _fixup = repository.git(&["commit", "--quiet", "--fixup=HEAD~1"]);
    stage(&repository, &[("README.md", "Gitardo\nA client for Git\n")]);
    let _of_pushed = repository.git(&["commit", "--quiet", "--fixup=HEAD~4"]);
    let mut state = showing(repository.path().to_path_buf());
    let driver = OperationsDriver::new();
    let _squashed = run_until_ended((&driver, &mut state), "fixup.autosquash", |_| {});
    assert_eq!(
        subjects(&repository),
        ["fixup! Add the readme", "Change a", "Add b", "Add a", "Add the readme"]
    );
    assert_eq!(repository.git(&["show", "HEAD~2:b.txt"]), "1\ntwo\n");
    assert_eq!(
        repository.git(&["rev-parse", "HEAD~4"]),
        repository.git(&["rev-parse", "origin/main"])
    );
}
