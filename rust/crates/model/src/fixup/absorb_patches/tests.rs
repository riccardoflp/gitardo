use super::absorb_patches;
use crate::CommitId;
use crate::Timestamp;
use crate::commit::Commit;
use crate::fixup::{
    AbsorbTarget, Absorption, ChangeBlame, ChangeLines, ChangePlace, LineChanges, StagedChange, StagedContent,
    StagedFile, StagedLines,
};

/// A commit named by one letter.
fn commit(letter: char) -> Commit {
    Commit {
        id: CommitId::parse(&letter.to_string().repeat(40)).unwrap(),
        parents: Vec::new(),
        author_name: String::new(),
        author_email: String::new(),
        author_date: Timestamp(0),
        subject: String::new(),
    }
}

/// A change at a place, `(old start, old count, new start, new count)`, with its lines.
fn change(place: (usize, usize, usize, usize), lines: &[u8]) -> StagedChange {
    StagedChange {
        place: ChangeLines {
            old_start: place.0,
            old_count: place.1,
            new_start: place.2,
            new_count: place.3,
        },
        lines: lines.to_vec(),
        blame: ChangeBlame::default(),
    }
}

/// A file headed as git heads its diff, with its changes.
fn file(path: &str, changes: Vec<StagedChange>) -> StagedFile {
    StagedFile {
        path: path.to_owned(),
        content: StagedContent::Lines(LineChanges {
            head: format!("diff --git a/{path} b/{path}\n--- a/{path}\n+++ b/{path}\n").into_bytes(),
            changes,
        }),
    }
}

/// What is staged in these files.
fn staged(files: Vec<StagedFile>) -> StagedLines {
    StagedLines {
        files,
        ..StagedLines::default()
    }
}

/// A target with the changes at these places, `(file, change)`.
fn target(letter: char, places: &[(usize, usize)]) -> AbsorbTarget {
    AbsorbTarget {
        commit: commit(letter),
        changes: places
            .iter()
            .map(|(file, change)| ChangePlace {
                file: *file,
                change: *change,
            })
            .collect(),
    }
}

/// The patches of these targets, as text.
fn patches(staged: &StagedLines, targets: Vec<AbsorbTarget>) -> Vec<String> {
    let absorption = Absorption {
        targets,
        staying: Vec::new(),
    };
    absorb_patches(staged, &absorption)
        .into_iter()
        .map(|patch| String::from_utf8(patch).unwrap())
        .collect()
}

/// Three changes of one file: two lines for one at line 2, a line added after line 5, a line removed at line 9.
fn three_changes() -> StagedLines {
    staged(vec![file(
        "a.txt",
        vec![
            change((2, 1, 2, 2), b"-two\n+2\n+2 and a half\n"),
            change((5, 0, 7, 1), b"+new\n"),
            change((9, 1, 10, 0), b"-nine\n"),
        ],
    )])
}

#[test]
fn fixup_absorb_patches__one_change_is_headed_and_written_as_git_printed_it() {
    let staged = staged(vec![file("a.txt", vec![change((2, 1, 2, 1), b"-two\n+2\n")])]);
    assert_eq!(
        patches(&staged, vec![target('a', &[(0, 0)])]),
        ["diff --git a/a.txt b/a.txt\n--- a/a.txt\n+++ b/a.txt\n@@ -2,1 +2,1 @@\n-two\n+2\n"]
    );
}

#[test]
fn fixup_absorb_patches__a_later_patch_is_moved_by_what_the_ones_before_it_added() {
    let made = patches(
        &three_changes(),
        vec![target('a', &[(0, 0), (0, 2)]), target('b', &[(0, 1)])],
    );
    // The first patch leaves out the line added in the middle: its last change is one line higher in the new file.
    assert!(made[0].contains("@@ -2,1 +2,2 @@\n"), "{}", made[0]);
    assert!(made[0].contains("@@ -9,1 +9,0 @@\n-nine\n"), "{}", made[0]);
    // The second is applied after the first, which added a line above it.
    assert!(made[1].contains("@@ -6,0 +7,1 @@\n+new\n"), "{}", made[1]);
}

#[test]
fn fixup_absorb_patches__a_change_under_one_that_stays_keeps_its_old_place() {
    let made = patches(&three_changes(), vec![target('a', &[(0, 1)])]);
    assert!(made[0].contains("@@ -5,0 +6,1 @@\n+new\n"), "{}", made[0]);
}

#[test]
fn fixup_absorb_patches__changes_of_two_files_for_one_commit_are_one_patch() {
    let staged = staged(vec![
        file("a.txt", vec![change((1, 1, 1, 1), b"-a\n+A\n")]),
        file("b.txt", vec![change((3, 1, 3, 1), b"-b\n+B\n")]),
    ]);
    let made = patches(&staged, vec![target('a', &[(0, 0), (1, 0)])]);
    assert_eq!(made.len(), 1);
    let (first, second) = (made[0].find("a/a.txt").unwrap(), made[0].find("a/b.txt").unwrap());
    assert!(first < second);
    assert_eq!(made[0].matches("diff --git").count(), 2);
}

#[test]
fn fixup_absorb_patches__a_line_that_is_not_utf8_passes_byte_for_byte() {
    let lines = b"-caf\xe9\r\n+caf\xe8\r\n\\ No newline at end of file\n";
    let staged = staged(vec![file("a.txt", vec![change((1, 1, 1, 1), lines)])]);
    let absorption = Absorption {
        targets: vec![target('a', &[(0, 0)])],
        staying: Vec::new(),
    };
    let patch = absorb_patches(&staged, &absorption).remove(0);
    assert!(patch.ends_with(lines));
}
