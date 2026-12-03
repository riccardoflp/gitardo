//! The JSON of what version 1.20 adds for milestone M57, Explain with AI: the follow-up that opens the tab of an
//! explanation, `read/explain.ask` and its answer, and the purpose of its question to the model.

#![cfg(test)]
#![allow(non_snake_case, reason = "tests are named <feature>__<what they check>")]

use model::CommitId;
use model::compare::CompareMode;
use model::contract::FollowUp;
use model::explain::{CommitRange, ExplainKind, ExplainTarget, Explanation, Sent, Subject};
use protocol::ai::PurposeJson;
use protocol::explain::{ExplainAnswerJson, ExplainAskParams, ExplainTargetJson};
use protocol::feature::FollowUpJson;
use protocol::messages::{VERSION, is_compatible};
use serde_json::json;

/// A commit id of one digit repeated.
fn id(digit: char) -> CommitId {
    CommitId::parse(&digit.to_string().repeat(40)).unwrap()
}

/// A branch explained since it left another, narrowed to a folder.
fn range() -> ExplainTarget {
    ExplainTarget {
        title: String::from("feature since main, in src"),
        kind: ExplainKind::ReleaseNotes,
        subject: Subject::Range(CommitRange {
            from: id('a'),
            to: id('b'),
            mode: CompareMode::SinceDiverged,
            path: Some(String::from("src")),
        }),
    }
}

#[test]
fn explain_ask__version_1_20_is_spoken_by_an_engine_of_version_1() {
    assert!(is_compatible("1.20"));
    assert!(is_compatible(VERSION));
    let major_and_minor: Vec<u32> = VERSION.split('.').map(|part| part.parse().unwrap()).collect();
    assert!(major_and_minor >= vec![1, 20], "{VERSION}");
}

#[test]
fn explain_changes__the_follow_up_carries_what_is_explained_and_the_read_takes_it_back() {
    let commits = ExplainTarget {
        title: String::from("2 commits"),
        kind: ExplainKind::Changes,
        subject: Subject::Commits(vec![id('1'), id('2')]),
    };
    let written = FollowUpJson::of(&FollowUp::Explain(Box::new(commits.clone()))).unwrap();
    assert_eq!(
        serde_json::to_value(&written).unwrap(),
        json!({
            "kind": "explain",
            "target": {
                "title": "2 commits",
                "asks": "changes",
                "subject": { "kind": "commits", "commits": ["1".repeat(40), "2".repeat(40)] }
            }
        })
    );
    let ranged = serde_json::to_value(ExplainTargetJson::from(&range())).unwrap();
    assert_eq!(
        ranged,
        json!({
            "title": "feature since main, in src",
            "asks": "releaseNotes",
            "subject": {
                "kind": "range", "from": "a".repeat(40), "to": "b".repeat(40), "mode": "sinceDiverged", "path": "src"
            }
        })
    );
    let params: ExplainAskParams =
        serde_json::from_value(json!({ "repository": "/work/repository", "target": ranged })).unwrap();
    assert_eq!(ExplainTarget::try_from(&params.target).unwrap(), range());
    let mut whole = range();
    if let Subject::Range(range) = &mut whole.subject {
        range.path = None;
        range.mode = CompareMode::Everything;
    }
    let without_path = serde_json::to_value(ExplainTargetJson::from(&whole)).unwrap();
    assert_eq!(without_path["subject"].get("path"), None);
    assert_eq!(without_path["subject"]["mode"], json!("everything"));
    let back: ExplainTargetJson = serde_json::from_value(without_path).unwrap();
    assert_eq!(ExplainTarget::try_from(&back).unwrap(), whole);
}

#[test]
fn explain_ask__a_hash_that_is_none_is_refused() {
    let bad: ExplainTargetJson = serde_json::from_value(json!({
        "title": "Commit", "asks": "changes", "subject": { "kind": "commits", "commits": ["HEAD"] }
    }))
    .unwrap();
    assert!(ExplainTarget::try_from(&bad).is_err());
}

#[test]
fn explain_ask__the_answer_is_written_with_its_markdown_its_model_and_what_was_sent() {
    let explanation = Explanation {
        model: String::from("Fast model"),
        markdown: String::from("Adds a parser."),
    };
    let sent = Sent {
        commits: 3,
        has_more_commits: false,
        diff_characters: 152_311,
        diff_sent: 40_000,
    };
    assert_eq!(
        serde_json::to_value(ExplainAnswerJson::answered(&explanation, sent)).unwrap(),
        json!({
            "kind": "answered",
            "markdown": "Adds a parser.",
            "model": "Fast model",
            "sent": { "commits": 3, "hasMoreCommits": false, "diffCharacters": 152_311, "diffSent": 40_000 }
        })
    );
    let failed = ExplainAnswerJson::Failed {
        message: String::from("The model refused."),
    };
    assert_eq!(
        serde_json::to_value(&failed).unwrap(),
        json!({ "kind": "failed", "message": "The model refused." })
    );
    assert_eq!(serde_json::to_value(PurposeJson::Explain).unwrap(), json!("explain"));
}
