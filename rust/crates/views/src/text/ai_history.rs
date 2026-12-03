//! What is said before the first question to the AI that carries the commits of the lines of a conflict
//! (`ai.history-notice`).

/// The title of the question.
pub const HISTORY_NOTICE: &str = "Send the AI the commits of these lines?";

/// What is sent of the commits, and what is not.
pub const HISTORY_NOTICE_DETAIL: &str = "With each question about a conflict, Gitardo also sends the AI provider the \
date and the summary, the first line of the message, of the commit that last changed each line of the two sides. No \
name and no e-mail address of an author is sent. The setting conflicts.aiHistory turns this off.";

/// The button that agrees to it.
pub const SEND: &str = "Send";
