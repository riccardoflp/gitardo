//! The read of the Insights tab that version 1.24 adds for milestone M61 (`insights.read-numbers`, D103): the numbers
//! of a history over a span, counted from one `git log --numstat` as git prints it. The numbers so far go out in the
//! notification `read/insights.numbers`, named by the id of the request, and the last ones are the answer.

use git::read::insights::{NumbersRequest, read_numbers};
use model::insights::{Numbers, READ_LIMIT, Span};
use protocol::reads::{InsightsNumbersParams, InsightsParams, NumbersJson, methods};
use protocol::rpc::{ResponseError, notification_message};
use serde_json::Value;

use super::{Reading, answered};
use crate::session::json;

/// The numbers of the history of what is checked out or of a branch, of all of it or of one folder or file, over a
/// span counted back from the engine's clock. `$/cancel` stops git, and no numbers come after the answer `cancelled`.
pub fn numbers(reading: &Reading<'_>, params: InsightsParams) -> Result<Value, ResponseError> {
    let now = crate::session::now();
    let request = NumbersRequest {
        revision: params.revision,
        since: Span::from(params.span).since(now),
        now,
        path: params.path,
        limit: READ_LIMIT,
    };
    let mut send = |numbers: Numbers| {
        let params = InsightsNumbersParams {
            read: reading.id.clone(),
            numbers: NumbersJson::from(&numbers),
        };
        if let Ok(params) = json(&params) {
            reading
                .session
                .send(notification_message(methods::INSIGHTS_NUMBERS, params));
        }
    };
    answered(read_numbers(&reading.git, &request, &mut send), |numbers| {
        NumbersJson::from(numbers)
    })
}
