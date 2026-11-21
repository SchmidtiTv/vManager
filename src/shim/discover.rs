use std::collections::HashMap;
use std::path::{Path, PathBuf};

use super::{BIN_DIR_NAME, ExeEntry, SHIM_DIR_NAME, TARGET_EXTENSIONS};
use crate::error::{Error, Result};
use crate::link;
use crate::version;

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

/// Find every shim target in the active version's root and `bin\`, nowhere deeper; same-name targets are a collision.
pub fn discover(folder: &Path) -> Result<Vec<ExeEntry>> {
    let Some(root) = active_root(folder)? else {
        return Ok(Vec::new());
    };

    let mut found = Vec::new();
    let bin = root.join(BIN_DIR_NAME);
    let dirs = if bin.is_dir() {
        vec![root.clone(), bin]
    } else {
        vec![root.clone()]
    };

    for dir in dirs {
        for entry in std::fs::read_dir(&dir)? {
            let entry = entry?;
            let path = entry.path();

            if !entry.file_type()?.is_file() {
                continue;
            }
            let Some(extension) = path.extension().and_then(|ext| ext.to_str()) else {
                continue;
            };
            if !TARGET_EXTENSIONS
                .iter()
                .any(|candidate| extension.eq_ignore_ascii_case(candidate))
            {
                continue;
            }

            let command = path
                .file_stem()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned();
            let relative = windows_relative(&root, &path);
            found.push(ExeEntry {
                command,
                relative,
                source: path,
            });
        }
    }

    // Sorted so a collision error names the same two paths every run.
    found.sort_by(|a, b| a.source.cmp(&b.source));
    check_collisions(&found)?;
    Ok(found)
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
