//! The staged files as `git diff --cached --raw -z` lists them, and the changes of one file as `git diff --unified=0`
//! prints them.

use model::fixup::{ChangeLines, LineChanges, StagedChange, WholeFile};

use crate::GitError;
use crate::read::fields::unexpected;

/// What is being read, for the errors.
const WHAT: &str = "the staged changes";

/// The modes of a file with lines: a plain file, and one that can be run.
const FILE_MODES: [&str; 2] = ["100644", "100755"];

/// The staged files that `git diff --cached --raw -z --no-abbrev --no-renames` listed, each with why it has no changes
/// of lines to look for, or none when it is a file modified with its mode as it was.
///
/// # Errors
///
/// When a file is not listed as git lists them.
pub fn parse_staged_files(output: &[u8]) -> Result<Vec<(String, Option<WholeFile>)>, GitError> {
    let text = String::from_utf8_lossy(output);
    let mut fields = text.split('\0').filter(|field| !field.is_empty());
    let mut files = Vec::new();
    while let Some(described) = fields.next() {
        let path = fields.next().ok_or_else(|| unexpected(WHAT, described))?;
        let words: Vec<&str> = described.trim_start_matches(':').split(' ').collect();
        let (Some(old_mode), Some(new_mode), Some(status)) = (words.first(), words.get(1), words.get(4)) else {
            return Err(unexpected(WHAT, described));
        };
        let whole = match *status {
            "A" => Some(WholeFile::Added),
            "D" => Some(WholeFile::Deleted),
            "M" if old_mode == new_mode && FILE_MODES.contains(old_mode) => None,
            _ => Some(WholeFile::Other), // A mode or a type that changed, a submodule: nothing to go by.
        };
        files.push((path.to_owned(), whole));
    }
    Ok(files)
}

/// The changes of one file as `git diff --unified=0` printed them, with no blame yet; or that the file is binary, or
/// has no change of lines.
///
/// # Errors
///
/// When a line is neither of the head of the diff, nor a `@@` line, nor a line of a change.
pub fn parse_changes(output: &[u8]) -> Result<Result<LineChanges, WholeFile>, GitError> {
    let mut lines = LineChanges::default();
    for line in output.split_inclusive(|byte| *byte == b'\n') {
        if let Some(change) = lines.changes.last_mut()
            && !line.starts_with(b"@@ ")
        {
            if !matches!(line.first(), Some(b'-' | b'+' | b'\\')) {
                return Err(unexpected(WHAT, &String::from_utf8_lossy(line)));
            }
            change.lines.extend_from_slice(line);
        } else if line.starts_with(b"@@ ") {
            lines.changes.push(StagedChange {
                place: place(line)?,
                ..StagedChange::default()
            });
        } else if line.starts_with(b"Binary files ") || line.starts_with(b"GIT binary patch") {
            return Ok(Err(WholeFile::Binary));
        } else if [&b"diff --git "[..], b"--- ", b"+++ "]
            .iter()
            .any(|start| line.starts_with(start))
        {
            lines.head.extend_from_slice(line);
        }
        // The other lines of the head, `index` and the modes, are not needed to apply a change.
    }
    if lines.changes.is_empty() {
        return Ok(Err(WholeFile::Other));
    }
    Ok(Ok(lines))
}

/// Where a change is, from its `@@ -<start>[,<count>] +<start>[,<count>] @@` line: a count left out is 1.
fn place(line: &[u8]) -> Result<ChangeLines, GitError> {
    let text = String::from_utf8_lossy(line);
    let wrong = || unexpected(WHAT, text.trim_end());
    let mut words = text.split(' ').skip(1);
    let mut side = |mark: char| -> Result<(usize, usize), GitError> {
        let word = words
            .next()
            .and_then(|word| word.strip_prefix(mark))
            .ok_or_else(wrong)?;
        let (start, count) = word.split_once(',').unwrap_or((word, "1"));
        Ok((start.parse().map_err(|_| wrong())?, count.parse().map_err(|_| wrong())?))
    };
    let (old_start, old_count) = side('-')?;
    let (new_start, new_count) = side('+')?;
    Ok(ChangeLines {
        old_start,
        old_count,
        new_start,
        new_count,
    })
}

#[cfg(test)]
mod tests {
    use super::{parse_changes, parse_staged_files};
    use model::fixup::WholeFile;

    #[test]
    fn reads_the_staged_files_and_what_each_is() {
        let hash = "a".repeat(40);
        let zeros = "0".repeat(40);
        let output = format!(
            ":100644 100644 {hash} {hash} M\0a b.txt\0:000000 100644 {zeros} {hash} A\0new.txt\0:100644 000000 {hash} \
             {zeros} D\0gone.txt\0:100644 100755 {hash} {hash} M\0run.sh\0:160000 160000 {hash} {hash} M\0module\0"
        );
        let files = parse_staged_files(output.as_bytes()).unwrap();
        assert_eq!(
            files,
            [
                (String::from("a b.txt"), None),
                (String::from("new.txt"), Some(WholeFile::Added)),
                (String::from("gone.txt"), Some(WholeFile::Deleted)),
                (String::from("run.sh"), Some(WholeFile::Other)),
                (String::from("module"), Some(WholeFile::Other)),
            ]
        );
    }

    #[test]
    fn reads_the_changes_of_a_file_with_their_places_and_lines() {
        let output =
            b"diff --git a/f b/f\nindex a7bc997..a9d058a 100644\n--- a/f\n+++ b/f\n@@ -2 +2 @@ a\n-B\n+B2\n@@ \
                       -4,0 +5,2 @@ d\n+e\n+f\n\\ No newline at end of file\n";
        let lines = parse_changes(output).unwrap().unwrap();
        assert_eq!(lines.head, b"diff --git a/f b/f\n--- a/f\n+++ b/f\n");
        assert_eq!(lines.changes.len(), 2);
        let first = lines.changes[0].place;
        assert_eq!(
            (first.old_start, first.old_count, first.new_start, first.new_count),
            (2, 1, 2, 1)
        );
        let second = lines.changes[1].place;
        assert_eq!(
            (second.old_start, second.old_count, second.new_start, second.new_count),
            (4, 0, 5, 2)
        );
        assert_eq!(lines.changes[1].lines, b"+e\n+f\n\\ No newline at end of file\n");
    }

    #[test]
    fn a_binary_file_has_no_changes() {
        let output = b"diff --git a/l.png b/l.png\nindex 1..2 100644\nBinary files a/l.png and b/l.png differ\n";
        assert_eq!(parse_changes(output).unwrap(), Err(WholeFile::Binary));
    }
}
