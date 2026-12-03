//! What an explanation is written from (`explain.read-material`, decision D99): the messages of some commits and
//! their diffs, or of the commits of a range and its one diff, as git has them. The counts of the files and the lines
//! of a diff are kept as text and not parsed: they are for the language model.

use std::ffi::OsString;

use model::CommitId;
use model::compare::CompareMode;
use model::explain::{CommitRange, MOST_COMMITS, Material, MaterialCommit, MaterialDiff, Subject};

use crate::{Git, GitError};

/// What git prints before the hash of each commit, between it and its message, and after its message.
const FORMAT: &str = "--format=%x00%H%x00%B%x00";

/// What git prints before the hash of each commit of a range and between it and its message.
const RANGE_FORMAT: &str = "--format=%x00%H%x00%B";

/// The prefixes of the two sides of a diff as git writes them by itself, whatever `diff.mnemonicPrefix` and
/// `diff.noprefix` say in the user's settings.
const PREFIXES: [&str; 2] = ["--src-prefix=a/", "--dst-prefix=b/"];

/// What is read: the commits explained.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MaterialRequest {
    /// The commits: some, each with its diff, or a range with one diff.
    pub subject: Subject,
}

/// `git show --no-color --no-ext-diff -m --first-parent --src-prefix=a/ --dst-prefix=b/ --numstat --patch
/// --format=%x00%H%x00%B%x00 <hash>… --`: for each of the first 100 commits its hash, its message, then the counts of
/// its files and its diff, a merge against its first parent; without colors, without the external diff program and
/// with the prefixes of git itself, whatever a user may have set up.
#[must_use]
pub fn commits_arguments(commits: &[CommitId]) -> Vec<OsString> {
    let mut arguments: Vec<OsString> = ["show", "--no-color", "--no-ext-diff", "-m", "--first-parent"]
        .into_iter()
        .map(OsString::from)
        .collect();
    arguments.extend(PREFIXES.into_iter().map(OsString::from));
    arguments.extend(["--numstat", "--patch", FORMAT].into_iter().map(OsString::from));
    arguments.extend(
        commits
            .iter()
            .take(MOST_COMMITS)
            .map(|commit| OsString::from(commit.as_str())),
    );
    arguments.push(OsString::from("--"));
    arguments
}

/// `git log --no-color --max-count=101 --format=%x00%H%x00%B <from>..<to> --`: the commits the second has that the
/// first has not, newest first, one more than are kept so as to know there are more; narrowed to a path, those that
/// touch it.
#[must_use]
pub fn range_commits_arguments(range: &CommitRange) -> Vec<OsString> {
    let mut arguments: Vec<OsString> = vec![
        OsString::from("log"),
        OsString::from("--no-color"),
        OsString::from(format!("--max-count={}", MOST_COMMITS + 1)),
        OsString::from(RANGE_FORMAT),
        OsString::from(format!("{}..{}", range.from, range.to)),
    ];
    arguments.extend(path_arguments(range));
    arguments
}

/// `git diff --no-color --no-ext-diff --src-prefix=a/ --dst-prefix=b/ --numstat --patch <from>...<to> --` since the two diverged, `<from> <to>` for
/// everything that differs: the counts of the files, then the diff.
#[must_use]
pub fn range_diff_arguments(range: &CommitRange) -> Vec<OsString> {
    let mut arguments: Vec<OsString> = ["diff", "--no-color", "--no-ext-diff"]
        .into_iter()
        .chain(PREFIXES)
        .chain(["--numstat", "--patch"])
        .map(OsString::from)
        .collect();
    match range.mode {
        CompareMode::SinceDiverged => arguments.push(OsString::from(format!("{}...{}", range.from, range.to))),
        CompareMode::Everything => {
            arguments.push(OsString::from(range.from.as_str()));
            arguments.push(OsString::from(range.to.as_str()));
        }
    }
    arguments.extend(path_arguments(range));
    arguments
}

/// `--`, and the path a range is narrowed to, as itself and not as a pattern.
fn path_arguments(range: &CommitRange) -> Vec<OsString> {
    let mut arguments = vec![OsString::from("--")];
    if let Some(path) = &range.path {
        arguments.push(OsString::from(format!(":(literal){path}")));
    }
    arguments
}

/// The commits `git show` printed, each with its diff: a hash, a message and a diff, each after a NUL. A NUL inside a
/// diff, which a file git was told to diff as text may have, stays in that diff.
#[must_use]
pub fn parse_commits(output: &[u8]) -> Material {
    let text = String::from_utf8_lossy(output);
    let mut material = Material::default();
    let mut parts = text.split('\0').skip(1);
    while let Some(part) = parts.next() {
        if let Some(id) = CommitId::parse(part) {
            let message = parts.next().unwrap_or_default().trim().to_owned();
            let diff = parts.next().unwrap_or_default();
            material.diffs.push(MaterialDiff {
                commit: Some(id.clone()),
                text: diff.to_owned(),
            });
            material.commits.push(MaterialCommit { id, message });
        } else if let Some(last) = material.diffs.last_mut() {
            last.text.push('\0');
            last.text.push_str(part);
        }
    }
    for diff in &mut material.diffs {
        diff.text = diff_text(&diff.text);
    }
    material
}

/// The commits `git log` printed for a range, of which 100 are kept: a hash and a message, each after a NUL.
#[must_use]
pub fn parse_range_commits(output: &[u8]) -> (Vec<MaterialCommit>, bool) {
    let text = String::from_utf8_lossy(output);
    let mut commits = Vec::new();
    let mut parts = text.split('\0').skip(1);
    while let (Some(hash), Some(message)) = (parts.next(), parts.next()) {
        if let Some(id) = CommitId::parse(hash) {
            commits.push(MaterialCommit {
                id,
                message: message.trim().to_owned(),
            });
        }
    }
    let has_more = commits.len() > MOST_COMMITS;
    commits.truncate(MOST_COMMITS);
    (commits, has_more)
}

/// A diff as it is kept: without the blank lines git writes around it, and ended by one line break when it has lines.
fn diff_text(printed: &str) -> String {
    let trimmed = printed.trim_matches(['\n', '\r']);
    if trimmed.is_empty() {
        String::new()
    } else {
        format!("{trimmed}\n")
    }
}

/// The messages and the diffs an explanation is written from: of some commits, each with its own diff, or of the
/// commits of a range, with the one diff of the range.
///
/// Feature: explain.read-material
///
/// # Errors
///
/// When the folder is not in a repository, a commit is not there, the two ends of a range since they diverged never
/// meet, or git cannot be started or fails.
pub fn read_material(git: &Git, request: &MaterialRequest) -> Result<Material, GitError> {
    match &request.subject {
        Subject::Commits(commits) => {
            let mut material = parse_commits(&git.run_read(&commits_arguments(commits))?);
            material.has_more_commits = commits.len() > MOST_COMMITS;
            Ok(material)
        }
        Subject::Range(range) => {
            let (commits, has_more_commits) = parse_range_commits(&git.run_read(&range_commits_arguments(range))?);
            let diff = git.run_read(&range_diff_arguments(range))?;
            Ok(Material {
                commits,
                has_more_commits,
                diffs: vec![MaterialDiff {
                    commit: None,
                    text: diff_text(&String::from_utf8_lossy(&diff)),
                }],
            })
        }
    }
}

#[cfg(test)]
#[allow(non_snake_case, reason = "tests are named <feature>__<what they check>")]
mod tests {
    use model::CommitId;
    use model::compare::CompareMode;
    use model::explain::CommitRange;

    use super::{commits_arguments, parse_commits, parse_range_commits, range_commits_arguments, range_diff_arguments};

    /// A commit id of one digit repeated.
    fn id(digit: char) -> CommitId {
        CommitId::parse(&digit.to_string().repeat(40)).unwrap()
    }

    /// The arguments as text.
    fn words(arguments: &[std::ffi::OsString]) -> Vec<String> {
        arguments
            .iter()
            .map(|argument| argument.to_string_lossy().into_owned())
            .collect()
    }

    #[test]
    fn the_arguments_of_some_commits_name_the_first_100_and_ask_no_color_and_git_s_own_diff() {
        let commits: Vec<CommitId> = (0..120).map(|_| id('a')).collect();
        let arguments = words(&commits_arguments(&commits));
        assert_eq!(
            arguments.get(..10).unwrap(),
            [
                "show",
                "--no-color",
                "--no-ext-diff",
                "-m",
                "--first-parent",
                "--src-prefix=a/",
                "--dst-prefix=b/",
                "--numstat",
                "--patch",
                "--format=%x00%H%x00%B%x00"
            ]
        );
        assert_eq!(arguments.len(), 10 + 100 + 1);
        assert_eq!(arguments.last().unwrap(), "--");
    }

    #[test]
    fn the_arguments_of_a_range_follow_its_mode_and_its_path() {
        let mut range = CommitRange {
            from: id('a'),
            to: id('b'),
            mode: CompareMode::SinceDiverged,
            path: Some(String::from("src/[id]")),
        };
        let (a, b) = ("a".repeat(40), "b".repeat(40));
        assert_eq!(
            words(&range_commits_arguments(&range)),
            [
                "log",
                "--no-color",
                "--max-count=101",
                "--format=%x00%H%x00%B",
                &format!("{a}..{b}"),
                "--",
                ":(literal)src/[id]"
            ]
        );
        let since = words(&range_diff_arguments(&range));
        assert_eq!(
            since.get(7..).unwrap(),
            [&format!("{a}...{b}"), "--", ":(literal)src/[id]"]
        );
        range.mode = CompareMode::Everything;
        range.path = None;
        let everything = words(&range_diff_arguments(&range));
        assert_eq!(everything.get(7..).unwrap(), [a.as_str(), b.as_str(), "--"]);
    }

    #[test]
    fn the_commits_printed_are_read_each_with_its_message_and_its_diff() {
        let (a, b) = ("a".repeat(40), "b".repeat(40));
        let printed =
            format!("\0{a}\0Add it\n\nWhy.\n\0\n\n1\t0\ta.txt\n\ndiff --git a/a.txt b/a.txt\n+a\n\0{b}\0Empty\n\0\n");
        let material = parse_commits(printed.as_bytes());
        assert_eq!(material.commits.len(), 2);
        assert_eq!(material.commits.first().unwrap().message, "Add it\n\nWhy.");
        assert_eq!(
            material.diffs.first().unwrap().text,
            "1\t0\ta.txt\n\ndiff --git a/a.txt b/a.txt\n+a\n"
        );
        assert_eq!(material.diffs.get(1).unwrap().commit, Some(id('b')));
        assert_eq!(material.diffs.get(1).unwrap().text, "");
    }

    #[test]
    fn a_nul_inside_a_diff_stays_in_that_diff() {
        let a = "a".repeat(40);
        let printed = format!("\0{a}\0Add it\n\0\n+one\0two\n");
        let material = parse_commits(printed.as_bytes());
        assert_eq!(material.commits.len(), 1);
        assert_eq!(material.diffs.first().unwrap().text, "+one\0two\n");
    }

    #[test]
    fn the_commits_of_a_range_are_read_and_100_of_them_kept() {
        let a = "a".repeat(40);
        let printed = format!("\0{a}\0A commit\n\n").repeat(101);
        let (commits, has_more) = parse_range_commits(printed.as_bytes());
        assert_eq!(commits.len(), 100);
        assert!(has_more);
        assert_eq!(commits.first().unwrap().message, "A commit");
        let (few, has_more) = parse_range_commits(format!("\0{a}\0One\n").as_bytes());
        assert_eq!((few.len(), has_more), (1, false));
    }
}
