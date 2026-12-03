//! What the review of the conflicts reads and derives: the files in conflict with their conflicts (`review.page`),
//! what each side changed of the base (`review.side-diff`), what is proposed for each conflict (`review.proposals`),
//! where each line of a proposal comes from and what it does with the two sides (`review.proposal-lines`), what
//! looks like a mistake in it (`review.proposal-warnings`), where a line of a conflict is in the commits
//! (`review.blame-places`), and which conflicts are the same (`review.same`).

mod blame_places;
mod file;
mod lines;
mod proposals;
mod resolutions;
mod same;
mod side_diff;
mod warnings;

pub use blame_places::{
    BlamePlace, BlamePlaces, BlamePlacesInput, LineSpot, OperationCommits, Paired, ShownSide, Version, Versions,
    blame_places, column_spots, proposed_spot, revision_of, row_spots,
};
pub use file::{
    ConflictStretch, DeletedFile, FileLine, KeptChanges, KeptRow, Overlap, RecordedFile, ReviewConflict, ReviewFile,
    ReviewRead, RuleCase, RuleProposal, Which, replaced_text, split_lines,
};
pub use lines::{Origin, OriginCounts, ProposalLines, Shape, Sides, proposal_lines};
pub use proposals::{
    AiAnswer, ChoiceKind, Proposal, ProposalSource, ProposalsInput, Proposers, chosen, in_place_of_markers, new_lines,
    proposals,
};
pub use resolutions::{FileResolutions, Resolutions};
pub use same::{SamePlace, same_conflicts};
pub use side_diff::{LineChanges, SideDiff, SideDiffInput, SideRow, WordMarks, side_diff};
pub use warnings::{JsonFile, Piece, ProposalWarning, WarningInput, proposal_warnings};

/// A line as the review compares it: without the spaces at its ends.
fn trimmed(line: &str) -> &str {
    line.trim()
}
