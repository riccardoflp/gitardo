//! A step told as it prints (`log.record`): `git bisect run`, whose lines, git's and those of the test it runs, are
//! written under it as they come, and given at once to whoever follows the log; stopped, git and everything the test
//! started are ended together (`bisect.run`).

use std::cell::RefCell;
use std::ffi::OsString;
use std::path::Path;
use std::sync::Arc;

use git::{GitError, StepWatch};
use model::contract::Step;
use system::ProcessTree;

use crate::log::{CommandLog, LogEntry};
use crate::steps::{StepError, StepRunner};

/// Who follows the log while a plan runs: given the lines written so far once a step told as it prints starts, then
/// each line of the step as it is written. The lines given are no longer in the log of the engine.
pub type LogFollower = Arc<dyn Fn(Vec<LogEntry>) + Send + Sync>;

/// The arguments and the folder of a step that is told as it prints: a `git bisect run`.
pub(crate) fn told_as_printed(step: &Step) -> Option<(&[OsString], &Path)> {
    match step {
        Step::Git {
            arguments, directory, ..
        } if model::bisect::is_run(arguments) => Some((arguments, directory)),
        // Every other step says what it printed once it ended.
        _ => None,
    }
}

/// What a step printed and is not a whole line yet, and the last line it wrote.
#[derive(Default)]
struct Printed {
    pending: Vec<u8>,
    last: String,
}

impl Printed {
    /// The whole lines of what was printed so far, the part after the last line feed kept for the next time.
    fn whole_lines(&mut self, part: &[u8]) -> String {
        self.pending.extend_from_slice(part);
        let Some(end) = self.pending.iter().rposition(|byte| *byte == b'\n') else {
            return String::new();
        };
        let lines: Vec<u8> = self.pending.drain(..=end).collect();
        String::from_utf8_lossy(&lines).into_owned()
    }

    /// What is left once the step ended: a last line with no line feed.
    fn rest(&mut self) -> String {
        String::from_utf8_lossy(&std::mem::take(&mut self.pending)).into_owned()
    }
}

impl StepRunner<'_> {
    /// Runs a git step as it prints: whoever follows the log is first given the lines written so far, the line of the
    /// step among them, then each line git and what it runs write, as it comes; without a follower the lines are
    /// written to the log as they come. Cancelled, every process the step started is ended with it. A step that does
    /// not end with exit code 0 failed, and says the last line it wrote.
    pub(crate) fn run_as_printed(&mut self, arguments: &[OsString], directory: &Path) -> Result<String, StepError> {
        let follower = self.follower;
        if let Some(follower) = follower {
            follower(self.log.take());
        }
        let git = self.git.in_directory(directory);
        let (log, clock) = (&mut *self.log, self.clock);
        let mut printed = Printed::default();
        let mut tell = |printed: &mut Printed, lines: &str| {
            let entries = CommandLog::output_entries(clock.now(), lines);
            if let Some(last) = entries.last() {
                printed.last.clone_from(&last.line);
            }
            match follower {
                Some(follower) if !entries.is_empty() => follower(entries),
                _ => log.append(entries),
            }
        };
        let tree: RefCell<Option<ProcessTree>> = RefCell::new(None);
        let ran = git.run_step_as_printed(
            arguments,
            &mut StepWatch {
                // A process whose tree cannot be held is still killed itself when the step is cancelled.
                started: &mut |process| *tree.borrow_mut() = ProcessTree::of(process).ok(),
                printed: &mut |part| {
                    let lines = printed.whole_lines(part);
                    tell(&mut printed, &lines);
                },
                end: &mut || {
                    if let Some(tree) = tree.borrow().as_ref() {
                        // What cannot be ended is left to end on its own: git is killed right after.
                        let _ended = tree.end();
                    }
                },
            },
        );
        let rest = printed.rest();
        tell(&mut printed, &rest);
        match ran {
            Ok(Some(0)) => Ok(String::new()),
            Ok(code) => Err(StepError::Failed(said_at_the_end(&printed.last, code))),
            Err(GitError::Cancelled { .. }) => Err(StepError::Cancelled),
            Err(error) => Err(StepError::Failed(error.to_string())),
        }
    }
}

/// What a step told as it prints says when it failed: the last line it wrote, or how it ended when it wrote none.
fn said_at_the_end(last: &str, code: Option<i32>) -> String {
    if !last.is_empty() {
        return last.to_owned();
    }
    match code {
        Some(code) => format!("It ended with exit code {code}."),
        None => String::from("It was ended by a signal."),
    }
}

#[cfg(test)]
mod tests {
    use super::Printed;

    #[test]
    fn a_line_cut_between_two_parts_is_given_whole_and_the_rest_at_the_end() {
        let mut printed = Printed::default();
        assert_eq!(printed.whole_lines(b"one\ntw"), "one\n");
        assert_eq!(printed.whole_lines(b"o"), "");
        assert_eq!(printed.whole_lines(b"\nthree\nfo"), "two\nthree\n");
        assert_eq!(printed.rest(), "fo");
        assert_eq!(printed.rest(), "");
    }
}
