//! The read of the review of the conflicts (`review.line-blame`): the lines of one version of a conflict, found by its
//! fingerprint in the file as it is now, each with who last changed it in the commit of that version; and the read of
//! the Flow Merge (`merge-view.read-line-blame`): the lines of a version of a file in conflict around a line.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use git::read::blame::{BlameLinesRequest, read_lines};
use git::read::merge_view::{LineBlameRequest, read_line_blame};
use git::read::merge_view::{MergeSides, MergeSidesRequest, read_sides};
use git::read::review::read_operation_commits;
use git::{CancelToken, Git, GitError};
use model::blame::{BlameLine, BlamedLine};
use model::review::{
    BlamePlace, BlamePlaces, BlamePlacesInput, ConflictStretch, ReviewConflict, Version, Versions, blame_places,
};
use protocol::reads::{
    BlameCommitJson, BlamedLineJson, LineBlameJson, LineBlameParams, MergeLineBlameJson, MergeLineBlameParams,
};
use protocol::rpc::ResponseError;
use serde_json::Value;
use text::conflicts::{
    MarkedConflict, RuleConflict, RuleResolutions, RulesInput, fingerprint, parse_markers, resolve_by_rules,
    split_lines,
};

use super::Reading;
use super::files::whitespace;
use crate::session::{git_failure, json};

/// How long the rules may look into the file before its conflicts are left without their stretch, as the review of
/// the conflicts has it.
const TIME_LIMIT: Duration = Duration::from_secs(5);

/// The lines of one version of a conflict, each with who last changed it (`review.line-blame`): where the lines are in
/// the commit of that version is the engine's to find (`review.blame-places`), with one `git blame` for them all
/// (`blame.read-lines`), and a line is given its blame only when the commit has it as the conflict shows it, the
/// spaces at the ends aside. A file with no conflict of that fingerprint answers no line.
pub fn line_blame(reading: &Reading<'_>, params: &LineBlameParams) -> Result<Value, ResponseError> {
    let version = Version::from(params.version);
    let found = placed_conflict(&reading.git, reading.cancel, (&params.path, &params.conflict));
    let Some((conflict, places)) = found.map_err(|error| git_failure(&error))? else {
        return json(&LineBlameJson::default());
    };
    let blamed = match places.of(version) {
        Some(place) => {
            let request = BlameLinesRequest {
                path: PathBuf::from(&params.path),
                first: place.first_line,
                last: place.last_line(),
                whitespace: whitespace(reading),
                revision: place.revision.clone(),
            };
            let lines = read_lines(&reading.git, &request).map_err(|error| git_failure(&error))?;
            Some((place, lines))
        }
        None => None,
    };
    let lines = conflict
        .version_lines(version)
        .unwrap_or_default()
        .iter()
        .enumerate()
        .map(|(index, text)| BlamedLineJson {
            text: text.clone(),
            blame: blamed
                .as_ref()
                .and_then(|(place, lines)| blame_of(place, lines, (index, text))),
        })
        .collect();
    json(&LineBlameJson {
        above: if version == Version::Base {
            0
        } else {
            conflict.lines_above()
        },
        lines,
    })
}

/// The lines of the run a line of a version of a file in conflict is in, each with who last changed it in the commit
/// of that version, as the Merge page of Gitardo Desktop reads them (`merge-view.read-line-blame`).
pub fn merge_line_blame(reading: &Reading<'_>, params: &MergeLineBlameParams) -> Result<Value, ResponseError> {
    let request = LineBlameRequest {
        file: params.path.clone(),
        version: Version::from(params.version),
        line: params.line,
        whitespace: whitespace(reading),
    };
    let read = read_line_blame(&reading.git, &request).map_err(|error| git_failure(&error))?;
    json(&MergeLineBlameJson {
        first: read.first_line,
        lines: read
            .lines
            .into_iter()
            .map(|line| BlamedLineJson {
                text: line.text,
                blame: line.commit.as_deref().map(BlameCommitJson::from),
            })
            .collect(),
    })
}

/// A conflict found again by its fingerprint in a file as it is now, with the stretch the rules found for it and
/// where its lines are in the commits (`review.blame-places`); none when the file has no such conflict.
pub(crate) fn placed_conflict(
    git: &Git,
    cancel: &CancelToken,
    (path, fingerprint): (&str, &str),
) -> Result<Option<(ReviewConflict, BlamePlaces)>, GitError> {
    let request = MergeSidesRequest {
        file: path.to_owned(),
        unsaved: None,
    };
    let sides = read_sides(git, &request)?;
    let Some(conflict) = conflict_of(cancel, &sides, fingerprint) else {
        return Ok(None);
    };
    let commits = read_operation_commits(git, sides.operation)?;
    let texts = [&sides.base, &sides.current, &sides.incoming].map(|bytes| String::from_utf8_lossy(bytes));
    let [base, current, incoming] = texts
        .each_ref()
        .map(|text| -> Vec<&str> { split_lines(text).iter().map(|line| line.text).collect() });
    let places = blame_places(&BlamePlacesInput {
        commits: &commits,
        conflict: &conflict,
        versions: Versions {
            base: &base,
            current: &current,
            incoming: &incoming,
        },
    });
    Ok(Some((conflict, places)))
}

/// The commit that last changed a line of the conflict, when its place was blamed and the commit has the line as
/// the conflict shows it.
fn blame_of(place: &BlamePlace, blamed: &[BlamedLine], (index, text): (usize, &str)) -> Option<BlameCommitJson> {
    let line = blamed.get(index.checked_sub(place.first_index)?)?;
    match &line.blame {
        Some(BlameLine::Committed(commit)) if line.text.trim() == text.trim() => {
            Some(BlameCommitJson::from(commit.as_ref()))
        }
        _ => None,
    }
}

/// The conflict of a fingerprint in the file as it is now, with the stretch the rules found for it; none when the
/// file is not text with markers that pair up, or has no such conflict.
fn conflict_of(cancel: &CancelToken, sides: &MergeSides, wanted: &str) -> Option<ReviewConflict> {
    let text = std::str::from_utf8(&sides.result).ok()?;
    let marked = parse_markers(text)?;
    let lines = split_lines(text);
    let span_of = |conflict: &MarkedConflict| -> Vec<&str> {
        lines
            .get(conflict.span.clone())
            .unwrap_or_default()
            .iter()
            .map(|line| line.text)
            .collect()
    };
    let (index, found) = marked
        .iter()
        .enumerate()
        .find(|(_, conflict)| fingerprint(&span_of(conflict)).0 == wanted)?;
    let started = Instant::now();
    let keep_going = || started.elapsed() < TIME_LIMIT && !cancel.is_cancelled();
    let resolutions = resolve_by_rules(&RulesInput {
        file: &sides.result,
        base: &sides.base,
        current: &sides.current,
        incoming: &sides.incoming,
        keep_going: &keep_going,
    });
    let ruled: Option<&RuleConflict<'_>> = match &resolutions {
        RuleResolutions::LookedInto(conflicts) => conflicts.get(index),
        RuleResolutions::LeftAlone(_) => None,
    };
    let owned = |range: &std::ops::Range<usize>| -> Vec<String> {
        lines
            .get(range.clone())
            .unwrap_or_default()
            .iter()
            .map(|line| line.text.to_owned())
            .collect()
    };
    Some(ReviewConflict {
        index,
        fingerprint: wanted.to_owned(),
        line: found.line,
        span: found.span.clone(),
        current: owned(&found.current),
        base: found.base.as_ref().map(owned),
        incoming: owned(&found.incoming),
        rule: None,
        stretch: ruled.and_then(|ruled| ruled.stretch.as_ref()).map(|stretch| {
            let texts = |lines: &[text::conflicts::Line<'_>]| lines.iter().map(|line| line.text.to_owned()).collect();
            ConflictStretch {
                file_lines: stretch.file_lines.clone(),
                base_start: stretch.base_lines.start,
                current_start: stretch.current_start,
                incoming_start: stretch.incoming_start,
                base: texts(&stretch.base),
                current: texts(&stretch.current),
                incoming: texts(&stretch.incoming),
            }
        }),
    })
}
