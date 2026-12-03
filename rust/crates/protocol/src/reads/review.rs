//! The read of the review of the conflicts that version 1.16 adds for milestone M53 (`review.line-blame`, D95): the
//! lines of one version of a conflict, each with who last changed it.

use model::review::Version;
use serde::{Deserialize, Serialize};

use super::BlameCommitJson;

/// The parameters of `read/review.line-blame`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LineBlameParams {
    /// The repository.
    pub repository: String,
    /// The file in conflict, from the top of the working tree.
    pub path: String,
    /// The conflict, by its fingerprint (`review.fingerprint`).
    pub conflict: String,
    /// The version of the file whose lines are asked.
    pub version: VersionNameJson,
}

/// A version git keeps of a file in conflict (`Version` of `model`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum VersionNameJson {
    /// The current side's.
    Current,
    /// The incoming side's.
    Incoming,
    /// The base.
    Base,
}

impl From<VersionNameJson> for Version {
    fn from(version: VersionNameJson) -> Version {
        match version {
            VersionNameJson::Current => Version::Current,
            VersionNameJson::Incoming => Version::Incoming,
            VersionNameJson::Base => Version::Base,
        }
    }
}

/// The lines of a conflict in one version of its file, each with who last changed it (`review.blame-places`,
/// `blame.read-lines`): the lines of the stretch of the rules where they found it, those between the markers
/// otherwise. No line at all when the file has no conflict of that fingerprint, or that version has no such lines.
#[derive(Clone, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LineBlameJson {
    /// How many of the lines are before the first line between the markers: the lines both sides keep above them,
    /// which the stretch takes too. Always 0 for the base, whose lines are not placed by the markers.
    pub above: usize,
    /// The lines, in order.
    pub lines: Vec<BlamedLineJson>,
}

/// A line of a conflict in a version of its file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BlamedLineJson {
    /// Its text, without what ends it.
    pub text: String,
    /// The commit that last changed it; none when the version is in no commit, or the commit has the line otherwise
    /// than the conflict shows it.
    pub blame: Option<BlameCommitJson>,
}
