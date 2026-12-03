//! A step run as it prints: what git and what it starts write, on either output, is given as it comes, and the step
//! leads the processes it starts, so that they can be ended together (`bisect.run`, `log.record`).

use std::ffi::OsStr;
use std::io::Read;
use std::process::Child;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread;
use std::time::{Duration, Instant};

use super::{CANCEL_CHECK, Git, PART, command_line, spawn};
use crate::error::GitError;

/// How long what was printed is still read once git ended, from what it started and left running with its outputs.
const LAST_PRINTED_FOR: Duration = Duration::from_millis(300);

/// Who is told what a step run as it prints does.
pub struct StepWatch<'a> {
    /// Told the number of the process of git once it started: on Linux and macOS it leads a process group of its own.
    pub started: &'a mut dyn FnMut(u32),
    /// Given what was printed, on either output, a part at a time as it comes.
    pub printed: &'a mut dyn FnMut(&[u8]),
    /// Asked to end what git started, when the step is cancelled; git itself is killed after it.
    pub end: &'a mut dyn FnMut(),
}

impl Git {
    /// Runs a step of a plan and gives what it prints, on its output and on its error output, to `watch` as it comes,
    /// in place of gathering it; it reads nothing on its standard input. Git leads the processes it starts, so that
    /// `watch` can end them all when the step is cancelled. Its exit code is returned, none when a signal ended it.
    ///
    /// # Errors
    ///
    /// When git cannot be started or is cancelled. A step that fails is not an error here: its exit code says so.
    pub fn run_step_as_printed<Argument: AsRef<OsStr>>(
        &self,
        arguments: &[Argument],
        watch: &mut StepWatch<'_>,
    ) -> Result<Option<i32>, GitError> {
        let line = command_line(arguments);
        let mut command = self.command(arguments);
        lead_a_group(&mut command);
        let mut child = spawn(command, &line)?;
        (watch.started)(child.id());
        drop(child.stdin.take());
        let (sender, parts) = mpsc::channel();
        forward(child.stdout.take(), sender.clone());
        forward(child.stderr.take(), sender);
        let mut exited: Option<Instant> = None;
        loop {
            if self.cancel.is_cancelled() {
                (watch.end)();
                let _ = child.kill();
                let _ = child.wait();
                return Err(GitError::Cancelled { command: line });
            }
            match parts.recv_timeout(CANCEL_CHECK) {
                Ok(part) => (watch.printed)(&part),
                Err(RecvTimeoutError::Disconnected) => break,
                Err(RecvTimeoutError::Timeout) => {
                    if has_ended_long_enough(&mut child, &mut exited) {
                        break;
                    }
                }
            }
        }
        take_rest(&parts, watch);
        self.wait(&mut child, &line).map(|status| status.code())
    }
}

/// Whether git ended [`LAST_PRINTED_FOR`] ago: what it started may hold its outputs open long after.
fn has_ended_long_enough(child: &mut Child, exited: &mut Option<Instant>) -> bool {
    if exited.is_none() && matches!(child.try_wait(), Ok(Some(_))) {
        *exited = Some(Instant::now());
    }
    exited.is_some_and(|since| since.elapsed() >= LAST_PRINTED_FOR)
}

/// Gives what was printed and not yet given.
fn take_rest(parts: &Receiver<Vec<u8>>, watch: &mut StepWatch<'_>) {
    while let Ok(part) = parts.try_recv() {
        (watch.printed)(&part);
    }
}

/// Reads what a pipe gives on a thread of its own, and sends it a part at a time as it comes.
pub(super) fn forward(pipe: Option<impl Read + Send + 'static>, sender: Sender<Vec<u8>>) {
    let _reader = thread::spawn(move || {
        let Some(mut pipe) = pipe else {
            return;
        };
        let mut buffer = vec![0; PART];
        loop {
            match pipe.read(&mut buffer) {
                Ok(0) | Err(_) => return,
                Ok(length) => {
                    let part = buffer.get(..length).unwrap_or_default().to_vec();
                    if sender.send(part).is_err() {
                        return;
                    }
                }
            }
        }
    });
}

/// On Linux and macOS, the process leads a group of its own, which what it starts is in.
#[cfg(unix)]
fn lead_a_group(command: &mut std::process::Command) {
    use std::os::unix::process::CommandExt;
    let _ = command.process_group(0);
}

/// On Windows the processes are held together by a job object, which whoever is told the process started makes.
#[cfg(not(unix))]
fn lead_a_group(_command: &mut std::process::Command) {}
