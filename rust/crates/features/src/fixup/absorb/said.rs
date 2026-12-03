//! What an absorb says: its title, what goes where and what stays, the commands, and what it says once it ran.

use std::fmt::Write;

use model::contract::{RUNS, Step};
use model::fixup::{AbsorbTarget, Absorption, ChangeLines, StagedContent, StagedLines, Staying};

/// How many of the changes that stay are listed, before the rest is counted.
const MOST_STAYING: usize = 10;

/// `1 commit`, `3 commits`.
fn commits(count: usize) -> String {
    match count {
        1 => String::from("1 commit"),
        count => format!("{count} commits"),
    }
}

/// How many changes are absorbed.
fn absorbed_count(absorption: &Absorption) -> usize {
    absorption.targets.iter().map(|target| target.changes.len()).sum()
}

/// *Absorb 3 of 4 staged changes into 2 commits*, or *Absorb the staged change into `<short>`* for one change of
/// one.
pub(super) fn title(absorption: &Absorption) -> String {
    let absorbed = absorbed_count(absorption);
    let all = absorbed + absorption.staying.len();
    match (absorption.targets.as_slice(), all) {
        ([target], 1) => format!("Absorb the staged change into {}", target.commit.id.short()),
        (targets, all) => format!(
            "Absorb {absorbed} of {all} staged changes into {}",
            commits(targets.len())
        ),
    }
}

/// What is said when no change has a commit to go to, with the reason when all stay for one.
pub(super) fn nothing_to_absorb(absorption: &Absorption) -> String {
    let mut said = String::from("No staged change has one commit not pushed that last changed its lines.");
    let mut reasons: Vec<_> = absorption.staying.iter().map(|staying| staying.reason).collect();
    reasons.sort_unstable();
    reasons.dedup();
    if let [reason] = reasons.as_slice() {
        let words = reason.words();
        let mut letters = words.chars();
        if let Some(first) = letters.next() {
            let _ = write!(said, " {}{}.", first.to_uppercase(), letters.as_str());
        }
    }
    said
}

/// What is said once the absorb ran.
pub(super) fn absorbed(absorption: &Absorption) -> String {
    let changes = match absorbed_count(absorption) {
        1 => String::from("1 change"),
        count => format!("{count} changes"),
    };
    let fixups = match absorption.targets.len() {
        1 => String::from("1 fixup commit"),
        count => format!("{count} fixup commits"),
    };
    let mut said = format!("Absorbed {changes} into {fixups}.");
    match absorption.staying.len() {
        0 => {}
        1 => said.push_str(" 1 stays staged."),
        count => {
            let _ = write!(said, " {count} stay staged.");
        }
    }
    said
}

/// What the question says under its title: a line for each commit with its changes, what stays and why, what a fixup
/// commit is, and the commands as the log writes them.
pub(super) fn detail(staged: &StagedLines, absorption: &Absorption, (steps, put_back): (&[Step], &Step)) -> String {
    let mut lines: Vec<String> = absorption
        .targets
        .iter()
        .map(|target| target_line(staged, target))
        .collect();
    if !absorption.staying.is_empty() {
        lines.push(String::from("Stay staged:"));
        lines.extend(
            absorption
                .staying
                .iter()
                .take(MOST_STAYING)
                .map(|staying| staying_line(staged, staying)),
        );
        let more = absorption.staying.len().saturating_sub(MOST_STAYING);
        if more > 0 {
            lines.push(format!("and {more} more"));
        }
    }
    lines.push(String::from(
        "Each is committed as a fixup of its commit. No commit is rewritten until the fixups are squashed in.",
    ));
    lines.push(String::from(RUNS));
    lines.extend(steps.iter().chain([put_back]).map(Step::log_line));
    lines.join("\n")
}

/// `<short> <subject>: <file> line 12, lines 30–31; <file> line 4`.
fn target_line(staged: &StagedLines, target: &AbsorbTarget) -> String {
    let mut files: Vec<(usize, Vec<String>)> = Vec::new();
    for place in &target.changes {
        let Some(lines) = change_lines(staged, place.file, place.change) else {
            continue;
        };
        match files.last_mut() {
            Some((file, places)) if *file == place.file => places.push(place_words(lines)),
            _ => files.push((place.file, vec![place_words(lines)])),
        }
    }
    let files: Vec<String> = files
        .iter()
        .map(|(file, places)| format!("{} {}", path(staged, *file), places.join(", ")))
        .collect();
    format!(
        "{} {}: {}",
        target.commit.id.short(),
        target.commit.subject,
        files.join("; ")
    )
}

/// `<file> line 12: <reason>`, or `<file>: <reason>` for a file that stays whole.
fn staying_line(staged: &StagedLines, staying: &Staying) -> String {
    let place = staying
        .change
        .and_then(|change| change_lines(staged, staying.file, change))
        .map(|lines| format!(" {}", place_words(lines)))
        .unwrap_or_default();
    format!("{}{place}: {}", path(staged, staying.file), staying.reason.words())
}

/// The path of a staged file, by its place.
fn path(staged: &StagedLines, file: usize) -> &str {
    staged.files.get(file).map_or("", |file| file.path.as_str())
}

/// Where a change is, by the places of its file and of itself.
fn change_lines(staged: &StagedLines, file: usize, change: usize) -> Option<ChangeLines> {
    match &staged.files.get(file)?.content {
        StagedContent::Lines(lines) => lines.changes.get(change).map(|change| change.place),
        StagedContent::Whole(_) => None,
    }
}

/// *line 12*, *lines 30–31*, as the staged file numbers them, or *a removal at line 12* for lines only removed.
fn place_words(lines: ChangeLines) -> String {
    match lines.new_count {
        0 => format!("a removal at line {}", lines.new_start + 1),
        1 => format!("line {}", lines.new_start),
        count => format!("lines {}–{}", lines.new_start, lines.new_start + count - 1),
    }
}
