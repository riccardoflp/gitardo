//! `git bisect run` as a step of a plan (`bisect.run`), on a throwaway repository: the test decides each commit by its
//! exit code, its lines are in the log as they are written and told to whoever follows the log before the step ends,
//! and a run stopped ends the test and leaves the bisect where it was.

#![cfg(test)]
#![allow(non_snake_case, reason = "tests are named <feature>__<what they check>")]

use std::path::Path;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use engine::{CommandLog, Engine, FixedClock, LogEntry, LogKind, LogLevel};
use git::{CancelToken, Git};
use model::Timestamp;
use model::bisect::run_arguments;
use model::contract::{Danger, Plan, Step, Text, Undo};
use testkit::Repository;

/// A repository of five commits `A` to `E`, each with what `state` says in it, and their hashes.
fn repository(states: [&str; 5]) -> (Repository, Vec<String>) {
    let mut repository = Repository::new();
    let commits = states
        .iter()
        .zip(["A", "B", "C", "D", "E"])
        .map(|(state, name)| repository.commit(name, &[("state", state), ("name", name)]))
        .collect();
    (repository, commits)
}

/// The plan `bisect.run` makes on a commit: the start, the two marks and the run.
fn plan(folder: &Path, (bad, good): (&str, &str), command: &str) -> Plan {
    let folder = folder.to_path_buf();
    Plan {
        title: Text::from(format!("Bisect with `{command}`")),
        steps: vec![
            Step::git(folder.clone(), ["bisect", "start"]),
            Step::git(folder.clone(), ["bisect", "bad", bad]),
            Step::git(folder.clone(), ["bisect", "good", good]),
            Step::git(folder, run_arguments(command)),
        ],
        danger: Danger::None,
        undo: Undo::Impossible(Text::from("End the bisect first.")),
        after: Vec::new(),
        on_failure: Vec::new(),
    }
}

fn engine(repository: &Repository, cancel: &CancelToken) -> Engine {
    let mut engine = Engine::new(
        Git::new(repository.path()),
        CommandLog::new(LogLevel::Info),
        Box::new(FixedClock(Timestamp(0))),
    );
    engine.cancel_with(cancel.clone());
    engine
}

/// The test that says a commit is bad when `state` holds `bad`, and cannot test one where it holds `skip`.
const TEST: &str = "if grep -q skip state; then exit 125; fi; ! grep -q bad state";

#[test]
fn bisect_run__a_test_that_fails_from_c_on_ends_with_c_as_the_first_bad_commit() {
    let (repository, commits) = repository(["good", "good", "bad", "bad", "bad"]);
    let mut engine = engine(&repository, &CancelToken::new());
    let ran = engine.run_plan(&plan(repository.path(), (&commits[4], &commits[0]), TEST));
    assert_eq!(ran.map(|steps| steps.len()).map_err(|failure| failure.said), Ok(4));
    assert_eq!(repository.git(&["rev-parse", "refs/bisect/bad"]).trim(), commits[2]);
    let left = repository.git(&["rev-list", "--count", "refs/bisect/bad", "--not", &commits[1]]);
    assert_eq!(
        left.trim(),
        "1",
        "B was marked good, so C alone can be the first bad one"
    );
    assert!(repository.path().join(".git/BISECT_START").exists());
}

#[test]
fn bisect_run__exit_code_125_skips_the_commit_and_the_run_goes_on() {
    let (repository, commits) = repository(["good", "good", "skip", "good", "bad"]);
    let mut engine = engine(&repository, &CancelToken::new());
    let ran = engine.run_plan(&plan(repository.path(), (&commits[4], &commits[0]), TEST));
    assert_eq!(ran.map(|steps| steps.len()).map_err(|failure| failure.said), Ok(4));
    let skipped = repository.git(&["for-each-ref", "--format=%(objectname)", "refs/bisect/skip-*"]);
    assert_eq!(skipped.trim(), commits[2]);
    assert_eq!(repository.git(&["rev-parse", "refs/bisect/bad"]).trim(), commits[4]);
}

/// The words of the lines of a kind.
fn lines_of(entries: &[LogEntry], kind: &LogKind) -> Vec<String> {
    entries
        .iter()
        .filter(|entry| entry.kind == *kind)
        .map(|entry| entry.line.clone())
        .collect()
}

#[test]
fn bisect_run__the_lines_the_test_prints_are_told_before_the_step_ends_and_in_their_order() {
    let (repository, commits) = repository(["good", "good", "bad", "bad", "bad"]);
    let mut engine = engine(&repository, &CancelToken::new());
    let told: Arc<Mutex<Vec<LogEntry>>> = Arc::new(Mutex::new(Vec::new()));
    let (heard, go) = (Arc::clone(&told), repository.path().join("go"));
    engine.follow_log_with(Arc::new(move |entries: Vec<LogEntry>| {
        // The test waits for this file: it goes on only once its first line was told, while it runs.
        if entries.iter().any(|entry| entry.line == "testing one") {
            std::fs::write(&go, "go").unwrap();
        }
        heard.lock().unwrap().extend(entries);
    }));
    let waits = "echo testing one; echo testing two; n=0; while [ ! -f go ]; do n=$((n+1)); \
                 if [ $n -gt 200 ]; then exit 129; fi; sleep 0.05; done; ! grep -q bad state";
    let ran = engine.run_plan(&plan(repository.path(), (&commits[4], &commits[0]), waits));
    assert_eq!(ran.map(|steps| steps.len()).map_err(|failure| failure.said), Ok(4));
    assert_eq!(repository.git(&["rev-parse", "refs/bisect/bad"]).trim(), commits[2]);
    let told = told.lock().unwrap();
    let steps = lines_of(&told, &LogKind::Step);
    assert_eq!(
        steps.len(),
        4,
        "the steps written before the run are told with it: {steps:?}"
    );
    assert!(steps[3].starts_with("git bisect run sh -c "), "{steps:?}");
    let run_at = told.iter().position(|entry| entry.line == steps[3]).unwrap();
    let after: Vec<&str> = told[run_at + 1..].iter().map(|entry| entry.line.as_str()).collect();
    let one = after.iter().position(|line| *line == "testing one").unwrap();
    assert_eq!(after[one + 1], "testing two");
    assert!(told[run_at + 1..].iter().all(|entry| entry.kind == LogKind::Output));
    assert_eq!(engine.log().entries().count(), 0, "what was told is no longer kept");
}

#[test]
fn log_record__a_step_told_as_it_prints_has_its_lines_under_it_when_nobody_follows_the_log() {
    let (repository, commits) = repository(["good", "good", "bad", "bad", "bad"]);
    let mut engine = engine(&repository, &CancelToken::new());
    let prints = "printf 'testing '; echo this commit; ! grep -q bad state";
    let ran = engine.run_plan(&plan(repository.path(), (&commits[4], &commits[0]), prints));
    assert_eq!(ran.map(|steps| steps.len()).map_err(|failure| failure.said), Ok(4));
    let entries: Vec<LogEntry> = engine.log().entries().cloned().collect();
    let run_at = entries
        .iter()
        .position(|entry| entry.kind == LogKind::Step && entry.line.starts_with("git bisect run"))
        .unwrap();
    let under = &entries[run_at + 1..];
    assert!(under.iter().all(|entry| entry.kind == LogKind::Output), "{under:?}");
    // A line written in two parts is one line of the log, once for each commit tested.
    let tested = under.iter().filter(|entry| entry.line == "testing this commit").count();
    assert_eq!(tested, 2, "{under:?}");
}

#[test]
fn bisect_run__a_run_stopped_ends_the_test_with_it_and_leaves_the_bisect_under_way() {
    let (repository, commits) = repository(["good", "good", "bad", "bad", "bad"]);
    let cancel = CancelToken::new();
    let mut engine = engine(&repository, &cancel);
    let (canceller, pid_file) = (cancel.clone(), repository.path().join("pid"));
    let stopping = thread::spawn(move || {
        let waiting = Instant::now();
        while !pid_file.exists() && waiting.elapsed() < Duration::from_secs(20) {
            thread::sleep(Duration::from_millis(20));
        }
        thread::sleep(Duration::from_millis(100));
        canceller.cancel();
        Instant::now()
    });
    let sleeps = "echo $$ > pid; sleep 30";
    let failure = engine
        .run_plan(&plan(repository.path(), (&commits[4], &commits[0]), sleeps))
        .expect_err("a run stopped does not end well");
    let stopped_for = stopping.join().unwrap().elapsed();
    assert!(failure.cancelled, "{failure:?}");
    assert_eq!(failure.ran.len(), 3);
    assert!(stopped_for < Duration::from_secs(1), "it took {stopped_for:?} to stop");
    assert!(repository.path().join(".git/BISECT_START").exists());
    let tested = repository.git(&["rev-parse", "HEAD"]);
    assert_eq!(tested.trim(), commits[2], "the commit being tested stays checked out");
    assert_eq!(repository.git(&["rev-parse", "refs/bisect/bad"]).trim(), commits[4]);
    let marks = repository.git(&["for-each-ref", "--format=%(objectname)", "refs/bisect"]);
    assert!(
        !marks.contains(&commits[2]),
        "the commit being tested is not marked: {marks}"
    );
    #[cfg(unix)]
    {
        let pid = std::fs::read_to_string(repository.path().join("pid")).unwrap();
        thread::sleep(Duration::from_millis(200));
        let alive = std::process::Command::new("kill")
            .args(["-0", pid.trim()])
            .output()
            .unwrap();
        assert!(!alive.status.success(), "the shell of the test was ended with git");
    }
}
