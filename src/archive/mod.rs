//! Creating 7z archives (`.vmversion`, see [`EXTENSION`]) from a folder, in pure Rust.

mod create;
mod extract;
mod lazy;
mod paths;
mod walk;

#[cfg(test)]
mod tests;

pub use create::create;
pub use extract::extract;
pub use paths::canonical_dir;

use std::path::PathBuf;

/// Extension used for every archive this module writes; the content is a plain 7z container.
pub const EXTENSION: &str = "vmversion";

/// Extension archives had before [`EXTENSION`]; only `sweep::rename_legacy_archives` reads it.
pub const LEGACY_EXTENSION: &str = "7z";

/// Compression level accepted by LZMA2.
pub const MIN_LEVEL: u32 = 0;
pub const MAX_LEVEL: u32 = 9;
/// 7-Zip's own default (`-mx=6`).
pub const DEFAULT_LEVEL: u32 = 6;

/// Uncompressed bytes each worker thread takes at a time; used only when `threads > 1`.
pub(super) const MT_CHUNK_SIZE: u64 = 64 * 1024 * 1024;

/// Uncompressed bytes in one solid block (7-Zip's `-ms=1g`); keeps each stream below `lzma-rust2`'s 2 GiB renormalization.
pub(super) const MAX_BLOCK_BYTES: u64 = 1024 * 1024 * 1024;

/// How an archive should be built.
#[derive(Debug, Clone)]
pub struct Options {
    /// LZMA2 compression level, 0 (fastest) to 9 (smallest).
    pub level: u32,
    /// Worker threads. More threads trade compression ratio for speed.
    pub threads: u32,
    /// File and directory names to skip, matched against each path component.
    pub exclude: Vec<String>,
    /// Overwrite the destination if it already exists.
    pub overwrite: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            level: DEFAULT_LEVEL,
            threads: 1,
            exclude: Vec::new(),
            overwrite: false,
        }
    }
}

/// What a completed archive run produced.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Summary {
    /// The folder that was archived.
    pub source: PathBuf,
    /// The archive that was written.
    pub archive: PathBuf,
    /// Number of files stored.
    pub file_count: u64,
    /// Total size of those files before compression.
    pub source_bytes: u64,
    /// Size of the archive on disk.
    pub archive_bytes: u64,
}

/// Render a byte count for humans: `1.2 MiB`.
pub fn human_bytes(bytes: u64) -> String {
    const UNITS: [&str; 6] = ["B", "KiB", "MiB", "GiB", "TiB", "PiB"];

    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }

    if unit == 0 {
        format!("{bytes} {}", UNITS[0])
    } else {
        format!("{value:.1} {}", UNITS[unit])
    }
}
