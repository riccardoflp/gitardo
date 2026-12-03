#![allow(non_snake_case, reason = "tests are named <feature>__<what they check>")]

use std::fmt::Write as _;
use std::sync::mpsc;

use http::test_server::{Answer, TestServer, answer};
use http::{Cancel, Http, Proxies};
use json::Value;
use model::CommitId;
use model::ai::{AiProvider, AiSettings, Effort, Key};
use model::explain::{
    ExplainInput, ExplainKind, ExplainQuestion, ExplainTarget, Explanation, Material, MaterialCommit, MaterialDiff,
    Subject, question,
};

use super::ask;
use crate::ai::{AiError, Provider, ProviderModel, Sending};

/// The events of the Messages API that write a text in pieces.
fn anthropic_stream(pieces: &[&str]) -> String {
    let mut stream = String::from("event: message_start\ndata: {\"type\":\"message_start\"}\n\n");
    for piece in pieces {
        let data = json::to_compact_text(&Value::String((*piece).to_owned()));
        let _ = write!(
            stream,
            "event: content_block_delta\ndata: {{\"type\":\"content_block_delta\",\"index\":0,\
             \"delta\":{{\"type\":\"text_delta\",\"text\":{data}}}}}\n\n"
        );
    }
    stream.push_str("event: message_stop\ndata: {\"type\":\"message_stop\"}\n\n");
    stream
}

/// An answer of server-sent events.
fn events_answer(stream: &str) -> Answer {
    Answer::Bytes(answer(
        "200 OK",
        &[("Content-Type", "text/event-stream")],
        stream.as_bytes(),
    ))
}

/// The provider of `ai.provider` at the server of a test.
fn provider_at(server: &TestServer, provider: Option<AiProvider>, effort: Option<Effort>) -> Provider {
    Provider {
        settings: AiSettings {
            provider,
            endpoint: format!("http://127.0.0.1:{}", server.port()),
            model: String::from("claude-test"),
            effort,
        },
        key: Some(Key(String::from("test-key"))),
    }
}

/// The JSON of the body of the request a server received.
fn body_of(server: &TestServer, index: usize) -> Value {
    let received = server.received();
    received
        .get(index)
        .and_then(|request| std::str::from_utf8(&request.body).ok())
        .and_then(|body| json::parse(body).ok())
        .unwrap_or(Value::Null)
}

/// The question about one commit.
fn one_commit() -> ExplainQuestion {
    let id = CommitId::parse(&"3f2a1c9".repeat(6).get(..40).unwrap().to_owned()).unwrap();
    let target = ExplainTarget {
        title: String::from("Commit 3f2a1c9"),
        kind: ExplainKind::Changes,
        subject: Subject::Commits(vec![id.clone()]),
    };
    let material = Material {
        commits: vec![MaterialCommit {
            id: id.clone(),
            message: String::from("Add the parser"),
        }],
        has_more_commits: false,
        diffs: vec![MaterialDiff {
            commit: Some(id),
            text: String::from("+parser\n"),
        }],
    };
    question(&ExplainInput {
        target: &target,
        material: &material,
    })
    .unwrap()
}

/// Asks the question about one commit of the provider over HTTP.
fn asked_over_http(provider: &Provider, cancel: &Cancel, pieces: &mut dyn FnMut(&str)) -> Result<Explanation, AiError> {
    let http = Http::new(TestServer::trust(), Proxies::none());
    let mut model = ProviderModel {
        sending: Sending {
            http: &http,
            cancel,
            waiting: None,
        },
        provider,
    };
    ask(&mut model, &one_commit(), pieces)
}

const ANSWER: [&str; 2] = ["Adds a parser.\n\n", "- It reads JSON."];

#[test]
fn explain_ask__the_request_is_the_question_and_the_pieces_come_in_order_before_the_answer() {
    let server = TestServer::plain(vec![events_answer(&anthropic_stream(&ANSWER))]);
    let mut seen = Vec::new();
    let provider = provider_at(&server, Some(AiProvider::Anthropic), None);
    let explanation = asked_over_http(&provider, &Cancel::new(), &mut |piece| seen.push(piece.to_owned())).unwrap();
    assert_eq!(seen, ANSWER);
    assert_eq!(explanation.markdown, "Adds a parser.\n\n- It reads JSON.");
    assert_eq!(server.received().len(), 1);
    let body = body_of(&server, 0);
    let messages = body.get("messages").and_then(Value::as_array).unwrap();
    assert_eq!(messages.len(), 1);
    assert_eq!(
        messages
            .first()
            .and_then(|message| message.get("content"))
            .and_then(Value::as_str),
        Some(one_commit().request.prompt.as_str())
    );
}

#[test]
fn explain_ask__the_answer_names_the_model_and_is_cleaned_of_a_fence_around_it() {
    let server = TestServer::plain(vec![events_answer(&anthropic_stream(&[
        "```markdown\nAdds a parser.\n",
        "```\n",
    ]))]);
    let provider = provider_at(&server, Some(AiProvider::Anthropic), None);
    let explanation = asked_over_http(&provider, &Cancel::new(), &mut |_| {}).unwrap();
    assert_eq!(
        explanation,
        Explanation {
            model: String::from("claude-test"),
            markdown: String::from("Adds a parser."),
        }
    );
}

#[test]
fn explain_ask__with_high_effort_the_request_carries_the_providers_setting_for_it() {
    let server = TestServer::plain(vec![events_answer(&anthropic_stream(&ANSWER))]);
    let provider = provider_at(&server, Some(AiProvider::Anthropic), Some(Effort::High));
    let _explanation = asked_over_http(&provider, &Cancel::new(), &mut |_| {}).unwrap();
    let body = body_of(&server, 0);
    let effort = body
        .get("output_config")
        .and_then(|config| config.get("effort"))
        .and_then(Value::as_str);
    assert_eq!(effort, Some("high"));
}

#[test]
fn explain_ask__cancelling_closes_the_request_and_gives_no_answer() {
    let (go_on, wait) = mpsc::channel();
    let stream = anthropic_stream(&ANSWER);
    let (first, rest) = stream.split_at(stream.find("- It reads").unwrap());
    let head = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nContent-Length: {}\r\n\r\n",
        stream.len()
    );
    let server = TestServer::plain(vec![Answer::Parts(
        [head.as_bytes(), first.as_bytes()].concat(),
        wait,
        rest.as_bytes().to_vec(),
    )]);
    let provider = provider_at(&server, Some(AiProvider::Anthropic), None);
    let cancel = Cancel::new();
    let mut seen = 0;
    let asked = asked_over_http(&provider, &cancel, &mut |_| {
        seen += 1;
        cancel.cancel();
    });
    drop(go_on);
    assert!(matches!(asked, Err(AiError::Cancelled)), "{asked:?}");
    assert_eq!(seen, 1);
}

#[test]
fn explain_ask__an_answer_cut_at_its_length_is_refused_with_the_sentence() {
    let cut = anthropic_stream(&["Adds a"]).replace(
        "event: message_stop",
        "event: message_delta\ndata: {\"type\":\"message_delta\",\"delta\":{\"stop_reason\":\"max_tokens\"}}\n\n\
         event: message_stop",
    );
    let server = TestServer::plain(vec![events_answer(&cut)]);
    let provider = provider_at(&server, Some(AiProvider::Anthropic), None);
    let refused = asked_over_http(&provider, &Cancel::new(), &mut |_| {}).map_err(|error| error.to_string());
    assert_eq!(
        refused,
        Err(String::from(
            "The answer of the model was cut at its length. Ask again with a lower effort."
        ))
    );
}

#[test]
fn explain_ask__with_no_provider_nothing_is_sent_and_it_refuses_with_the_message() {
    let server = TestServer::plain(Vec::new());
    let provider = provider_at(&server, None, None);
    let refused = asked_over_http(&provider, &Cancel::new(), &mut |_| {}).map_err(|error| error.to_string());
    assert_eq!(refused, Err(String::from("No AI provider is set up.")));
    assert_eq!(server.received().len(), 0);
}
