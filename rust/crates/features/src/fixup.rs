//! The fixup: changes not committed added to an earlier commit, and the staged changes absorbed into the commits that
//! last changed their lines (`docs/features/07-history-rewriting.md`).

mod absorb;
mod commit;

pub use absorb::{ABSORB, CHECKED, STAGED, absorb};
pub use commit::{BASE, commit};
