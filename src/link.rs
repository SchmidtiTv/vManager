//! The `current` link: a junction (Windows) or symlink (Unix) at `<folder>/current`.

use std::path::{Path, PathBuf};

use crate::error::{Error, Result};

/// Name of the link `use` writes and `list` looks for.
pub const LINK_NAME: &str = "current";

/// Point `<folder>/current` at `<folder>/<version>`; the version must already exist so a typo errors here.
pub fn set(folder: &Path, version: &str) -> Result<PathBuf> {
    let target = folder.join(version);
    if !target.is_dir() {
        return Err(Error::NotFound {
            kind: "version",
            name: version.to_string(),
        });
    }

    let link = folder.join(LINK_NAME);
    clear_at(&link)?;
    create(&target, &link)?;
    Ok(link)
}

/// The version name `current` points at, or `None`; the target may be gone (archived), so callers can flag it stale.
pub fn current(folder: &Path) -> Result<Option<String>> {
    let link = folder.join(LINK_NAME);
    match std::fs::read_link(&link) {
        Ok(target) => Ok(Some(
            target
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_else(|| target.display().to_string()),
        )),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(err) => Err(err.into()),
    }
}

/// Remove `<folder>/current`; returns whether there was anything to remove.
pub fn clear(folder: &Path) -> Result<bool> {
    let link = folder.join(LINK_NAME);
    let existed = std::fs::symlink_metadata(&link).is_ok();
    clear_at(&link)?;
    Ok(existed)
}

/// Remove whatever sits at `link`; must cope with stale links left by earlier versions.
fn clear_at(link: &Path) -> Result<()> {
    match std::fs::symlink_metadata(link) {
        Ok(_) => remove(link),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(err) => Err(err.into()),
    }
}

#[cfg(unix)]
fn remove(link: &Path) -> Result<()> {
    // `remove_dir` would refuse a directory symlink on Unix.
    std::fs::remove_file(link)?;
    Ok(())
}

#[cfg(unix)]
fn create(target: &Path, link: &Path) -> Result<()> {
    std::os::unix::fs::symlink(target, link)?;
    Ok(())
}

#[cfg(windows)]
fn remove(link: &Path) -> Result<()> {
    // Removing a junction like a directory drops the reparse point, not its target.
    std::fs::remove_dir(link)?;
    Ok(())
}

#[cfg(windows)]
fn create(target: &Path, link: &Path) -> Result<()> {
    // A Windows symlink needs Developer Mode or elevation; `mklink /J` needs neither.
    let output = std::process::Command::new("cmd")
        .arg("/C")
        .arg("mklink")
        .arg("/J")
        .arg(link)
        .arg(target)
        .output()?;

    if !output.status.success() {
        return Err(Error::Archive(format!(
            "could not link {} -> {}: {}",
            link.display(),
            target.display(),
            String::from_utf8_lossy(&output.stderr).trim()
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(unix)]
    #[test]
    fn setting_the_link_points_it_at_the_version() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir(dir.path().join("4.1")).unwrap();

        let link = set(dir.path(), "4.1").unwrap();
        assert_eq!(link, dir.path().join(LINK_NAME));
        assert_eq!(current(dir.path()).unwrap().as_deref(), Some("4.1"));
    }

    #[cfg(unix)]
    #[test]
    fn setting_it_again_repoints_rather_than_failing() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir(dir.path().join("4.1")).unwrap();
        std::fs::create_dir(dir.path().join("4.2")).unwrap();

        set(dir.path(), "4.1").unwrap();
        set(dir.path(), "4.2").unwrap();

        assert_eq!(current(dir.path()).unwrap().as_deref(), Some("4.2"));
    }

    #[test]
    fn a_folder_with_no_link_reports_no_current_version() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(current(dir.path()).unwrap(), None);
    }

    #[test]
    fn pointing_at_a_version_that_does_not_exist_is_not_found() {
        let dir = tempfile::tempdir().unwrap();
        assert!(matches!(
            set(dir.path(), "9.9"),
            Err(Error::NotFound {
                kind: "version",
                ..
            })
        ));
    }

    #[cfg(unix)]
    #[test]
    fn clearing_removes_the_link_and_reports_whether_one_was_there() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir(dir.path().join("4.1")).unwrap();
        set(dir.path(), "4.1").unwrap();

        assert!(clear(dir.path()).unwrap());
        assert_eq!(current(dir.path()).unwrap(), None);
        assert!(!clear(dir.path()).unwrap());
    }

    #[test]
    fn clearing_a_folder_with_no_link_reports_nothing_removed() {
        let dir = tempfile::tempdir().unwrap();
        assert!(!clear(dir.path()).unwrap());
    }
}
