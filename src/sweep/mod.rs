//! The sweep: keep the newest few versions unpacked and archive the rest, deleting only after read-back.

mod actions;
mod plan;

#[cfg(test)]
mod tests;

pub use actions::{Renamed, destination, rename_legacy_archives, restore, sweep_one};
pub use plan::{Plan, plan};

use crate::archive::{self, Summary};

/// How a sweep should behave.
#[derive(Debug, Clone, Default)]
pub struct Options {
    /// How the `.vmversion` files are written.
    pub archive: archive::Options,
    /// Work out what would happen and report it, changing nothing on disk.
    pub dry_run: bool,
    /// Archive the old versions but leave the folders in place; frees nothing.
    pub keep_source: bool,
}

/// What happened to one version folder.
#[derive(Debug)]
pub enum Outcome {
    /// The version was compressed. `deleted` is false under `--keep-source`.
    Archived { summary: Summary, deleted: bool },
    /// A dry run: this version would have been archived.
    Planned,
    /// Nothing was done, for the stated reason. Not a failure.
    Skipped { reason: String },
}

impl Outcome {
    /// Bytes given back to the disk: zero unless the folder was actually deleted.
    pub fn freed_bytes(&self) -> u64 {
        match self {
            Outcome::Archived {
                summary,
                deleted: true,
            } => summary.source_bytes.saturating_sub(summary.archive_bytes),
            _ => 0,
        }
    }
}
