//! The lines that `git blame --porcelain` prints of a file: after the line that names the commit of each, and the
//! details of that commit the first time it is named, the text of the line after a tab.

use model::blame::BlamedLine;

use super::groups::parse_groups;
use crate::GitError;

/// Each line that [`lines_arguments`](super::lines_arguments) blamed, in order: its text as the commit has it, without
/// what ends it, and who last changed it. A commit named again is described only the first time, and its details are
/// those of every line of it.
///
/// # Errors
///
/// When a group or a detail cannot be read.
pub fn parse_lines(output: &[u8]) -> Result<Vec<BlamedLine>, GitError> {
    let blame = parse_groups(output)?;
    let printed = String::from_utf8_lossy(output);
    let texts = printed.split('\n').filter_map(|line| line.strip_prefix('\t'));
    // The porcelain format names the commit of every line before its text, so there is a group for each text.
    Ok(blame
        .groups
        .iter()
        .zip(texts)
        .map(|(group, text)| BlamedLine {
            text: text.strip_suffix('\r').unwrap_or(text).to_owned(),
            blame: blame.line_of(group),
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use model::blame::BlameLine;

    use super::parse_lines;

    #[test]
    fn keeps_the_details_of_a_commit_for_the_lines_after_and_a_line_that_is_empty() {
        let (first, second) = ("a".repeat(40), "b".repeat(40));
        let output = [
            &format!("{first} 4 4 1"),
            "author Ann Lee",
            "author-time 10",
            "summary Add",
            "filename a.rs",
            "\tone\r",
            &format!("{second} 5 5 1"),
            "author Bo",
            "author-time 20",
            "summary Fix",
            "filename a.rs",
            "\t",
            &format!("{first} 6 6 1"),
            "\t\tthree",
            "",
        ]
        .join("\n");
        let lines = parse_lines(output.as_bytes()).unwrap();
        let texts: Vec<&str> = lines.iter().map(|line| line.text.as_str()).collect();
        assert_eq!(texts, ["one", "", "\tthree"]);
        let authors: Vec<&str> = lines
            .iter()
            .map(|line| match &line.blame {
                Some(BlameLine::Committed(commit)) => commit.author.as_str(),
                other => panic!("not a committed line: {other:?}"),
            })
            .collect();
        assert_eq!(authors, ["Ann Lee", "Bo", "Ann Lee"]);
    }
}
