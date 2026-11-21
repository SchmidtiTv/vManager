use std::path::{Path, PathBuf};

use super::{Options, Outcome};
use crate::archive::{self, Summary};
use crate::error::{Error, Result};
use crate::version::VersionFolder;

/// Where the archive for a version folder goes: `<version>.vmversion` beside it.
pub fn destination(root: &Path, victim: &VersionFolder) -> PathBuf {
    root.join(format!("{}.{}", victim.name, archive::EXTENSION))
}

/// One archive [`rename_legacy_archives`] moved to the current extension.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Renamed {
    pub from: PathBuf,
    pub to: PathBuf,
}

/// Rename every `<name>.7z` in `root` to `<name>.vmversion`; fails when the new name is taken.
pub fn rename_legacy_archives(root: &Path) -> Result<Vec<Renamed>> {
    let mut renamed = Vec::new();
    for entry in std::fs::read_dir(root)? {
        let entry = entry?;
        let from = entry.path();
        if !entry.file_type()?.is_file()
            || from.extension().and_then(|ext| ext.to_str()) != Some(archive::LEGACY_EXTENSION)
        {
            continue;
        }

        let to = from.with_extension(archive::EXTENSION);
        if to.exists() {
            return Err(Error::Archive(format!(
                "cannot rename `{}` to `{}`: that file already exists",
                from.display(),
                to.display()
            )));
        }
        std::fs::rename(&from, &to)?;
        renamed.push(Renamed { from, to });
    }
    renamed.sort_by(|a, b| a.from.cmp(&b.from));
    Ok(renamed)
}

/// Archive one version folder and, unless told otherwise, delete it; an existing archive is skipped.
pub fn sweep_one(root: &Path, victim: &VersionFolder, options: &Options) -> Result<Outcome> {
    let dest = destination(root, victim);

    if dest.exists() && !options.archive.overwrite {
        return Ok(Outcome::Skipped {
            reason: format!(
                "`{}` already exists; pass --force to replace it",
                dest.display()
            ),
        });
    }

    if options.dry_run {
        return Ok(Outcome::Planned);
    }

    let summary = archive::create(&victim.path, &dest, &options.archive)?;
    verify(&summary)?;

    if options.keep_source {
        return Ok(Outcome::Archived {
            summary,
            deleted: false,
        });
    }

    tracing::info!(path = %victim.path.display(), "removing archived version");
    std::fs::remove_dir_all(&victim.path).map_err(|err| {
        Error::Archive(format!(
            "archived `{}` to `{}` but could not remove the folder: {err}",
            victim.path.display(),
            dest.display()
        ))
    })?;

    Ok(Outcome::Archived {
        summary,
        deleted: true,
    })
}

/// Unpack the archived version `name` back into `<root>\<name>`, then delete the `.vmversion`.
pub fn restore(root: &Path, name: &str) -> Result<u64> {
    let archive = root.join(format!("{name}.{}", archive::EXTENSION));
    let folder = root.join(name);
    let files = archive::extract(&archive, &folder)?;

    tracing::info!(path = %archive.display(), "removing unpacked archive");
    std::fs::remove_file(&archive).map_err(|err| {
        Error::Archive(format!(
            "unpacked `{}` to `{}` but could not remove the archive: {err}",
            archive.display(),
            folder.display()
        ))
    })?;
    Ok(files)
}

/// Read the finished archive back and confirm it holds what was walked, before the source is deleted.
pub fn verify(summary: &Summary) -> Result<()> {
    let archive = sevenz_rust2::Archive::open(&summary.archive).map_err(|err| {
        Error::Archive(format!(
            "`{}` could not be read back after writing ({err}); the source folder was left alone",
            summary.archive.display()
        ))
    })?;

    let files = archive
        .files
        .iter()
        .filter(|entry| !entry.is_directory)
        .count() as u64;

    if files != summary.file_count {
        return Err(Error::Archive(format!(
            "`{}` holds {files} files but `{}` had {}; the source folder was left alone",
            summary.archive.display(),
            summary.source.display(),
            summary.file_count
        )));
    }

    Ok(())
}
