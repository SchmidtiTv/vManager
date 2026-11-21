use std::ffi::OsString;
use std::path::{Path, PathBuf};

use super::BIN_DIR_NAME;
use super::discover::scan_dir;
use crate::error::{Error, Result};
use crate::{link, pinfile};

/// What a shim runs: `program` with `args` placed before the caller's own arguments.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Launch {
    pub program: PathBuf,
    pub args: Vec<OsString>,
}

/// Resolve what the shim at `shim_exe` runs when started from `cwd`: the pinned version, else `current`.
pub fn resolve(shim_exe: &Path, cwd: &Path) -> Result<Launch> {
    let command = shim_exe
        .file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    let root = shim_exe.parent().and_then(Path::parent).ok_or_else(|| {
        Error::Shim(format!(
            "`{}` is not inside a tool's shim folder",
            shim_exe.display()
        ))
    })?;
    let tool = root
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();

    let version_dir = match find_pin(cwd, &tool)? {
        Some((pin_file, version)) => {
            let dir = root.join(&version);
            if !dir.is_dir() {
                return Err(Error::Pin(format!(
                    "{tool} is pinned to {version} by `{}`, but `{}` is not unpacked; run `vmanager pin` to unpack or change it",
                    pin_file.display(),
                    dir.display()
                )));
            }
            dir
        }
        None => {
            let current = root.join(link::LINK_NAME);
            if !current.is_dir() {
                return Err(Error::Shim(format!(
                    "`{}` is not set; point it at a version with `vmanager use`",
                    current.display()
                )));
            }
            current
        }
    };

    let target = find_target(&version_dir, &command)?.ok_or_else(|| {
        Error::Shim(format!(
            "`{command}` was not found in `{}`",
            version_dir.display()
        ))
    })?;
    Ok(launch_for(target))
}

/// The first `.vmanagerversions` at or above `cwd` that pins `tool`, and the version it names.
pub fn find_pin(cwd: &Path, tool: &str) -> Result<Option<(PathBuf, String)>> {
    for dir in cwd.ancestors() {
        let path = dir.join(pinfile::FILE_NAME);
        if !path.is_file() {
            continue;
        }
        if let Some(version) = pinfile::read(&path)?.remove(tool) {
            return Ok(Some((path, version)));
        }
    }
    Ok(None)
}

/// The launchable file for `command` in `version_dir` or its `bin\`, root first.
pub fn find_target(version_dir: &Path, command: &str) -> Result<Option<PathBuf>> {
    for dir in [version_dir.to_path_buf(), version_dir.join(BIN_DIR_NAME)] {
        if !dir.is_dir() {
            continue;
        }
        if let Some(target) = scan_dir(&dir)?
            .into_iter()
            .find(|target| target.command.eq_ignore_ascii_case(command))
        {
            return Ok(Some(target.path));
        }
    }
    Ok(None)
}

/// Scripts Windows cannot start directly go through their interpreter, which must be on `PATH`.
fn launch_for(target: PathBuf) -> Launch {
    let extension = target
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    let (program, prefix): (&str, &[&str]) = match extension.as_str() {
        "ps1" => (
            "powershell.exe",
            &[
                "-NoLogo",
                "-NoProfile",
                "-ExecutionPolicy",
                "Bypass",
                "-File",
            ],
        ),
        "sh" => ("bash", &[]),
        "zsh" => ("zsh", &[]),
        _ => {
            return Launch {
                program: target,
                args: Vec::new(),
            };
        }
    };

    let mut args: Vec<OsString> = prefix.iter().map(OsString::from).collect();
    args.push(target.into_os_string());
    Launch {
        program: PathBuf::from(program),
        args,
    }
}
