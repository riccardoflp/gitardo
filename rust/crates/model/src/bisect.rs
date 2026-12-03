//! A bisect under way: the commits marked so far, and how many can still be the first bad one.

use crate::CommitId;

/// A bisect under way, as git keeps it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Bisect {
    /// The commit marked bad, if one is.
    pub bad: Option<CommitId>,
    /// The commits marked good.
    pub good: Vec<CommitId>,
    /// The commits skipped, which cannot be tested.
    pub skipped: Vec<CommitId>,
    /// How many commits can still be the first bad one: those the bad commit reaches and no good commit reaches, the
    /// bad one included. None until a bad commit and a good one are marked.
    pub remaining: Option<u32>,
}

/// Why a task of the repository cannot be the test of a bisect.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NotATest {
    /// Gitardo lists the task and does not run it, for this reason.
    NotRunnable(crate::tasks::NotRunnable),
    /// It is a background task, which never ends.
    Background,
    /// It runs other tasks first (`dependsOn`).
    DependsOnOthers,
    /// It sets an environment or a shell of its own (`options.env`, `options.shell`).
    OwnEnvironment,
    /// It has no command.
    NoCommand,
}

impl NotATest {
    /// The reason, as a sentence for the user.
    #[must_use]
    pub fn said(&self) -> String {
        match self {
            NotATest::NotRunnable(why) => why.said(),
            NotATest::Background => String::from("A background task never ends, so it cannot be a test."),
            NotATest::DependsOnOthers => {
                String::from("It runs other tasks first, which the test of a bisect does not.")
            }
            NotATest::OwnEnvironment => {
                String::from("It sets an environment or a shell of its own, which the test of a bisect does not get.")
            }
            NotATest::NoCommand => String::from("It has no command to run."),
        }
    }
}

/// The command a task of the repository runs as the test of a bisect, a line of `sh`: the command line of a `shell`
/// task as a POSIX shell gets it, the command and the arguments of a `process` task each quoted where it must be, run
/// from the folder of the task when that is not the top folder of the worktree. A task Gitardo does not run, a
/// background task, one that runs others first, one with an environment or a shell of its own and one with no command
/// are not tests, each for its reason.
///
/// Feature: bisect.test-of-task
///
/// # Errors
///
/// Why the task cannot be a test.
pub fn test_of_task(task: &crate::tasks::Task, worktree: &std::path::Path) -> Result<String, NotATest> {
    if let Some(why) = task.not_runnable() {
        return Err(NotATest::NotRunnable(why));
    }
    if task.background.is_some() {
        return Err(NotATest::Background);
    }
    if !task.depends_on.is_empty() {
        return Err(NotATest::DependsOnOthers);
    }
    if !task.environment.is_empty() || task.shell.is_some() {
        return Err(NotATest::OwnEnvironment);
    }
    let start = crate::tasks::task_start(task, "sh").ok_or(NotATest::NoCommand)?;
    let line = match task.kind {
        // The shell of the start is `sh`, given `-c` and the command line.
        crate::tasks::TaskKind::Shell => start.arguments.last().cloned().unwrap_or_default(),
        crate::tasks::TaskKind::Process | crate::tasks::TaskKind::Other(_) => {
            let words: Vec<String> = std::iter::once(&start.program)
                .chain(&start.arguments)
                .map(|word| quoted_for_shell(word))
                .collect();
            words.join(" ")
        }
    };
    if line.trim().is_empty() {
        return Err(NotATest::NoCommand);
    }
    if task.folder == worktree {
        return Ok(line);
    }
    Ok(format!(
        "cd {} && {line}",
        single_quoted(&task.folder.to_string_lossy())
    ))
}

/// A word as a POSIX shell reads it back whole: as it is when it holds only letters, digits and `-_./=:@%+,`, in
/// single quotes otherwise.
fn quoted_for_shell(word: &str) -> String {
    let is_plain = !word.is_empty()
        && word
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || "-_./=:@%+,".contains(character));
    if is_plain { word.to_owned() } else { single_quoted(word) }
}

/// A word in the single quotes of a POSIX shell, which leave everything in it as written.
fn single_quoted(word: &str) -> String {
    format!("'{}'", word.replace('\'', "'\\''"))
}

/// The arguments of `git bisect run` for a command of the user's, a line of a shell: `bisect run sh -c <command>`.
/// Git runs what follows `run` through its own shell, each word quoted, so the line is given whole to `sh`.
#[must_use]
pub fn run_arguments(command: &str) -> [String; 5] {
    ["bisect", "run", "sh", "-c", command].map(str::to_owned)
}

/// Whether the arguments of a git step are those of a `git bisect run`, which the engine runs as it prints.
#[must_use]
pub fn is_run<Argument: AsRef<std::ffi::OsStr>>(arguments: &[Argument]) -> bool {
    let mut words = arguments.iter().map(AsRef::as_ref);
    words.next() == Some(std::ffi::OsStr::new("bisect")) && words.next() == Some(std::ffi::OsStr::new("run"))
}

#[cfg(test)]
#[allow(non_snake_case, reason = "tests are named <feature>__<what they check>")]
mod tests {
    use std::path::{Path, PathBuf};

    use super::{NotATest, is_run, run_arguments, test_of_task};
    use crate::tasks::{Background, NotRunnable, Task, TaskKind, TaskReference, Word};

    fn task(kind: TaskKind, command: &str, arguments: &[&str]) -> Task {
        Task {
            kind,
            command: Some(Word::plain(command)),
            arguments: arguments.iter().map(|argument| Word::plain(argument)).collect(),
            ..Task::named(TaskReference::workspace("test"), PathBuf::from("/work/repo"))
        }
    }

    #[test]
    fn bisect_test_of_task__a_shell_task_is_its_command_line_and_a_process_task_its_words_quoted() {
        let worktree = Path::new("/work/repo");
        let shell = task(TaskKind::Shell, "npm run build", &[]);
        assert_eq!(test_of_task(&shell, worktree).unwrap(), "npm run build");
        let process = task(TaskKind::Process, "cargo", &["test", "--name=a b"]);
        assert_eq!(test_of_task(&process, worktree).unwrap(), "cargo test '--name=a b'");
        let quote = task(TaskKind::Process, "echo", &["it's"]);
        assert_eq!(test_of_task(&quote, worktree).unwrap(), "echo 'it'\\''s'");
    }

    #[test]
    fn bisect_test_of_task__a_task_of_another_folder_runs_from_it() {
        let mut inside = task(TaskKind::Shell, "npm test", &[]);
        inside.folder = PathBuf::from("/work/repo/app");
        assert_eq!(
            test_of_task(&inside, Path::new("/work/repo")).unwrap(),
            "cd '/work/repo/app' && npm test"
        );
    }

    #[test]
    fn bisect_test_of_task__a_task_that_cannot_be_a_test_says_why() {
        let worktree = Path::new("/work/repo");
        let mut background = task(TaskKind::Shell, "npm run watch", &[]);
        background.background = Some(Background {
            begins_pattern: None,
            ends_pattern: None,
        });
        assert_eq!(test_of_task(&background, worktree), Err(NotATest::Background));
        let mut depends = task(TaskKind::Shell, "npm test", &[]);
        depends.depends_on = vec![TaskReference::workspace("build")];
        assert_eq!(test_of_task(&depends, worktree), Err(NotATest::DependsOnOthers));
        let mut environment = task(TaskKind::Shell, "npm test", &[]);
        environment.environment = vec![(String::from("CI"), String::from("1"))];
        assert_eq!(test_of_task(&environment, worktree), Err(NotATest::OwnEnvironment));
        let none = Task::named(TaskReference::workspace("all"), PathBuf::from("/work/repo"));
        assert_eq!(test_of_task(&none, worktree), Err(NotATest::NoCommand));
        let cargo = task(TaskKind::Other(String::from("cargo")), "test", &[]);
        let why = test_of_task(&cargo, worktree).unwrap_err();
        assert_eq!(
            why,
            NotATest::NotRunnable(NotRunnable::OtherKind(String::from("cargo")))
        );
        assert_eq!(why.said(), "This kind of task runs in VS Code only.");
        assert_eq!(
            NotATest::Background.said(),
            "A background task never ends, so it cannot be a test."
        );
    }

    #[test]
    fn the_arguments_of_a_run_give_the_command_whole_to_sh_and_are_known_as_a_run() {
        let arguments = run_arguments("make test");
        assert_eq!(arguments, ["bisect", "run", "sh", "-c", "make test"]);
        assert!(is_run(&arguments));
        assert!(!is_run(&["bisect", "good"]));
        assert!(!is_run(&["bisect"]));
    }
}
