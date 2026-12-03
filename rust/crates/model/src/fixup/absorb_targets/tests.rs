use super::{ChangePlace, StayReason, absorb_targets};
use crate::CommitId;
use crate::Timestamp;
use crate::commit::Commit;
use crate::fixup::{
    ChangeBlame, ChangeLines, LineChanges, StagedChange, StagedContent, StagedFile, StagedLines, WholeFile,
};

/// A commit named by one letter.
fn id(letter: char) -> CommitId {
    CommitId::parse(&letter.to_string().repeat(40)).unwrap()
}

/// The line of commits not pushed, newest first: `c`, `b`, `a`.
fn line() -> Vec<Commit> {
    ['c', 'b', 'a']
        .into_iter()
        .map(|letter| Commit {
            id: id(letter),
            parents: Vec::new(),
            author_name: String::new(),
            author_email: String::new(),
            author_date: Timestamp(0),
            subject: format!("Commit {letter}"),
        })
        .collect()
}

/// A change that removes lines of these commits, with these commits beside it.
fn removal(removed: &[char], before: Option<char>, after: Option<char>) -> StagedChange {
    StagedChange {
        place: ChangeLines {
            old_start: 2,
            old_count: removed.len().max(1),
            new_start: 2,
            new_count: 1,
        },
        lines: Vec::new(),
        blame: ChangeBlame {
            removed: removed.iter().copied().map(id).collect(),
            before: before.map(id),
            after: after.map(id),
        },
    }
}

/// A change that only adds lines, between the lines of these commits.
fn addition(before: Option<char>, after: Option<char>) -> StagedChange {
    StagedChange {
        place: ChangeLines {
            old_start: 2,
            old_count: 0,
            new_start: 3,
            new_count: 1,
        },
        lines: Vec::new(),
        blame: ChangeBlame {
            removed: Vec::new(),
            before: before.map(id),
            after: after.map(id),
        },
    }
}

/// One file with these changes.
fn file(path: &str, changes: Vec<StagedChange>) -> StagedFile {
    StagedFile {
        path: path.to_owned(),
        content: StagedContent::Lines(LineChanges {
            head: Vec::new(),
            changes,
        }),
    }
}

/// What is staged: these files, over the line `c`, `b`, `a`.
fn staged(files: Vec<StagedFile>) -> StagedLines {
    StagedLines {
        head: Some(id('c')),
        tree: String::from("tree"),
        line: line(),
        files,
    }
}

/// Where one change goes, or why it stays.
fn decided(change: StagedChange) -> Result<CommitId, StayReason> {
    let absorption = absorb_targets(&staged(vec![file("a.txt", vec![change])]));
    match (absorption.targets.first(), absorption.staying.first()) {
        (Some(target), None) => Ok(target.commit.id.clone()),
        (None, Some(staying)) => Err(staying.reason),
        other => panic!("one change is decided once: {other:?}"),
    }
}

#[test]
fn fixup_absorb_targets__lines_of_one_commit_of_the_line_go_to_it() {
    let mut change = removal(&['b'], Some('e'), Some('e'));
    change.place.old_count = 2;
    assert_eq!(decided(change), Ok(id('b')));
}

#[test]
fn fixup_absorb_targets__lines_of_two_commits_stay() {
    assert_eq!(
        decided(removal(&['b', 'a'], None, None)),
        Err(StayReason::SeveralCommits)
    );
}

#[test]
fn fixup_absorb_targets__a_line_of_a_commit_out_of_the_line_stays() {
    assert_eq!(decided(removal(&['e'], Some('b'), None)), Err(StayReason::NotInLine));
}

#[test]
fn fixup_absorb_targets__beside_a_later_commit_it_stays_and_beside_an_earlier_one_it_goes() {
    assert_eq!(decided(removal(&['b'], Some('c'), None)), Err(StayReason::BesideLater));
    assert_eq!(decided(removal(&['b'], None, Some('c'))), Err(StayReason::BesideLater));
    assert_eq!(decided(removal(&['b'], Some('a'), Some('b'))), Ok(id('b')));
}

#[test]
fn fixup_absorb_targets__lines_added_between_a_commit_of_the_line_and_a_pushed_one_go_to_the_first() {
    assert_eq!(decided(addition(Some('a'), Some('e'))), Ok(id('a')));
    assert_eq!(decided(addition(Some('e'), Some('a'))), Ok(id('a')));
    assert_eq!(decided(addition(Some('a'), Some('a'))), Ok(id('a')));
    assert_eq!(decided(addition(None, Some('c'))), Ok(id('c')));
    assert_eq!(decided(addition(Some('e'), Some('f'))), Err(StayReason::NotInLine));
}

#[test]
fn fixup_absorb_targets__lines_added_between_two_commits_of_the_line_stay() {
    assert_eq!(decided(addition(Some('a'), Some('b'))), Err(StayReason::SeveralCommits));
}

#[test]
fn fixup_absorb_targets__lines_added_with_no_line_beside_stay() {
    assert_eq!(decided(addition(None, None)), Err(StayReason::NoLineBeside));
    let mut no_blame = removal(&[], None, None);
    no_blame.blame.removed.clear();
    assert_eq!(decided(no_blame), Err(StayReason::NoLineBeside));
}

#[test]
fn fixup_absorb_targets__a_file_staged_whole_stays_with_its_reason() {
    let whole = |path: &str, whole| StagedFile {
        path: path.to_owned(),
        content: StagedContent::Whole(whole),
    };
    let absorption = absorb_targets(&staged(vec![
        whole("new.txt", WholeFile::Added),
        whole("gone.txt", WholeFile::Deleted),
        whole("logo.png", WholeFile::Binary),
        whole("run.sh", WholeFile::Other),
    ]));
    let reasons: Vec<StayReason> = absorption.staying.iter().map(|staying| staying.reason).collect();
    assert_eq!(
        reasons,
        [
            StayReason::NewFile,
            StayReason::DeletedFile,
            StayReason::BinaryFile,
            StayReason::NotLines
        ]
    );
    assert!(absorption.staying.iter().all(|staying| staying.change.is_none()));
    assert_eq!(absorption.targets.len(), 0);
}

#[test]
fn fixup_absorb_targets__the_targets_are_oldest_first_whatever_the_order_of_the_files() {
    let absorption = absorb_targets(&staged(vec![
        file("a.txt", vec![removal(&['c'], None, None), removal(&['a'], None, None)]),
        file("b.txt", vec![removal(&['a'], None, None)]),
    ]));
    let commits: Vec<&CommitId> = absorption.targets.iter().map(|target| &target.commit.id).collect();
    assert_eq!(commits, [&id('a'), &id('c')]);
    assert_eq!(
        absorption.targets[0].changes,
        [ChangePlace { file: 0, change: 1 }, ChangePlace { file: 1, change: 0 }]
    );
    assert_eq!(StayReason::SeveralCommits.words(), "its lines are of several commits");
}
