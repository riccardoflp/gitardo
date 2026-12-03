//! The page of an explanation as the store keeps it (`explain.page`, decision D99): what is explained, what was sent
//! for it, the answer of the AI provider as it comes and what it came to. There is one such page: asking for another
//! explanation puts it in place, and closing the page forgets it.

use std::path::PathBuf;

use model::explain::{ExplainKind, ExplainTarget, Sent, clean_answer};
use views::explain::{ExplainIntent, ExplainState};
use views::file_view::MarkdownContent;
use views::page::Page;

use super::message::{Effect, Message};
use super::state::State;
use crate::work::ai::{AiQuestion, AiReply, AiResult, AiWork, AskId, ExplainJob};

/// The page of an explanation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExplainPage {
    /// The folder of the repository whose commits are explained.
    pub folder: PathBuf,
    /// What is explained, and what is asked about it.
    pub target: ExplainTarget,
    /// The question whose answer comes.
    pub asking: Option<AskId>,
    /// What was sent with the question, once it is written.
    pub sent: Option<Sent>,
    /// The answer so far, as the model wrote it, cleaned: what **Copy** copies.
    pub text: String,
    /// The answer so far, as the page draws it.
    pub answer: MarkdownContent,
    /// The model that wrote the answer, once it is whole.
    pub model: Option<String>,
    /// Why there is no answer: what git or the provider said.
    pub failed: Option<String>,
    /// A number that changes each time the page is asked again.
    pub reveal: u64,
}

/// Opens the page of an explanation of commits of a repository, in place of the one there was, and asks the AI
/// provider on a thread of its own, which reads the commits first (`FollowUp::Explain`). What the operation that
/// opened it would say in the status bar is not said: the page says how far it is.
pub fn open(state: &mut State, folder: PathBuf, target: ExplainTarget) -> Vec<Effect> {
    let mut effects = stop(state);
    let reveal = state.explain.as_ref().map_or(0, |page| page.reveal) + 1;
    let ask = super::review::ai::next_ask(state);
    let settings = (*state.settings.features.ai).clone();
    effects.push(Effect::Ask(Box::new(AiQuestion {
        id: ask,
        settings,
        work: AiWork::Explain(ExplainJob {
            folder: folder.clone(),
            target: target.clone(),
        }),
    })));
    state.explain = Some(ExplainPage {
        folder,
        target,
        asking: Some(ask),
        sent: None,
        text: String::new(),
        answer: MarkdownContent::default(),
        model: None,
        failed: None,
        reveal,
    });
    state.operations.said = None;
    super::pages::show_page(state, Page::Explain);
    effects
}

/// What the page asks: the answer stopped, asked again, copied, or the other question asked about the same commits.
pub fn reduce(state: &mut State, intent: ExplainIntent) -> Vec<Effect> {
    let Some(page) = state.explain.as_ref() else {
        return Vec::new();
    };
    match intent {
        ExplainIntent::Stop => stop(state),
        ExplainIntent::AskAgain => {
            let (folder, target) = (page.folder.clone(), page.target.clone());
            open(state, folder, target)
        }
        ExplainIntent::AskOther => {
            if page.target.subject.is_one_commit() {
                return Vec::new();
            }
            let mut target = page.target.clone();
            target.kind = match target.kind {
                ExplainKind::Changes => ExplainKind::ReleaseNotes,
                ExplainKind::ReleaseNotes => ExplainKind::Changes,
            };
            let folder = page.folder.clone();
            open(state, folder, target)
        }
        ExplainIntent::Copy if page.text.is_empty() => Vec::new(),
        ExplainIntent::Copy => vec![Effect::CopyText(page.text.clone())],
        ExplainIntent::OpenLink(link) if link.starts_with("https://") || link.starts_with("http://") => {
            vec![Effect::OpenUrl(link)]
        }
        // A link that is no address of the web goes nowhere.
        ExplainIntent::OpenLink(_) => Vec::new(),
    }
}

/// **Stop**: the request is closed, and what came of the answer is kept.
fn stop(state: &mut State) -> Vec<Effect> {
    match state.explain.as_mut().and_then(|page| page.asking.take()) {
        Some(ask) => vec![Effect::StopAsking(vec![ask])],
        None => Vec::new(),
    }
}

/// Forgets the explanation, the page being closed: the answer that comes stops.
pub fn forget(state: &mut State) -> Vec<Effect> {
    let effects = stop(state);
    state.explain = None;
    effects
}

/// Whether a message of the AI provider is about the question of the page.
#[must_use]
pub fn is_answering(state: &State, message: &Message) -> bool {
    let asking = state.explain.as_ref().and_then(|page| page.asking);
    match message {
        Message::AiSent { ask, .. } | Message::AiPiece { ask, .. } | Message::AiAnswered { ask, .. } => {
            asking == Some(*ask)
        }
        _ => false,
    }
}

/// What the AI provider said of the question of the page: what was sent with it, its answer so far, or what it came
/// to.
pub fn reply(state: &mut State, message: Message) -> Vec<Effect> {
    let Some(page) = state.explain.as_mut() else {
        return Vec::new();
    };
    match message {
        Message::AiSent { sent, .. } => page.sent = Some(sent),
        Message::AiPiece { text, .. } => show(page, &clean_answer(&text)),
        Message::AiAnswered { result, .. } => {
            page.asking = None;
            if let Some(said) = answered(page, result) {
                state.operations.said = Some(said);
            }
        }
        _ => {}
    }
    Vec::new()
}

/// What the question came to: the whole answer with the model that wrote it, or why there is none, said on the page;
/// and what GitHub Copilot needs first, said with its button.
fn answered(page: &mut ExplainPage, result: AiResult) -> Option<super::feature::Said> {
    match result {
        Ok(AiReply::Explain(explanation)) => {
            show(page, &explanation.markdown);
            page.model = Some(explanation.model);
            None
        }
        Ok(AiReply::Conflict(_) | AiReply::Draft(_) | AiReply::Help { .. }) => None,
        Err(failed) => {
            page.failed = Some(failed.text);
            failed.need.map(super::draft::copilot_said)
        }
    }
}

/// The answer so far, kept as text and laid out as the preview of Markdown lays it out.
fn show(page: &mut ExplainPage, markdown: &str) {
    markdown.clone_into(&mut page.text);
    page.answer = MarkdownContent {
        blocks: model::markdown::blocks(markdown),
        ..MarkdownContent::default()
    };
}

/// What the page shows, while it is open.
#[must_use]
pub fn page_state(state: &State) -> Option<ExplainState<'_>> {
    let page = state.explain.as_ref()?;
    Some(ExplainState {
        title: &page.target.title,
        kind: page.target.kind,
        is_one_commit: page.target.subject.is_one_commit(),
        sent: page.sent,
        is_asking: page.asking.is_some(),
        answer: &page.answer,
        has_words: !page.text.trim().is_empty(),
        model: page.model.as_deref(),
        failed: page.failed.as_deref(),
        reveal: page.reveal,
    })
}
