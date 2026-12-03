//! The fixup: changes not committed added to an earlier commit, the staged changes absorbed into the commits that
//! last changed their lines, and the fixup commits squashed into theirs (`docs/features/07-history-rewriting.md`).

mod absorb;
mod autosquash;
mod commit;

pub use absorb::{ABSORB, CHECKED, STAGED, absorb};
pub use autosquash::{UNPUSHED, autosquash};
pub use commit::{BASE, commit};
