//! The JSON of what version 1.20 adds for milestone M57 (Explain with AI, D99): what the follow-up that opens the tab
//! of an explanation carries ([`crate::feature::FollowUpJson::Explain`]), and `read/explain.ask`, which reads the
//! commits, asks a language model of the host what they do and answers its Markdown with what was sent.

use model::compare::CompareMode;
use model::explain::{CommitRange, ExplainKind, ExplainTarget, Explanation, Sent, Subject};
use serde::{Deserialize, Serialize};

use crate::feature::NotACommit;
use crate::reads::{CompareModeJson, commit_of};

/// The names of the methods of the milestone.
pub mod methods {
    /// What some commits do, or a draft of their release notes, asked of a language model (`explain.ask`).
    pub const ASK: &str = "read/explain.ask";
}

/// What is asked about the commits.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ExplainKindJson {
    /// What they do and why (`explain.changes`).
    Changes,
    /// A draft of release notes (`explain.release-notes`).
    ReleaseNotes,
}

/// The commits explained.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum SubjectJson {
    /// One commit, or those selected, newest first.
    Commits {
        /// Their full hashes.
        commits: Vec<String>,
    },
    /// The commits the second commit has that the first has not.
    Range {
        /// The full hash of the commit they are counted from.
        from: String,
        /// The full hash of the commit they lead to.
        to: String,
        /// Whether the diff is of what the second changed since the two diverged, or of everything that differs.
        mode: CompareModeJson,
        /// The file or folder it is narrowed to, from the top; none, and left out, for the whole repository.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        path: Option<String>,
    },
}

/// What an explanation is opened on, as the follow-up `explain` gives it and `read/explain.ask` takes it back.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExplainTargetJson {
    /// Its title: `Commit 3f2a1c9`, `feature since main`.
    pub title: String,
    /// What is asked about the commits.
    pub asks: ExplainKindJson,
    /// The commits.
    pub subject: SubjectJson,
}

impl From<&ExplainTarget> for ExplainTargetJson {
    fn from(target: &ExplainTarget) -> ExplainTargetJson {
        ExplainTargetJson {
            title: target.title.clone(),
            asks: match target.kind {
                ExplainKind::Changes => ExplainKindJson::Changes,
                ExplainKind::ReleaseNotes => ExplainKindJson::ReleaseNotes,
            },
            subject: match &target.subject {
                Subject::Commits(commits) => SubjectJson::Commits {
                    commits: commits.iter().map(ToString::to_string).collect(),
                },
                Subject::Range(range) => SubjectJson::Range {
                    from: range.from.to_string(),
                    to: range.to.to_string(),
                    mode: match range.mode {
                        CompareMode::SinceDiverged => CompareModeJson::SinceDiverged,
                        CompareMode::Everything => CompareModeJson::Everything,
                    },
                    path: range.path.clone(),
                },
            },
        }
    }
}

impl TryFrom<&ExplainTargetJson> for ExplainTarget {
    type Error = NotACommit;

    fn try_from(target: &ExplainTargetJson) -> Result<ExplainTarget, NotACommit> {
        let subject = match &target.subject {
            SubjectJson::Commits { commits } => Subject::Commits(
                commits
                    .iter()
                    .map(|commit| commit_of(commit))
                    .collect::<Result<_, _>>()?,
            ),
            SubjectJson::Range { from, to, mode, path } => Subject::Range(CommitRange {
                from: commit_of(from)?,
                to: commit_of(to)?,
                mode: CompareMode::from(*mode),
                path: path.clone(),
            }),
        };
        Ok(ExplainTarget {
            title: target.title.clone(),
            kind: match target.asks {
                ExplainKindJson::Changes => ExplainKind::Changes,
                ExplainKindJson::ReleaseNotes => ExplainKind::ReleaseNotes,
            },
            subject,
        })
    }
}

/// The parameters of `read/explain.ask`: the repository, and what its follow-up gave.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExplainAskParams {
    /// The folder of the top of its working tree.
    pub repository: String,
    /// What is explained.
    pub target: ExplainTargetJson,
}

/// What was sent to the model with the question.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SentJson {
    /// How many commits had their message sent.
    pub commits: usize,
    /// Whether older commits were left out.
    pub has_more_commits: bool,
    /// How many characters of diff there were.
    pub diff_characters: usize,
    /// How many of them were sent.
    pub diff_sent: usize,
}

impl From<Sent> for SentJson {
    fn from(sent: Sent) -> SentJson {
        SentJson {
            commits: sent.commits,
            has_more_commits: sent.has_more_commits,
            diff_characters: sent.diff_characters,
            diff_sent: sent.diff_sent,
        }
    }
}

/// The answer of `read/explain.ask`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum ExplainAnswerJson {
    /// The model answered.
    Answered {
        /// Its answer, cleaned: Markdown.
        markdown: String,
        /// The name of the model that wrote it.
        model: String,
        /// What was sent to it.
        sent: SentJson,
    },
    /// No answer: nothing to explain, or the model could not answer.
    Failed {
        /// Why.
        message: String,
    },
}

impl ExplainAnswerJson {
    /// The JSON of an explanation, with what was sent for it.
    #[must_use]
    pub fn answered(explanation: &Explanation, sent: Sent) -> ExplainAnswerJson {
        ExplainAnswerJson::Answered {
            markdown: explanation.markdown.clone(),
            model: explanation.model.clone(),
            sent: SentJson::from(sent),
        }
    }
}
