use std::path::{Path, PathBuf};

use crate::error::{Error, Result};

/// Resolve `path` to an archivable directory; also how folders are spelled before going into the database.
pub fn canonical_dir(path: &Path) -> Result<PathBuf> {
    let canonical = path.canonicalize().map_err(|err| {
        if err.kind() == std::io::ErrorKind::NotFound {
            Error::NotFound {
                kind: "folder",
                name: path.display().to_string(),
            }
        } else {
            Error::Io(err)
        }
    })?;

    if !canonical.is_dir() {
        return Err(Error::Archive(format!(
            "`{}` is not a folder",
            path.display()
        )));
    }

    Ok(simplified(canonical))
}

/// Resolve a path that need not exist yet into the shape [`canonical_dir`] produces, so they compare equal.
pub(super) fn normalized(path: &Path) -> Result<PathBuf> {
    let absolute = absolute(path)?;

    let mut trailing = Vec::new();
    let mut candidate = absolute.as_path();

    loop {
        if let Ok(canonical) = candidate.canonicalize() {
            let mut resolved = simplified(canonical);
            for name in trailing.iter().rev() {
                resolved.push(name);
            }
            return Ok(resolved);
        }

        let (Some(parent), Some(name)) = (candidate.parent(), candidate.file_name()) else {
            // Nothing exists along the path; the absolute form is the best available.
            return Ok(absolute);
        };
        trailing.push(name.to_os_string());
        candidate = parent;
    }
}

/// Absolute form of a path that need not exist yet.
fn absolute(path: &Path) -> Result<PathBuf> {
    if path.is_absolute() {
        Ok(path.to_path_buf())
    } else {
        Ok(std::env::current_dir()?.join(path))
    }
}

/// Drop Windows' `\\?\` prefix for readability; UNC and device paths keep it since it changes their meaning.
#[cfg(windows)]
fn simplified(path: PathBuf) -> PathBuf {
    use std::path::{Component, Prefix};

    let mut components = path.components();
    let Some(Component::Prefix(prefix)) = components.next() else {
        return path;
    };

    match prefix.kind() {
        Prefix::VerbatimDisk(letter) => {
            let mut simplified = PathBuf::from(format!("{}:\\", letter as char));
            simplified.extend(components.filter(|part| !matches!(part, Component::RootDir)));
            simplified
        }
        _ => path,
    }
}

#[cfg(not(windows))]
fn simplified(path: PathBuf) -> PathBuf {
    path
}
