use std::path::{Component, Path, PathBuf};

use super::Options;
use crate::error::Result;

/// One file to be stored.
pub(super) struct SourceFile {
    pub(super) path: PathBuf,
    pub(super) size: u64,
}

/// Every file under `source` that is not excluded, sorted so block splits are stable across runs.
pub(super) fn walk(source: &Path, options: &Options) -> Result<Vec<SourceFile>> {
    let mut stack = vec![source.to_path_buf()];
    let mut files = Vec::new();

    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(&dir)? {
            let entry = entry?;
            let path = entry.path();
            if is_excluded(&path, source, &options.exclude) {
                tracing::debug!(path = %path.display(), "excluded");
                continue;
            }

            let file_type = entry.file_type()?;
            if file_type.is_dir() {
                stack.push(path);
            } else if file_type.is_file() {
                files.push(SourceFile {
                    path,
                    size: entry.metadata()?.len(),
                });
            }
        }
    }

    files.sort_by(|left, right| left.path.cmp(&right.path));
    Ok(files)
}

/// Count the files to be stored and their total size, walked separately so the summary is known up front.
pub(super) fn measure(source: &Path, options: &Options) -> Result<(u64, u64)> {
    let files = walk(source, options)?;
    let bytes = files.iter().map(|file| file.size).sum();

    Ok((files.len() as u64, bytes))
}

/// Whether any path component below `root` matches an exclude pattern.
fn is_excluded(path: &Path, root: &Path, exclude: &[String]) -> bool {
    if exclude.is_empty() {
        return false;
    }

    let relative = path.strip_prefix(root).unwrap_or(path);
    relative.components().any(|component| match component {
        Component::Normal(name) => exclude.iter().any(|pattern| name == pattern.as_str()),
        _ => false,
    })
}
