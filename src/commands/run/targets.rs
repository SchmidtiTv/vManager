use std::collections::HashMap;
use std::path::{Path, PathBuf};

use super::*;
use crate::archive::{self};
use crate::db::{Database, FolderRecord};
use crate::error::Result;
use crate::pinfile;

/// A folder to sweep, plus its registry row when it has one.
pub(super) struct Target {
    pub(super) path: PathBuf,
    pub(super) record: Option<FolderRecord>,
}

/// The folders to sweep; `--folder` may name an unregistered one, which just has no `keep` or back-reference.
pub(super) fn targets(args: &Args, db: &Database) -> Result<Vec<Target>> {
    if args.folder.is_empty() {
        return Ok(db
            .folders()?
            .into_iter()
            .map(|record| Target {
                path: record.path.clone(),
                record: Some(record),
            })
            .collect());
    }

    args.folder
        .iter()
        .map(|folder| {
            let path = archive::canonical_dir(folder)?;
            let record = db.folder_by_path(&path)?;
            Ok(Target { path, record })
        })
        .collect()
}

/// Version name to the pin files pinning it, for one tool.
pub(super) type ToolPins = HashMap<String, Vec<PathBuf>>;

/// Every version a remembered `.vmanagerversions` pins, keyed by tool; a pin file that is gone is forgotten.
pub(super) fn pinned_versions(db: &Database, dry_run: bool) -> Result<HashMap<String, ToolPins>> {
    let mut pinned: HashMap<String, ToolPins> = HashMap::new();
    for path in db.pin_files()? {
        if !path.exists() {
            tracing::warn!(path = %path.display(), "pin file no longer exists; forgetting it");
            if !dry_run {
                db.remove_pin_file(&path)?;
            }
            continue;
        }
        for (tool, version) in pinfile::read(&path)? {
            pinned
                .entry(tool)
                .or_default()
                .entry(version)
                .or_default()
                .push(path.clone());
        }
    }
    Ok(pinned)
}

/// The name a pin file uses for the tool in `folder`: the folder's own name.
pub fn tool_name(folder: &Path) -> Option<String> {
    folder
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
}
