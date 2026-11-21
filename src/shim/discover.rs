use std::collections::HashMap;
use std::path::{Path, PathBuf};

use super::{BIN_DIR_NAME, ExeEntry, SHIM_DIR_NAME, TARGET_EXTENSIONS};
use crate::error::{Error, Result};
use crate::link;
use crate::version;

/// One launchable file found directly in a folder.
pub(super) struct Target {
    pub(super) command: String,
    pub(super) path: PathBuf,
}

/// Create `<folder>/shim/` if it does not exist.
pub fn ensure_dir(folder: &Path) -> Result<PathBuf> {
    let dir = folder.join(SHIM_DIR_NAME);
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

/// Where [`discover`] reads from: `current` if it resolves, else the newest unpacked version; `None` if neither exists.
pub fn active_root(folder: &Path) -> Result<Option<PathBuf>> {
    let current = folder.join(link::LINK_NAME);
    if current.is_dir() {
        return Ok(Some(current));
    }

    let listing = version::list(folder)?;
    Ok(listing.versions.last().map(|version| version.path.clone()))
}

/// Find every shim target in the active version's root and `bin\`, nowhere deeper; a name in both is a collision.
pub fn discover(folder: &Path) -> Result<Vec<ExeEntry>> {
    let Some(root) = active_root(folder)? else {
        return Ok(Vec::new());
    };

    let mut found = Vec::new();
    for dir in [root.clone(), root.join(BIN_DIR_NAME)] {
        if !dir.is_dir() {
            continue;
        }
        for target in scan_dir(&dir)? {
            found.push(ExeEntry {
                command: target.command,
                relative: windows_relative(&root, &target.path),
                source: target.path,
            });
        }
    }

    // Sorted so a collision error names the same two paths every run.
    found.sort_by(|a, b| a.source.cmp(&b.source));
    check_collisions(&found)?;
    Ok(found)
}

/// The launchable files directly in `dir`, one per name, picking the highest-priority extension.
pub(super) fn scan_dir(dir: &Path) -> Result<Vec<Target>> {
    let mut best: HashMap<String, (usize, Target)> = HashMap::new();

    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        if !entry.file_type()?.is_file() {
            continue;
        }
        let path = entry.path();
        let Some(rank) = path
            .extension()
            .and_then(|ext| ext.to_str())
            .and_then(extension_rank)
        else {
            continue;
        };

        let command = path
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        let key = command.to_ascii_lowercase();
        if best
            .get(&key)
            .is_some_and(|(existing, _)| *existing <= rank)
        {
            continue;
        }
        best.insert(key, (rank, Target { command, path }));
    }

    let mut targets: Vec<Target> = best.into_values().map(|(_, target)| target).collect();
    targets.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(targets)
}

/// Position of `extension` in [`TARGET_EXTENSIONS`], case-insensitively.
fn extension_rank(extension: &str) -> Option<usize> {
    TARGET_EXTENSIONS
        .iter()
        .position(|candidate| extension.eq_ignore_ascii_case(candidate))
}

/// `path`, relative to `root`, joined with backslashes regardless of host platform.
pub(super) fn windows_relative(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .components()
        .map(|component| component.as_os_str().to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join("\\")
}

fn check_collisions(found: &[ExeEntry]) -> Result<()> {
    let mut seen: HashMap<String, &Path> = HashMap::new();
    for entry in found {
        let key = entry.command.to_ascii_lowercase();
        if let Some(&existing) = seen.get(&key) {
            return Err(Error::Shim(format!(
                "two executables both resolve to the `{}` command: `{}` and `{}`",
                entry.command,
                existing.display(),
                entry.source.display()
            )));
        }
        seen.insert(key, &entry.source);
    }
    Ok(())
}
