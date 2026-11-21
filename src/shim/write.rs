use std::collections::HashSet;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use super::discover::{discover, ensure_dir};
use super::{
    ExeEntry, LEGACY_HEADER, LEGACY_LAUNCHER_HEADER, MANIFEST_NAME, SHIM_BINARY_NAME, ShimOutcome,
    ShimReport,
};
use crate::error::{Error, Result};

/// The prebuilt shim binary that ships next to the running `vmanager`.
pub fn shim_binary() -> Result<PathBuf> {
    let exe = std::env::current_exe()?;
    let path = exe.with_file_name(format!(
        "{SHIM_BINARY_NAME}{}",
        std::env::consts::EXE_SUFFIX
    ));
    if path.is_file() {
        Ok(path)
    } else {
        Err(Error::Shim(format!(
            "`{}` is missing; it ships next to vmanager",
            path.display()
        )))
    }
}

/// Where the shim for `command` lives inside `shim_dir`.
pub fn shim_path(shim_dir: &Path, command: &str) -> PathBuf {
    shim_dir.join(format!("{command}{}", std::env::consts::EXE_SUFFIX))
}

/// Regenerate `<folder>/shim/` as one copy of the shim binary per discovered command; `locate` runs only if one is needed.
pub fn write_shims(
    folder: &Path,
    locate: impl FnOnce() -> Result<PathBuf>,
) -> Result<Vec<ShimReport>> {
    let shim_dir = ensure_dir(folder)?;
    let entries = discover(folder)?;
    let owned = read_manifest(&shim_dir)?;
    remove_leftovers(&shim_dir);

    let mut reports = if entries.is_empty() {
        Vec::new()
    } else {
        write_entries(&shim_dir, &entries, &owned, &locate()?)?
    };
    let written: Vec<String> = reports
        .iter()
        .filter(|report| report.outcome != ShimOutcome::Foreign)
        .map(|report| report.command.clone())
        .collect();

    let desired: HashSet<&str> = entries.iter().map(|entry| entry.command.as_str()).collect();
    for command in &owned {
        if desired.contains(command.as_str()) {
            continue;
        }
        match std::fs::remove_file(shim_path(&shim_dir, command)) {
            Ok(()) => reports.push(ShimReport {
                command: command.clone(),
                outcome: ShimOutcome::Removed,
            }),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
            Err(err) => return Err(err.into()),
        }
    }

    write_manifest(&shim_dir, &written)?;
    remove_legacy_scripts(&shim_dir)?;

    reports.sort_by(|a, b| a.command.cmp(&b.command));
    Ok(reports)
}

/// Create, replace or leave alone the shim of every entry.
fn write_entries(
    shim_dir: &Path,
    entries: &[ExeEntry],
    owned: &HashSet<String>,
    shim_binary: &Path,
) -> Result<Vec<ShimReport>> {
    let binary = std::fs::read(shim_binary)?;
    let mut reports = Vec::new();

    for entry in entries {
        let path = shim_path(shim_dir, &entry.command);
        let outcome = if !path.exists() {
            install(shim_binary, &path)?;
            ShimOutcome::Created
        } else if !owned.contains(&entry.command) {
            ShimOutcome::Foreign
        } else if std::fs::read(&path)? == binary {
            ShimOutcome::Unchanged
        } else {
            install(shim_binary, &path)?;
            ShimOutcome::Updated
        };
        reports.push(ShimReport {
            command: entry.command.clone(),
            outcome,
        });
    }
    Ok(reports)
}

/// Copy the shim binary to `path`; a running shim on Windows can be renamed but not overwritten.
fn install(source: &Path, path: &Path) -> Result<()> {
    let staged = with_suffix(path, ".new");
    std::fs::copy(source, &staged)?;
    if path.exists() {
        let aside = with_suffix(path, ".old");
        let _ = std::fs::remove_file(&aside);
        std::fs::rename(path, &aside)?;
        // Fails while that shim is still running; `remove_leftovers` retries next time.
        let _ = std::fs::remove_file(&aside);
    }
    std::fs::rename(&staged, path)?;
    Ok(())
}

fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(suffix);
    PathBuf::from(name)
}

/// Remove `.old` and `.new` files an earlier [`install`] could not clean up.
fn remove_leftovers(shim_dir: &Path) {
    let Ok(entries) = std::fs::read_dir(shim_dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if matches!(
            path.extension().and_then(OsStr::to_str),
            Some("old" | "new")
        ) {
            let _ = std::fs::remove_file(&path);
        }
    }
}

fn read_manifest(shim_dir: &Path) -> Result<HashSet<String>> {
    match std::fs::read_to_string(shim_dir.join(MANIFEST_NAME)) {
        Ok(content) => Ok(content
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty() && !line.starts_with('#'))
            .map(str::to_string)
            .collect()),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(HashSet::new()),
        Err(err) => Err(err.into()),
    }
}

fn write_manifest(shim_dir: &Path, commands: &[String]) -> Result<()> {
    let mut sorted = commands.to_vec();
    sorted.sort();
    let mut content =
        String::from("# Shims written by vmanager; files not listed here are never touched.\n");
    for command in sorted {
        content.push_str(&command);
        content.push('\n');
    }
    std::fs::write(shim_dir.join(MANIFEST_NAME), content)?;
    Ok(())
}

/// Remove the `.ps1` and `.cmd` shims older versions generated, recognised by their first line.
fn remove_legacy_scripts(shim_dir: &Path) -> Result<()> {
    for entry in std::fs::read_dir(shim_dir)? {
        let path = entry?.path();
        let header = match path.extension().and_then(OsStr::to_str) {
            Some("ps1") => LEGACY_HEADER,
            Some("cmd") => LEGACY_LAUNCHER_HEADER,
            _ => continue,
        };
        let Ok(content) = std::fs::read_to_string(&path) else {
            continue;
        };
        if content.lines().next().map(str::trim_end) == Some(header) {
            std::fs::remove_file(&path)?;
            tracing::info!(path = %path.display(), "removed a legacy script shim");
        }
    }
    Ok(())
}
