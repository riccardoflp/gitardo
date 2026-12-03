//! `blame.read-line`, `blame.read-file` and `blame.read-lines` against throwaway repositories.

use std::path::PathBuf;

use git::read::blame::{
    BlameFileRequest, BlameLineRequest, BlameLinesRequest, Whitespace, lines_arguments, read_file, read_line,
    read_lines,
};
use model::Timestamp;
use model::blame::{BlameCommit, BlameLine, BlamedLine};
use testkit::{FIRST_COMMIT_TIME, Repository};

use crate::{git, write};

/// The blame of one line of a file, with the text of the File page when it has edits not saved.
fn line(repository: &Repository, path: &str, line: usize, contents: Option<&str>) -> Option<BlameLine> {
    let request = BlameLineRequest {
        path: PathBuf::from(path),
        line,
        whitespace: Whitespace::Counted,
        contents: contents.map(|text| text.as_bytes().to_vec()),
    };
    read_line(&git(repository), &request).unwrap()
}

/// The blame of every line of a file as it is on disk, or as of a commit.
fn file(
    repository: &Repository,
    path: &str,
    whitespace: Whitespace,
    revision: Option<&str>,
) -> Option<Vec<Option<BlameLine>>> {
    let request = BlameFileRequest {
        path: PathBuf::from(path),
        whitespace,
        contents: None,
        revision: revision.map(str::to_owned),
    };
    read_file(&git(repository), &request).unwrap()
}

/// The commit of a line, when it has one.
fn commit(line: Option<&BlameLine>) -> &BlameCommit {
    match line {
        Some(BlameLine::Committed(commit)) => commit,
        other => panic!("not a committed line: {other:?}"),
    }
}

/// A file added by a first commit, its second line changed by a second.
fn two_commits() -> (Repository, String, String) {
    let mut repository = Repository::new();
    let first = repository.commit("Add the parser", &[("parser.rs", "one\ntwo\nthree\n")]);
    let second = repository.commit("Fix the parser", &[("parser.rs", "one\nTWO\nthree\n")]);
    (repository, first, second)
}

#[test]
fn blame_read_line__gives_the_hash_author_date_and_summary_of_the_commit() {
    let (repository, _, second) = two_commits();
    let blamed = line(&repository, "parser.rs", 2, None);
    let commit = commit(blamed.as_ref());
    assert_eq!(commit.id.as_str(), second);
    assert_eq!(commit.author, "Test Author");
    assert_eq!(
        commit.author_time,
        Timestamp(i64::try_from(FIRST_COMMIT_TIME).unwrap() + 60)
    );
    assert_eq!(commit.summary, "Fix the parser");
}

#[test]
fn blame_read_line__gives_a_line_not_committed_for_a_hash_of_zeros() {
    let (repository, _, _) = two_commits();
    let typed = "one\nTWO typed\nthree\n";
    assert_eq!(
        line(&repository, "parser.rs", 2, Some(typed)),
        Some(BlameLine::NotCommitted)
    );
    write(&repository, "parser.rs", "one\nTWO\nthree\nfour\n");
    assert_eq!(line(&repository, "parser.rs", 4, None), Some(BlameLine::NotCommitted));
}

#[test]
fn blame_read_line__gives_nothing_when_git_fails() {
    let (repository, _, _) = two_commits();
    write(&repository, "untracked.rs", "one\n");
    assert_eq!(line(&repository, "untracked.rs", 1, None), None);
    assert_eq!(line(&repository, "parser.rs", 9, None), None);
}

#[test]
fn blame_read_file__gives_each_line_its_commit_and_the_commit_before() {
    let (repository, first, second) = two_commits();
    let lines = file(&repository, "parser.rs", Whitespace::Counted, None).unwrap();
    let ids: Vec<&str> = lines.iter().map(|line| commit(line.as_ref()).id.as_str()).collect();
    assert_eq!(ids, [first.as_str(), second.as_str(), first.as_str()]);
    let previous = commit(lines[1].as_ref()).previous.as_ref().unwrap();
    assert_eq!(
        (previous.commit.as_str(), previous.path.as_str()),
        (first.as_str(), "parser.rs")
    );
    assert_eq!(commit(lines[0].as_ref()).previous, None);
}

#[test]
fn blame_read_file__gives_the_details_of_a_commit_to_every_line_of_it() {
    let (repository, _, _) = two_commits();
    let lines = file(&repository, "parser.rs", Whitespace::Counted, None).unwrap();
    assert_eq!(commit(lines[0].as_ref()), commit(lines[2].as_ref()));
    assert_eq!(commit(lines[2].as_ref()).summary, "Add the parser");
    assert_eq!(commit(lines[2].as_ref()).author, "Test Author");
}

#[test]
fn blame_read_file__gives_no_blame_for_an_untracked_file() {
    let (repository, _, _) = two_commits();
    write(&repository, "untracked.rs", "one\n");
    assert_eq!(file(&repository, "untracked.rs", Whitespace::Counted, None), None);
}

#[test]
fn blame_read_file__blames_the_file_as_of_a_commit() {
    let (repository, first, _) = two_commits();
    let lines = file(&repository, "parser.rs", Whitespace::Counted, Some(&first)).unwrap();
    assert!(lines.iter().all(|line| commit(line.as_ref()).id.as_str() == first));
}

#[test]
fn blame_read_file__leaves_a_line_reindented_to_who_wrote_it_when_whitespace_is_ignored() {
    let mut repository = Repository::new();
    let first = repository.commit("Add the parser", &[("parser.rs", "fn parse() {\nlet x = 1;\n}\n")]);
    let second = repository.commit(
        "Indent the parser",
        &[("parser.rs", "fn parse() {\n    let x = 1;\n}\n")],
    );
    let counted = file(&repository, "parser.rs", Whitespace::Counted, None).unwrap();
    assert_eq!(commit(counted[1].as_ref()).id.as_str(), second);
    let ignored = file(&repository, "parser.rs", Whitespace::IgnoredWithMoves, None).unwrap();
    assert_eq!(commit(ignored[1].as_ref()).id.as_str(), first);
}

/// A request for some lines of a file as `HEAD` has it.
fn lines_request(path: &str, (first, last): (usize, usize)) -> BlameLinesRequest {
    BlameLinesRequest {
        path: PathBuf::from(path),
        first,
        last,
        whitespace: Whitespace::Counted,
        revision: String::from("HEAD"),
    }
}

/// The blame of some lines of a file as `HEAD` has it.
fn lines(repository: &Repository, path: &str, range: (usize, usize)) -> Vec<BlamedLine> {
    read_lines(&git(repository), &lines_request(path, range)).unwrap()
}

/// A file of ten lines added by a first commit, its fifth line changed by a second.
fn ten_lines() -> (Repository, String, String) {
    let mut repository = Repository::new();
    let numbered = |fifth: &str| -> String {
        (1..=10)
            .map(|number| {
                if number == 5 {
                    format!("{fifth}\n")
                } else {
                    format!("line {number}\n")
                }
            })
            .collect()
    };
    let first = repository.commit("Add the parser", &[("parser.rs", &numbered("line 5"))]);
    let second = repository.commit("Fix the parser", &[("parser.rs", &numbered("LINE 5"))]);
    (repository, first, second)
}

#[test]
fn blame_read_lines__gives_each_line_asked_its_commit_and_its_text() {
    let (repository, first, second) = ten_lines();
    let blamed = lines(&repository, "parser.rs", (4, 6));
    let texts: Vec<&str> = blamed.iter().map(|line| line.text.as_str()).collect();
    assert_eq!(texts, ["line 4", "LINE 5", "line 6"]);
    let ids: Vec<&str> = blamed
        .iter()
        .map(|line| commit(line.blame.as_ref()).id.as_str())
        .collect();
    assert_eq!(ids, [first.as_str(), second.as_str(), first.as_str()]);
    let fixed = commit(blamed[1].blame.as_ref());
    assert_eq!(
        (fixed.author.as_str(), fixed.summary.as_str()),
        ("Test Author", "Fix the parser")
    );
    assert_eq!(
        fixed.author_time,
        Timestamp(i64::try_from(FIRST_COMMIT_TIME).unwrap() + 60)
    );
    assert_eq!(commit(blamed[2].blame.as_ref()).summary, "Add the parser");
}

#[test]
fn blame_read_lines__brings_a_range_past_the_end_back_to_the_last_line() {
    let (repository, _, _) = ten_lines();
    let blamed = lines(&repository, "parser.rs", (4, 60));
    assert_eq!(blamed.len(), 7);
    assert_eq!(blamed.last().map(|line| line.text.as_str()), Some("line 10"));
    assert_eq!(lines(&repository, "parser.rs", (11, 12)), Vec::new());
}

#[test]
fn blame_read_lines__gives_no_blame_for_a_file_the_commit_does_not_have() {
    let (repository, _, _) = ten_lines();
    write(&repository, "untracked.rs", "one\n");
    assert_eq!(lines(&repository, "untracked.rs", (1, 1)), Vec::new());
    let gone = BlameLinesRequest {
        revision: String::from("no-such-commit"),
        ..lines_request("parser.rs", (1, 2))
    };
    assert_eq!(read_lines(&git(&repository), &gone).unwrap(), Vec::new());
}

#[test]
fn blame_read_lines__ignores_whitespace_and_moves_when_the_setting_is_on() {
    let words = |whitespace| -> Vec<String> {
        let request = BlameLinesRequest {
            whitespace,
            ..lines_request("src/parser.rs", (4, 6))
        };
        lines_arguments(&request)
            .iter()
            .map(|word| word.to_string_lossy().into_owned())
            .collect()
    };
    assert_eq!(
        words(Whitespace::IgnoredWithMoves),
        [
            "blame",
            "--porcelain",
            "-L",
            "4,6",
            "-w",
            "-M",
            "HEAD",
            "--",
            "src/parser.rs"
        ]
    );
    assert_eq!(
        words(Whitespace::Counted),
        ["blame", "--porcelain", "-L", "4,6", "HEAD", "--", "src/parser.rs"]
    );
}
