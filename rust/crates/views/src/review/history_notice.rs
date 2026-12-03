//! What is sent to the AI of the commits of the lines of a conflict, said before the first question that carries it
//! (`ai.history-notice`): a question over the window, which sends nothing until the user agrees.

use ui::{ConfirmAnswer, ConfirmStyle, Confirmation, Ui};

use super::ReviewIntent;
use crate::intent::Intent;
use crate::text::ai_history as words;

/// The question, while it waits for its answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct HistoryNotice;

/// **Send the AI the commits of these lines?** over the window, with what is sent of them and what is not: **Send**
/// asks the AI what was being asked, and anything else asks nothing.
///
/// Feature: ai.history-notice
pub fn history_notice_view(_state: &HistoryNotice, ui: &mut Ui<'_>) -> Vec<Intent> {
    let confirmation = Confirmation {
        title: words::HISTORY_NOTICE,
        message: words::HISTORY_NOTICE_DETAIL,
        commands: &[],
        confirm: words::SEND,
        other: None,
        style: ConfirmStyle::Normal,
    };
    match ui.confirm("ai history notice", &confirmation) {
        Some(answer) => vec![Intent::Review(ReviewIntent::AnswerHistory(
            answer == ConfirmAnswer::Confirmed,
        ))],
        None => Vec::new(),
    }
}
