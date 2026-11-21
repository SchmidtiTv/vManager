use std::path::{Path, PathBuf};

use super::*;
use crate::error::Error;
use crate::link;

mod discover;
mod launch;
mod write;

/// A registered folder with one version holding the exes named; `current` is a plain directory for portability.
fn tool(root: &Path, version: &str, exes: &[&str], current: Option<&str>) -> PathBuf {
    let version_dir = root.join(version);
    write_exes(&version_dir, exes);

    if let Some(current) = current {
        assert_eq!(current, version, "test fixture keeps current == version");
        write_exes(&root.join(link::LINK_NAME), exes);
    }

    root.to_path_buf()
}

/// Write each exe under `dir`, splitting on `\` so `bin\npm.exe` is a real subdirectory on every host.
fn write_exes(dir: &Path, exes: &[&str]) {
    for exe in exes {
        let path = exe
            .split('\\')
            .fold(dir.to_path_buf(), |acc, part| acc.join(part));
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, b"stand-in exe").unwrap();
    }
}

/// A stand-in for the `vmshim` binary, holding `content`.
fn fake_binary(root: &Path, content: &str) -> PathBuf {
    let path = root.join("vmshim-under-test");
    std::fs::write(&path, content).unwrap();
    path
}

fn commands(entries: &[ExeEntry]) -> Vec<&str> {
    let mut names: Vec<&str> = entries.iter().map(|entry| entry.command.as_str()).collect();
    names.sort();
    names
}
