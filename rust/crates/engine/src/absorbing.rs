//! The reads of an absorb and of the squash of its fixups: what is staged with who last changed its lines, and the
//! commits not pushed (`fixup.read-staged-lines`, `fixup.read-unpushed-line`).

use git::read::fixup::{
    StagedLinesRequest, UnpushedLineRequest, read_staged_lines, read_unpushed_line, staged_files_arguments,
    unpushed_line_arguments,
};
use git::{Git, GitError};
use model::contract::{Answer, Query};

/// What the read of the staged changes runs, as the log writes it.
const STAGED_LINES_READS: &str = "git write-tree, git diff --cached --unified=0 HEAD -- <file>, git blame --porcelain \
                                  -L <first>,<last> HEAD -- <file>";

/// The answer of [`Query::StagedLines`] or [`Query::UnpushedLine`], read now.
pub(crate) fn answer(git: &Git, query: &Query) -> Result<Answer, GitError> {
    match query {
        Query::StagedLines => {
            read_staged_lines(git, &StagedLinesRequest).map(|staged| Answer::StagedLines(Box::new(staged)))
        }
        _ => read_unpushed_line(git, &UnpushedLineRequest).map(Answer::Commits), // Only these two come here.
    }
}

/// The commands of the reads a rewrite makes before it runs, as the log writes them at the debug level: these two, and
/// those of the branches of a stack.
pub(crate) fn describe(query: &Query) -> String {
    let line = || git::command_line(&unpushed_line_arguments(&UnpushedLineRequest));
    match query {
        Query::StagedLines => {
            let files = git::command_line(&staged_files_arguments());
            format!("{}, {files}, {STAGED_LINES_READS}", line())
        }
        Query::UnpushedLine => line(),
        _ => crate::stacking::describe(query), // The version of git and the branches of a stack.
    }
}
