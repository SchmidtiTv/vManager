use std::path::{Component, Path};

use super::Options;
use super::walk::measure;
use crate::error::{Error, Result};

/// Unpack `archive` into `dest`'s parent and return the file count; removes `dest` again on failure.
pub fn extract(archive: &Path, dest: &Path) -> Result<u64> {
    if dest.exists() {
        return Err(Error::Archive(format!(
            "cannot unpack `{}`: `{}` already exists",
            archive.display(),
            dest.display()
        )));
    }
    let parent = dest
        .parent()
        .ok_or_else(|| Error::Archive(format!("`{}` has no parent folder", dest.display())))?;

    let entries = sevenz_rust2::Archive::open(archive)
        .map_err(|err| Error::Archive(format!("`{}` could not be read: {err}", archive.display())))?
        .files;

    // An entry outside `<version>/` would land beside it, so check components, not just the extractor.
    let name = dest.file_name().unwrap_or_default();
    if let Some(stray) = entries.iter().find(|entry| {
        let entry_name = entry.name().replace('\\', "/");
        let mut components = Path::new(&entry_name).components();
        let under_dest =
            matches!(components.next(), Some(Component::Normal(first)) if first == name);
        !(under_dest && components.all(|component| matches!(component, Component::Normal(_))))
    }) {
        return Err(Error::Archive(format!(
            "`{}` holds `{}`, outside `{}/`; refusing to unpack it",
            archive.display(),
            stray.name(),
            name.to_string_lossy()
        )));
    }

    let expected = entries.iter().filter(|entry| !entry.is_directory).count() as u64;

    tracing::info!(archive = %archive.display(), dest = %dest.display(), files = expected, "unpacking archive");

    let unpacked = sevenz_rust2::decompress_file(archive, parent)
        .map_err(|err| Error::Archive(format!("unpacking `{}` failed: {err}", archive.display())))
        .and_then(|()| {
            if dest.is_dir() {
                measure(dest, &Options::default()).map(|(files, _)| files)
            } else {
                Err(Error::Archive(format!(
                    "`{}` does not contain `{}`",
                    archive.display(),
                    dest.file_name().unwrap_or_default().to_string_lossy()
                )))
            }
        })
        .and_then(|files| {
            if files == expected {
                Ok(files)
            } else {
                Err(Error::Archive(format!(
                    "`{}` holds {expected} files but only {files} were unpacked into `{}`",
                    archive.display(),
                    dest.display()
                )))
            }
        });

    if unpacked.is_err()
        && let Err(cleanup) = std::fs::remove_dir_all(dest)
        && cleanup.kind() != std::io::ErrorKind::NotFound
    {
        tracing::warn!(path = %dest.display(), error = %cleanup, "could not remove partially unpacked folder");
    }
    unpacked
}
