//! Explain with AI (decision D99): the operations that open the page where the AI provider says what a commit, the
//! commits selected, a branch since it left another or a comparison does, or drafts their release notes
//! (`docs/features/22-explain-with-ai.md`). They read nothing and send nothing: the page does.

mod changes;
mod release_notes;

pub use changes::changes;
pub use release_notes::release_notes;

use model::CommitId;
use model::compare::{CompareMode, ComparisonTarget, Side};
use model::contract::{
    Answer, AnswerKey, Answers, Choice, Context, Danger, FeatureId, FollowUp, Outcome, Plan, Question, QuestionKind,
    Refusal, Target, Text, Undo,
};
use model::explain::{CommitRange, ExplainKind, ExplainTarget, Subject};

/// The key of the branch a branch is explained since it left: its full name, `refs/heads/main`.
pub const SINCE: AnswerKey = AnswerKey("explain.since");

/// What is said with nothing to explain chosen.
const CHOOSE: &str = "Choose a commit, a branch or a comparison to explain.";

/// What is said of a comparison with the working tree.
const NOT_COMMITTED: &str = "Choose two commits, branches or tags: the changes not committed are not explained.";

/// What is said of release notes of one commit.
const MORE_THAN_ONE: &str = "Select more than one commit, or choose a branch, to draft release notes.";

/// The names a branch every other starts from usually has, the likeliest first.
const USUAL_NAMES: [&str; 2] = ["main", "master"];

/// A branch another may have started from: its full name, the name people read, and its commit.
struct Start<'a> {
    /// Its full name: `refs/heads/main`, `refs/remotes/origin/main`.
    reference: String,
    /// Its short name: `main`, `origin/main`.
    name: &'a str,
    /// Its commit.
    commit: &'a CommitId,
}

/// The plan with no step that opens the page of an explanation on what the feature was invoked on, asked for what
/// `kind` says; or the question of where a branch started; or why nothing is explained.
fn explained(context: &Context, answers: &Answers, kind: ExplainKind) -> Outcome {
    if context.settings.ai.provider.is_none() && !context.settings.uses_host_models {
        return Outcome::Refuse(Refusal {
            message: Text::from("No AI provider is set up."),
            offer: Some((FeatureId("settings.edit"), Text::from("Open settings"))),
        });
    }
    let (title, subject) = match subject(context, answers) {
        Ok(found) => found,
        Err(outcome) => return *outcome,
    };
    if kind == ExplainKind::ReleaseNotes && subject.is_one_commit() {
        return refuse(MORE_THAN_ONE);
    }
    let plan_title = match kind {
        ExplainKind::Changes => format!("Explain {title} with AI"),
        ExplainKind::ReleaseNotes => format!("Draft the release notes of {title} with AI"),
    };
    Outcome::Run(Plan {
        title: Text::from(plan_title),
        steps: Vec::new(),
        danger: Danger::None,
        undo: Undo::Impossible(Text::from("An explanation changes nothing to undo.")),
        after: vec![FollowUp::Explain(Box::new(ExplainTarget { title, kind, subject }))],
        on_failure: Vec::new(),
    })
}

/// What is explained, with its title: the commit or the commits of the target, a branch since it left the one chosen,
/// or the two sides of a comparison.
fn subject(context: &Context, answers: &Answers) -> Result<(String, Subject), Box<Outcome>> {
    let repository = &context.repository;
    match &context.target {
        Target::Commit(commit) => Ok(one_commit(commit)),
        Target::Commits(commits) => match commits.as_slice() {
            [] => Err(Box::new(refuse(CHOOSE))),
            [commit] => Ok(one_commit(commit)),
            several => Ok((format!("{} commits", several.len()), Subject::Commits(several.to_vec()))),
        },
        Target::Branch(name) => {
            let branch = repository.branches.iter().find(|branch| &branch.name == name);
            let Some(branch) = branch else {
                return Err(Box::new(refuse(&format!("{name} is not a local branch."))));
            };
            since(context, answers, (&format!("refs/heads/{name}"), name, &branch.commit))
        }
        Target::RemoteBranch(name) => {
            let branch = repository.remote_branches.iter().find(|branch| &branch.name == name);
            let Some(branch) = branch else {
                return Err(Box::new(refuse(&format!("{name} is not a remote branch."))));
            };
            since(
                context,
                answers,
                (&format!("refs/remotes/{name}"), name, &branch.commit),
            )
        }
        Target::Head => match (repository.checked_out_branch(), &repository.head.commit) {
            (Some(name), Some(commit)) => since(context, answers, (&format!("refs/heads/{name}"), name, commit)),
            _ => Err(Box::new(refuse(CHOOSE))),
        },
        Target::Comparison(comparison) => of_comparison(comparison),
        // Nothing else has commits to explain.
        _ => Err(Box::new(refuse(CHOOSE))),
    }
}

/// One commit, titled by its short hash.
fn one_commit(commit: &CommitId) -> (String, Subject) {
    (
        format!("Commit {}", commit.short()),
        Subject::Commits(vec![commit.clone()]),
    )
}

/// A branch, by its full name, its short name and its commit, since it left the branch chosen, which is asked first.
fn since(
    context: &Context,
    answers: &Answers,
    (reference, name, commit): (&str, &str, &CommitId),
) -> Result<(String, Subject), Box<Outcome>> {
    let starts = starts(context, reference);
    if starts.is_empty() {
        return Err(Box::new(refuse(&format!(
            "{name} is the only branch: select the commits to explain in the timeline."
        ))));
    }
    let Some(chosen) = answers.choice(SINCE) else {
        return Err(Box::new(Outcome::Ask(since_question(context, name, &starts))));
    };
    let Some(start) = starts.iter().find(|start| start.reference == chosen) else {
        return Err(Box::new(refuse(&format!(
            "\"{chosen}\" is not a branch of this repository."
        ))));
    };
    if start.commit == commit {
        return Err(Box::new(refuse(&format!(
            "{name} and {} are at the same commit.",
            start.name
        ))));
    }
    Ok((
        format!("{name} since {}", start.name),
        Subject::Range(CommitRange {
            from: start.commit.clone(),
            to: commit.clone(),
            mode: CompareMode::SinceDiverged,
            path: None,
        }),
    ))
}

/// The branches a branch may have started from: the other local branches, then the remote branches.
fn starts<'a>(context: &'a Context, explained: &str) -> Vec<Start<'a>> {
    let repository = &context.repository;
    let local = repository.branches.iter().map(|branch| Start {
        reference: format!("refs/heads/{}", branch.name),
        name: &branch.name,
        commit: &branch.commit,
    });
    let remote = repository.remote_branches.iter().map(|branch| Start {
        reference: format!("refs/remotes/{}", branch.name),
        name: &branch.name,
        commit: &branch.commit,
    });
    local
        .chain(remote)
        .filter(|start| start.reference != explained)
        .collect()
}

/// **Where `<branch>` started**: the branches it may have left, found by typing, with the one every other usually
/// starts from as the default.
fn since_question(context: &Context, name: &str, starts: &[Start<'_>]) -> Question {
    Question {
        key: SINCE,
        kind: QuestionKind::Search {
            choices: starts
                .iter()
                .map(|start| Choice {
                    identifier: start.reference.clone(),
                    label: Text::from(start.name),
                    description: None,
                })
                .collect(),
        },
        title: Text::from(format!("Where {name} started")),
        detail: Some(Text::from(
            "Its commits since it left the branch chosen are sent to the AI provider, with their diff.",
        )),
        default: default_start(context, starts).map(Answer::Choice),
    }
}

/// The branch offered first: the local `main`, the local `master`, a remote branch `main`, a remote branch `master`,
/// then the branch checked out.
fn default_start(context: &Context, starts: &[Start<'_>]) -> Option<String> {
    let local = USUAL_NAMES.iter().map(|name| format!("refs/heads/{name}"));
    let found_local = local
        .into_iter()
        .find(|reference| starts.iter().any(|start| &start.reference == reference));
    let found_remote = || {
        USUAL_NAMES.iter().find_map(|name| {
            let ending = format!("/{name}");
            starts
                .iter()
                .find(|start| start.reference.starts_with("refs/remotes/") && start.reference.ends_with(&ending))
                .map(|start| start.reference.clone())
        })
    };
    let checked_out = || {
        let reference = format!("refs/heads/{}", context.repository.checked_out_branch()?);
        starts
            .iter()
            .any(|start| start.reference == reference)
            .then_some(reference)
    };
    found_local.or_else(found_remote).or_else(checked_out)
}

/// The two sides of a comparison: what the second has that the first has not, since they diverged or whole, narrowed
/// to its path.
fn of_comparison(comparison: &ComparisonTarget) -> Result<(String, Subject), Box<Outcome>> {
    let (Side::Commit(from), Side::Commit(to)) = (&comparison.first.side, &comparison.second.side) else {
        return Err(Box::new(refuse(NOT_COMMITTED)));
    };
    let (first, second) = (&comparison.first.name, &comparison.second.name);
    if from == to {
        return Err(Box::new(refuse(&format!(
            "{first} and {second} are at the same commit."
        ))));
    }
    let mut title = match comparison.mode {
        CompareMode::SinceDiverged => format!("{second} since {first}"),
        CompareMode::Everything => format!("{second} against {first}"),
    };
    if let Some(path) = &comparison.path {
        title.push_str(", in ");
        title.push_str(path);
    }
    Ok((
        title,
        Subject::Range(CommitRange {
            from: from.clone(),
            to: to.clone(),
            mode: comparison.mode,
            path: comparison.path.clone(),
        }),
    ))
}

/// A refusal saying why.
fn refuse(message: &str) -> Outcome {
    Outcome::Refuse(Refusal::saying(message))
}

#[cfg(test)]
#[allow(non_snake_case, reason = "tests are named <feature>__<what they check>")]
mod tests;
