//! The entries of **Explain with AI** in the menus of a commit and of a branch (`explain.changes`,
//! `explain.release-notes`).

use model::contract::Target;

use super::{commit, labels, of_history, repository};

#[test]
fn explain_changes__a_commit_has_explain_with_ai_and_a_branch_has_it_with_the_draft_of_release_notes() {
    let repository = repository();
    let entries = of_history(&repository, &commit('c', &['b']), None);
    assert!(entries.contains(&String::from("Explain with AI")), "{entries:?}");
    assert!(
        !entries.iter().any(|entry| entry.contains("release notes")),
        "{entries:?}"
    );
    for target in [
        Target::Branch(String::from("feature")),
        Target::RemoteBranch(String::from("origin/feature")),
    ] {
        let entries = super::super::history::explain_entries(&target);
        assert_eq!(
            labels(&entries),
            ["Explain with AI\u{2026}", "Draft release notes with AI\u{2026}"]
        );
        let runs: Vec<&str> = entries
            .iter()
            .filter_map(|entry| entry.run.as_ref().map(|(feature, _)| feature.0))
            .collect();
        assert_eq!(runs, ["explain.changes", "explain.release-notes"]);
    }
    assert_eq!(
        super::super::history::explain_entries(&Target::Tag(String::from("v1"))),
        []
    );
}
