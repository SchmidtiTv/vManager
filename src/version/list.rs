use std::path::Path;
use std::time::SystemTime;

use super::sort::sort;
use super::{ArchivedVersion, Listing, Version, VersionFolder};
use crate::archive::EXTENSION;
use crate::error::{Error, Result};

/// List the version folders directly under `root`, oldest first; unreadable entries are skipped with a warning.
pub fn list(root: &Path) -> Result<Listing> {
    if !root.is_dir() {
        return Err(Error::NotFound {
            kind: "folder",
            name: root.display().to_string(),
        });
    }

    let mut candidates = Vec::new();

    for entry in std::fs::read_dir(root)? {
        let entry = match entry {
            Ok(entry) => entry,
            Err(err) => {
                tracing::warn!(root = %root.display(), error = %err, "skipping unreadable entry");
                continue;
            }
        };

        // `file_type` does not follow links, so a symlinked version is never archived and deleted.
        let file_type = match entry.file_type() {
            Ok(file_type) => file_type,
            Err(err) => {
                tracing::warn!(path = %entry.path().display(), error = %err, "skipping entry");
                continue;
            }
        };

        if file_type.is_symlink() {
            tracing::debug!(path = %entry.path().display(), "skipping symlink");
            continue;
        }
        if !file_type.is_dir() {
            continue;
        }

        let name = entry.file_name().to_string_lossy().into_owned();
        let modified = entry
            .metadata()
            .and_then(|meta| meta.modified())
            .unwrap_or(SystemTime::UNIX_EPOCH);

        candidates.push(VersionFolder {
            version: Version::parse(&name),
            path: entry.path(),
            name,
            modified,
        });
    }

    Ok(sort(candidates))
}

/// List the archives under `root`, oldest first, from the filesystem rather than the database.
pub fn archived(root: &Path) -> Result<Vec<ArchivedVersion>> {
    if !root.is_dir() {
        return Err(Error::NotFound {
            kind: "folder",
            name: root.display().to_string(),
        });
    }

    let mut archives = Vec::new();

    for entry in std::fs::read_dir(root)? {
        let Ok(entry) = entry else { continue };
        let path = entry.path();

        if !entry.file_type().is_ok_and(|kind| kind.is_file()) {
            continue;
        }
        if path.extension().and_then(|ext| ext.to_str()) != Some(EXTENSION) {
            continue;
        }

        let name = path
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();

        archives.push(ArchivedVersion {
            version: Version::parse(&name),
            bytes: entry.metadata().map(|meta| meta.len()).unwrap_or(0),
            path,
            name,
        });
    }

    archives.sort_by(|a, b| a.version.cmp(&b.version).then_with(|| a.name.cmp(&b.name)));
    Ok(archives)
}
