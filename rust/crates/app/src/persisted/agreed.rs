//! What the user agreed to once told, kept between runs: under `aiHistoryAgreed`, what is sent to the AI of the
//! commits of the lines of a conflict (`ai.history-notice`).

use json::{Member, Value};

/// Whether the user agreed to something they are told of before the first time.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Agreement {
    /// Not agreed to yet: they are told the next time.
    #[default]
    NotYet,
    /// Agreed to: they are not told again.
    Agreed,
}

impl Agreement {
    /// Whether it was agreed to.
    #[must_use]
    pub fn is_agreed(self) -> bool {
        self == Agreement::Agreed
    }
}

/// What a file says of an agreement, under a name.
pub(super) fn read(document: &Value, name: &str) -> Agreement {
    match document.get(name).and_then(Value::as_bool) {
        Some(true) => Agreement::Agreed,
        _ => Agreement::NotYet,
    }
}

/// An agreement as written, under a name: only once agreed to.
pub(super) fn member(name: &str, agreement: Agreement) -> Option<Member> {
    agreement.is_agreed().then(|| super::member(name, Value::Bool(true)))
}
