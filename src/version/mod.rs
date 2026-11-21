//! Finding version folders under a registered folder and ordering them oldest to newest.

mod list;
mod number;
mod sort;

#[cfg(test)]
mod tests;

pub use list::{archived, list};
pub use number::Version;

use std::path::PathBuf;
use std::time::SystemTime;

use crate::link;

/// Name of the per-folder directory shims are written into; defined here to avoid a cycle with `shim.rs`.
pub const SHIM_DIR_NAME: &str = "shim";

/// Directory names never treated as a version, so a plain-directory `current` or `shim` is never swept.
pub const RESERVED_NAMES: &[&str] = &[link::LINK_NAME, SHIM_DIR_NAME];

/// One candidate version: a direct child directory of a registered folder.
#[derive(Debug, Clone)]
pub struct VersionFolder {
    /// Full path to the folder.
    pub path: PathBuf,
    /// The folder's own name, as shown in output.
    pub name: String,
    /// The version parsed from [`Self::name`], when it has one.
    pub version: Option<Version>,
    /// Last modification time, used to order unnumbered folders.
    pub modified: SystemTime,
}

/// Which key [`list`] ended up sorting by.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrderKey {
    /// Folder names carried version numbers.
    Version,
    /// No folder was numbered, so modification time decided the order.
    Modified,
}

impl std::fmt::Display for OrderKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            OrderKey::Version => "version number",
            OrderKey::Modified => "modification time",
        })
    }
}

/// What a registered folder contains.
#[derive(Debug, Clone)]
pub struct Listing {
    /// Version folders, **oldest first**.
    pub versions: Vec<VersionFolder>,
    /// Child directories with no version number; never archived.
    pub ignored: Vec<PathBuf>,
    /// The key [`Self::versions`] is sorted by.
    pub order: OrderKey,
}

/// One archived version: a `<name>.vmversion` sitting where its folder used to be.
#[derive(Debug, Clone)]
pub struct ArchivedVersion {
    /// Full path to the archive.
    pub path: PathBuf,
    /// The version's name with the `.vmversion` extension stripped.
    pub name: String,
    /// The version parsed from [`Self::name`], when it has one.
    pub version: Option<Version>,
    /// Size of the archive on disk.
    pub bytes: u64,
}
