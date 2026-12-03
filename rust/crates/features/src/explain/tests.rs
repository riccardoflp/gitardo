//! `explain.changes` and `explain.release-notes` as tables of contexts and answers.

use model::Timestamp;
use model::ai::AiProvider;
use model::compare::{CompareMode, CompareSide, ComparisonPart, ComparisonTarget, Side};
use model::contract::{Answer, Answers, Context, FeatureId, FollowUp, Outcome, QuestionKind, Target, Text};
use model::explain::{CommitRange, ExplainKind, ExplainTarget, Subject};
use model::state::{RemoteBranch, RepositoryState};

use super::{SINCE, changes, release_notes};
use crate::testing::{branch, commit, context, plan, question, state};

/// A repository on `feature`, with `fix`, `main` and `origin/main` beside it.
fn repository() -> RepositoryState {
    let mut state = state();
    state.branches = vec![
        branch("feature", '2', true),
        branch("fix", '3', false),
        branch("main", '1', false),
    ];
    state.head.branch = Some(String::from("refs/heads/feature"));
    state.head.commit = Some(commit('2'));
    state.remote_branches = vec![RemoteBranch {
        name: String::from("origin/main"),
        remote: String::from("origin"),
        commit: commit('1'),
        date: Timestamp(0),
    }];
    state
}

/// The context of a feature invoked on a target, with an AI provider set up.
fn with_provider(state: RepositoryState, target: Target) -> Context {
    let mut context = context(state, target);
    context.settings.ai.provider = Some(AiProvider::Anthropic);
    context
}

/// What the plan of an outcome opens the page on.
fn opened(outcome: Outcome) -> ExplainTarget {
    let plan = plan(outcome);
    assert!(plan.steps.is_empty(), "it changes nothing");
    match plan.after.as_slice() {
        [FollowUp::Explain(target)] => (**target).clone(),
        other => panic!("opens the page: {other:?}"),
    }
}

/// What an outcome refuses with.
fn refused(outcome: Outcome) -> (String, Option<(FeatureId, Text)>) {
    match outcome {
        Outcome::Refuse(refusal) => (refusal.message.to_string(), refusal.offer),
        other => panic!("refuses: {other:?}"),
    }
}

/// The answers with the branch a branch left chosen.
fn since(reference: &str) -> Answers {
    Answers::new().with(SINCE, Answer::Choice(reference.to_owned()))
}

/// A side of a comparison at a commit.
fn side(name: &str, digit: char) -> CompareSide {
    CompareSide {
        name: name.to_owned(),
        side: Side::Commit(commit(digit)),
        is_followed: true,
        is_gone: false,
    }
}

/// A comparison of `main` and `feature`.
fn comparison(mode: CompareMode, path: Option<&str>) -> ComparisonTarget {
    ComparisonTarget {
        first: side("main", '1'),
        second: side("feature", '2'),
        mode,
        path: path.map(str::to_owned),
        merge_base: None,
        part: ComparisonPart::Whole,
    }
}

#[test]
fn explain_changes__on_a_commit_it_runs_with_no_step_and_opens_the_page_on_it_alone() {
    let id = model::CommitId::parse(&format!("3f2a1c9{}", "0".repeat(33))).unwrap();
    let target = opened(changes(
        &with_provider(repository(), Target::Commit(id.clone())),
        &Answers::new(),
    ));
    assert_eq!(
        target,
        ExplainTarget {
            title: String::from("Commit 3f2a1c9"),
            kind: ExplainKind::Changes,
            subject: Subject::Commits(vec![id]),
        }
    );
}

#[test]
fn explain_changes__on_three_commits_selected_the_page_has_the_three_newest_first() {
    let selected = vec![commit('3'), commit('2'), commit('1')];
    let target = opened(changes(
        &with_provider(repository(), Target::Commits(selected.clone())),
        &Answers::new(),
    ));
    assert_eq!(target.title, "3 commits");
    assert_eq!(target.subject, Subject::Commits(selected));
}

#[test]
fn explain_changes__on_a_branch_it_asks_where_it_started_with_main_as_the_default_and_opens_the_range() {
    let context = with_provider(repository(), Target::Branch(String::from("feature")));
    let asked = question(changes(&context, &Answers::new()));
    assert_eq!(asked.key, SINCE);
    assert_eq!(asked.title.as_str(), "Where feature started");
    assert_eq!(
        asked.detail.as_ref().map(Text::as_str),
        Some("Its commits since it left the branch chosen are sent to the AI provider, with their diff.")
    );
    let QuestionKind::Search { choices } = &asked.kind else {
        panic!("a search: {:?}", asked.kind);
    };
    let offered: Vec<(&str, &str)> = choices
        .iter()
        .map(|choice| (choice.identifier.as_str(), choice.label.as_str()))
        .collect();
    assert_eq!(
        offered,
        [
            ("refs/heads/fix", "fix"),
            ("refs/heads/main", "main"),
            ("refs/remotes/origin/main", "origin/main")
        ]
    );
    assert_eq!(asked.default, Some(Answer::Choice(String::from("refs/heads/main"))));
    let target = opened(changes(&context, &since("refs/heads/main")));
    assert_eq!(target.title, "feature since main");
    assert_eq!(
        target.subject,
        Subject::Range(CommitRange {
            from: commit('1'),
            to: commit('2'),
            mode: CompareMode::SinceDiverged,
            path: None,
        })
    );
}

#[test]
fn explain_changes__without_main_or_master_the_default_is_the_branch_checked_out_then_a_remote_main() {
    let mut state = repository();
    state.branches.retain(|branch| branch.name != "main");
    let on_fix = with_provider(state.clone(), Target::Branch(String::from("fix")));
    let asked = question(changes(&on_fix, &Answers::new()));
    assert_eq!(
        asked.default,
        Some(Answer::Choice(String::from("refs/remotes/origin/main"))),
        "a remote main comes before the branch checked out"
    );
    state.remote_branches.clear();
    let on_fix = with_provider(state.clone(), Target::Branch(String::from("fix")));
    let asked = question(changes(&on_fix, &Answers::new()));
    assert_eq!(asked.default, Some(Answer::Choice(String::from("refs/heads/feature"))));
    let QuestionKind::Search { choices } = &asked.kind else {
        panic!("a search: {:?}", asked.kind);
    };
    assert!(choices.iter().all(|choice| choice.identifier != "refs/heads/fix"));
    // The branch checked out, explained from the toolbar, is not offered to itself and has no default left but `fix`.
    let on_head = with_provider(state, Target::Head);
    let asked = question(changes(&on_head, &Answers::new()));
    assert_eq!(asked.title.as_str(), "Where feature started");
    assert_eq!(asked.default, None);
}

#[test]
fn explain_changes__on_the_only_branch_it_refuses_and_opens_nothing() {
    let mut state = repository();
    state.branches.retain(|branch| branch.name == "feature");
    state.remote_branches.clear();
    let (message, offer) = refused(changes(
        &with_provider(state, Target::Branch(String::from("feature"))),
        &Answers::new(),
    ));
    assert_eq!(
        message,
        "feature is the only branch: select the commits to explain in the timeline."
    );
    assert_eq!(offer, None);
    let mut same = repository();
    same.branches.push(branch("twin", '2', false));
    let (message, _) = refused(changes(
        &with_provider(same, Target::Branch(String::from("feature"))),
        &since("refs/heads/twin"),
    ));
    assert_eq!(message, "feature and twin are at the same commit.");
}

#[test]
fn explain_changes__a_comparison_of_everything_narrowed_to_a_path_says_so_in_its_title() {
    let everything = Target::Comparison(Box::new(comparison(CompareMode::Everything, Some("src"))));
    let target = opened(changes(&with_provider(repository(), everything), &Answers::new()));
    assert_eq!(target.title, "feature against main, in src");
    assert_eq!(
        target.subject,
        Subject::Range(CommitRange {
            from: commit('1'),
            to: commit('2'),
            mode: CompareMode::Everything,
            path: Some(String::from("src")),
        })
    );
    let since = Target::Comparison(Box::new(comparison(CompareMode::SinceDiverged, None)));
    let target = opened(changes(&with_provider(repository(), since), &Answers::new()));
    assert_eq!(target.title, "feature since main");
}

#[test]
fn explain_changes__a_comparison_with_the_working_tree_is_refused() {
    let mut with_working_tree = comparison(CompareMode::Everything, None);
    with_working_tree.second = CompareSide::working_tree();
    let target = Target::Comparison(Box::new(with_working_tree));
    let (message, _) = refused(changes(&with_provider(repository(), target), &Answers::new()));
    assert_eq!(
        message,
        "Choose two commits, branches or tags: the changes not committed are not explained."
    );
    let mut detached = repository();
    detached.head.branch = None;
    let (message, _) = refused(changes(&with_provider(detached, Target::Head), &Answers::new()));
    assert_eq!(message, "Choose a commit, a branch or a comparison to explain.");
}

#[test]
fn explain_changes__with_no_provider_it_refuses_and_offers_the_settings_but_not_under_a_host_with_models() {
    let mut context = context(repository(), Target::Commit(commit('2')));
    let (message, offer) = refused(changes(&context, &Answers::new()));
    assert_eq!(message, "No AI provider is set up.");
    assert_eq!(offer, Some((FeatureId("settings.edit"), Text::from("Open settings"))));
    context.settings.uses_host_models = true;
    assert_eq!(opened(changes(&context, &Answers::new())).title, "Commit 2222222");
}

#[test]
fn explain_release_notes__on_three_commits_selected_the_page_is_asked_for_release_notes() {
    let selected = vec![commit('3'), commit('2'), commit('1')];
    let outcome = release_notes(
        &with_provider(repository(), Target::Commits(selected.clone())),
        &Answers::new(),
    );
    let title = plan(outcome.clone()).title.to_string();
    assert_eq!(title, "Draft the release notes of 3 commits with AI");
    assert_eq!(
        opened(outcome),
        ExplainTarget {
            title: String::from("3 commits"),
            kind: ExplainKind::ReleaseNotes,
            subject: Subject::Commits(selected),
        }
    );
}

#[test]
fn explain_release_notes__on_a_branch_it_asks_where_it_started_as_explaining_does() {
    let context = with_provider(repository(), Target::Branch(String::from("feature")));
    let asked = question(release_notes(&context, &Answers::new()));
    assert_eq!(asked, question(changes(&context, &Answers::new())));
    let target = opened(release_notes(&context, &since("refs/heads/main")));
    assert_eq!(
        (target.title.as_str(), target.kind),
        ("feature since main", ExplainKind::ReleaseNotes)
    );
}

#[test]
fn explain_release_notes__on_one_commit_it_refuses() {
    for target in [Target::Commit(commit('2')), Target::Commits(vec![commit('2')])] {
        let (message, _) = refused(release_notes(&with_provider(repository(), target), &Answers::new()));
        assert_eq!(
            message,
            "Select more than one commit, or choose a branch, to draft release notes."
        );
    }
}
