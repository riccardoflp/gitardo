use testkit::Repository;

use crate::cli;

#[test]
fn explain_changes__through_the_engine_with_no_ai_provider_it_refuses_and_runs_nothing() {
    let mut repository = Repository::new();
    let _first = repository.commit("Add a", &[("a.txt", "a\n")]);
    let before = repository.git(&["reflog"]);
    for feature in ["explain.changes", "explain.release-notes"] {
        let ended = cli(&repository, &["--target", "branch:main", feature]);
        assert_eq!(ended.code, Some(1), "{}", ended.out);
        assert!(ended.errors.contains("No AI provider is set up."), "{}", ended.errors);
    }
    assert_eq!(repository.git(&["reflog"]), before);
}
