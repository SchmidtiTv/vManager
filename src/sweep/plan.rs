use std::collections::HashSet;
use std::path::{Path, PathBuf};

use crate::error::Result;
use crate::version::{self, OrderKey, VersionFolder};

/// What a sweep of one folder intends to do.
#[derive(Debug, Clone)]
pub struct Plan {
    /// The registered folder.
    pub root: PathBuf,
    /// How many versions stay unpacked.
    pub keep: u32,
    /// What the ordering was based on.
    pub order: OrderKey,
    /// The versions being kept, oldest first.
    pub kept: Vec<VersionFolder>,
    /// The versions to archive, oldest first.
    pub victims: Vec<VersionFolder>,
    /// Child folders that are not versions and will not be touched.
    pub ignored: Vec<PathBuf>,
    /// Victims a `.vmanagerversions` still pins; empty until [`Self::protect`] is called.
    pub protected: Vec<VersionFolder>,
}

impl Plan {
    /// Total number of version folders found.
    pub fn version_count(&self) -> usize {
        self.kept.len() + self.victims.len() + self.protected.len()
    }

    /// Whether this folder has nothing to do.
    pub fn is_empty(&self) -> bool {
        self.victims.is_empty()
    }

    /// A copy of this plan with every victim named in `pinned` moved into [`Self::protected`].
    pub fn protect(self, pinned: &HashSet<String>) -> Plan {
        let (protected, victims) = self
            .victims
            .into_iter()
            .partition(|victim| pinned.contains(&victim.name));
        Plan {
            victims,
            protected,
            ..self
        }
    }
}

/// Decide what to sweep in `root`, keeping the newest `keep` versions.
pub fn plan(root: &Path, keep: u32) -> Result<Plan> {
    let listing = version::list(root)?;
    let keep_count = (keep.max(1) as usize).min(listing.versions.len());
    let split = listing.versions.len() - keep_count;

    let mut versions = listing.versions;
    let kept = versions.split_off(split);

    Ok(Plan {
        root: root.to_path_buf(),
        keep,
        order: listing.order,
        kept,
        victims: versions,
        ignored: listing.ignored,
        protected: Vec::new(),
    })
}
