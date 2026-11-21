use std::collections::HashSet;

use super::actions::verify;
use super::*;

mod plan;
mod restore;
mod sweep;

/// A registered folder holding one version subfolder per name given.
fn tools(versions: &[&str]) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    for version in versions {
        let path = dir.path().join(version);
        std::fs::create_dir_all(&path).unwrap();
        std::fs::write(path.join("tool.exe"), format!("build {version}")).unwrap();
    }
    dir
}

fn victim_names(plan: &Plan) -> Vec<&str> {
    plan.victims
        .iter()
        .map(|entry| entry.name.as_str())
        .collect()
}
