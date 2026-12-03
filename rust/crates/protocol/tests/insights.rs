//! The JSON of the read of the Insights tab (version 1.24, `insights.read-numbers`).

use model::Timestamp;
use model::insights::{FileNumbers, Lines, Numbers, PersonNumbers, Span, WeekBar};
use protocol::reads::{InsightsParams, InsightsSpanJson, NumbersJson, methods};
use serde_json::json;

#[test]
fn the_parameters_of_the_numbers_are_a_revision_a_span_and_a_path_each_left_out_at_will() {
    let params: InsightsParams = serde_json::from_value(json!({
        "repository": "/work/app",
        "revision": "refs/heads/main",
        "span": "days30",
        "path": "src/ui"
    }))
    .unwrap();
    assert_eq!(params.revision.as_deref(), Some("refs/heads/main"));
    assert_eq!(Span::from(params.span), Span::Days30);
    assert_eq!(params.path.as_deref(), Some("src/ui"));
    let bare: InsightsParams = serde_json::from_value(json!({ "repository": "/work/app" })).unwrap();
    assert_eq!(
        (bare.revision, bare.span, bare.path),
        (None, InsightsSpanJson::Days90, None)
    );
    for (name, span) in [("year", Span::Year), ("all", Span::All), ("days90", Span::Days90)] {
        let read: InsightsSpanJson = serde_json::from_value(json!(name)).unwrap();
        assert_eq!(Span::from(read), span);
    }
    assert!(methods::ALL.contains(&"read/insights.read-numbers"));
    assert!(
        !methods::ALL.contains(&methods::INSIGHTS_NUMBERS),
        "a notification is no read"
    );
}

#[test]
fn the_numbers_are_written_with_the_lines_of_a_binary_file_null() {
    let numbers = Numbers {
        commits: 3,
        lines: Lines { added: 6, removed: 2 },
        files_count: 2,
        people_count: 1,
        files: vec![
            FileNumbers {
                path: String::from("src/a.rs"),
                commits: 3,
                lines: Some(Lines { added: 6, removed: 2 }),
            },
            FileNumbers {
                path: String::from("logo.png"),
                commits: 1,
                lines: None,
            },
        ],
        people: vec![PersonNumbers {
            name: String::from("Ada"),
            email: String::from("ada@example.com"),
            commits: 3,
            lines: Lines { added: 6, removed: 2 },
        }],
        weeks: vec![WeekBar {
            start: Timestamp(1_795_392_000),
            weeks: 1,
            commits: 3,
        }],
        is_capped: true,
    };
    assert_eq!(
        serde_json::to_value(NumbersJson::from(&numbers)).unwrap(),
        json!({
            "commits": 3,
            "lines": { "added": 6, "removed": 2 },
            "filesCount": 2,
            "peopleCount": 1,
            "files": [
                { "path": "src/a.rs", "commits": 3, "lines": { "added": 6, "removed": 2 } },
                { "path": "logo.png", "commits": 1, "lines": null }
            ],
            "people": [
                { "name": "Ada", "email": "ada@example.com", "commits": 3, "lines": { "added": 6, "removed": 2 } }
            ],
            "weeks": [{ "start": 1_795_392_000_i64, "weeks": 1, "commits": 3 }],
            "isCapped": true
        })
    );
}
