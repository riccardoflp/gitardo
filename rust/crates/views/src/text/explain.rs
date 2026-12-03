//! The words of Explain with AI (`explain.page`, `explain.changes`, `explain.release-notes`).

use model::explain::Sent;

use super::worktree_setup::thousands;

/// The name of the page in its trail.
pub const PAGE: &str = "Explain with AI";
/// The entry of the menu of a commit and of a selection, and the button of the comparison page.
pub const EXPLAIN: &str = "Explain with AI";
/// The entry of the menu of a branch, which asks where the branch started first.
pub const EXPLAIN_BRANCH: &str = "Explain with AI\u{2026}";
/// The entry of the menu of a selection that drafts release notes.
pub const RELEASE_NOTES: &str = "Draft release notes with AI";
/// The entry of the menu of a branch that drafts release notes, which asks where the branch started first.
pub const RELEASE_NOTES_BRANCH: &str = "Draft release notes with AI\u{2026}";
/// The tooltip of the button of the comparison page.
pub const COMPARISON_TOOLTIP: &str =
    "Send the messages and the diff of the two to the AI provider, to say what the second side does";
/// What is beside the title of an explanation.
pub const WHAT_IT_DOES: &str = "What it does";
/// What is beside the title of a draft of release notes.
pub const NOTES_DRAFT: &str = "Release notes, a draft";
/// The button that stops the answer that comes.
pub const STOP: &str = "Stop";
/// The button that copies the answer.
pub const COPY: &str = "Copy";
/// Its tooltip.
pub const COPY_TOOLTIP: &str = "Copy the answer as Markdown";
/// The button that asks the same again.
pub const ASK_AGAIN: &str = "Ask again";
/// The button of an explanation that asks the release notes of the same commits.
pub const DRAFT_RELEASE_NOTES: &str = "Draft release notes";
/// The button of a draft of release notes that asks what the same commits do.
pub const EXPLAIN_THEM: &str = "Explain";
/// The button under a failure that asks again.
pub const TRY_AGAIN: &str = "Try again";
/// What the page says while git is read.
pub const READING: &str = "Reading the commits\u{2026}";
/// What the page says until the first words of the answer.
pub const WAITING: &str = "Waiting for the first words\u{2026}";
/// The name of the answer for the screen reader.
pub const ANSWER: &str = "Answer";

/// What was sent to the AI provider, in one line: *Sent to the AI provider: the messages of 3 commits and their diff,
/// 12,400 characters.*
#[must_use]
pub fn sent(sent: &Sent) -> String {
    let count = thousands(sent.commits);
    let messages = match (sent.has_more_commits, sent.commits) {
        (true, _) => format!("the messages of the newest {count} commits"),
        (false, 1) => String::from("the message of 1 commit"),
        (false, _) => format!("the messages of {count} commits"),
    };
    let whose = if sent.commits == 1 { "its" } else { "their" };
    let diff = if sent.diff_sent < sent.diff_characters {
        format!(
            "the first {} of the {} characters of {whose} diff.",
            thousands(sent.diff_sent),
            thousands(sent.diff_characters)
        )
    } else {
        format!("{whose} diff, {} characters.", thousands(sent.diff_characters))
    };
    format!("Sent to the AI provider: {messages} and {diff}")
}

/// What is under a whole answer: the model that wrote it, and that it can be wrong.
#[must_use]
pub fn written_by(model: &str) -> String {
    format!("Written by {model} from what was sent. It can be wrong: check it against the changes.")
}

#[cfg(test)]
mod tests {
    use model::explain::Sent;

    use super::sent;

    #[test]
    fn what_was_sent_says_the_commits_and_the_characters_and_that_a_diff_was_cut() {
        let one = Sent {
            commits: 1,
            has_more_commits: false,
            diff_characters: 2_310,
            diff_sent: 2_310,
        };
        assert_eq!(
            sent(&one),
            "Sent to the AI provider: the message of 1 commit and its diff, 2,310 characters."
        );
        let cut = Sent {
            commits: 3,
            has_more_commits: false,
            diff_characters: 152_311,
            diff_sent: 40_000,
        };
        assert_eq!(
            sent(&cut),
            "Sent to the AI provider: the messages of 3 commits and the first 40,000 of the 152,311 characters of \
             their diff."
        );
        let many = Sent {
            commits: 100,
            has_more_commits: true,
            diff_characters: 12_400,
            diff_sent: 12_400,
        };
        assert_eq!(
            sent(&many),
            "Sent to the AI provider: the messages of the newest 100 commits and their diff, 12,400 characters."
        );
    }
}
