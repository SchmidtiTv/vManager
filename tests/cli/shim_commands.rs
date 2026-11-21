use std::path::Path;

use predicates::prelude::*;
use vmanager::link;

use crate::support::*;

#[test]
fn shim_list_shows_discovered_commands_and_hook_status() {
    let (dir, config) = isolated();
    let tool = tool_folder(dir.path(), "node", &["18.20"]);
    let hook_script = dir.path().join("hook.ps1");
    std::fs::write(&hook_script, "# hook\n").unwrap();

    vmanager()
        .arg("use")
        .arg(&tool)
        .arg("18.20")
        .arg("--config")
        .arg(&config)
        .assert()
        .success();
    vmanager()
        .args(["hook", "set"])
        .arg(&tool)
        .arg("tool")
        .arg(&hook_script)
        .arg("--config")
        .arg(&config)
        .assert()
        .success();

    let canonical_hook = hook_script.canonicalize().unwrap();
    vmanager()
        .args(["shim", "list", "--folder"])
        .arg(&tool)
        .arg("--config")
        .arg(&config)
        .assert()
        .success()
        .stdout(predicate::str::contains("tool"))
        .stdout(predicate::str::contains("hook:"))
        .stdout(predicate::str::contains(
            canonical_hook.display().to_string(),
        ));
}

#[test]
fn shim_regenerate_rebuilds_a_cleared_shim_directory() {
    let (dir, config) = isolated();
    let tool = tool_folder(dir.path(), "node", &["18.20"]);

    vmanager()
        .arg("use")
        .arg(&tool)
        .arg("18.20")
        .arg("--config")
        .arg(&config)
        .assert()
        .success();
    std::fs::remove_file(tool.join("shim").join("tool.ps1")).unwrap();
    assert!(!tool.join("shim").join("tool.ps1").exists());

    vmanager()
        .args(["shim", "regenerate", "--folder"])
        .arg(&tool)
        .arg("--config")
        .arg(&config)
        .assert()
        .success()
        .stdout(predicate::str::contains("created"));

    assert!(tool.join("shim").join("tool.ps1").is_file());
}

#[test]
fn a_same_folder_exe_name_collision_names_both_paths_and_exits_with_failure() {
    let (dir, config) = isolated();
    let tool = tool_folder(dir.path(), "node", &["18.20"]);
    // Two exes resolving to `node`: one at the root, one in `bin\`.
    std::fs::create_dir_all(tool.join("18.20").join("bin")).unwrap();
    std::fs::write(tool.join("18.20").join("node.exe"), b"a").unwrap();
    std::fs::write(tool.join("18.20").join("bin").join("node.exe"), b"b").unwrap();

    vmanager()
        .arg("use")
        .arg(&tool)
        .arg("18.20")
        .arg("--config")
        .arg(&config)
        .assert()
        .code(1)
        .stderr(
            predicate::str::contains(Path::new("current").join("node.exe").to_string_lossy()).and(
                predicate::str::contains(
                    Path::new("current")
                        .join("bin")
                        .join("node.exe")
                        .to_string_lossy(),
                ),
            ),
        );

    // The link is still set; only the shim regeneration failed.
    assert_eq!(link::current(&tool).unwrap().as_deref(), Some("18.20"));
}

#[test]
fn a_dry_run_sweep_does_not_regenerate_shims() {
    let (dir, config) = isolated();
    let tool = tool_folder(dir.path(), "node", &["18.20", "20.11"]);

    vmanager()
        .args(["folder", "add"])
        .arg(&tool)
        .arg("--config")
        .arg(&config)
        .assert()
        .success();
    // Created empty by `folder add`.
    assert_eq!(std::fs::read_dir(tool.join("shim")).unwrap().count(), 0);

    vmanager()
        .args(["run", "--dry-run", "--config"])
        .arg(&config)
        .assert()
        .success();

    assert_eq!(
        std::fs::read_dir(tool.join("shim")).unwrap().count(),
        0,
        "a dry run must not write shim scripts either"
    );
}

#[test]
fn run_recovers_the_shim_after_the_active_version_gets_archived() {
    let (dir, config) = isolated();
    let tool = dir.path().join("node");
    // Different layouts, so the shim content must change when discovery falls back.
    std::fs::create_dir_all(tool.join("18.20")).unwrap();
    std::fs::write(tool.join("18.20").join("tool.exe"), b"old").unwrap();
    std::fs::create_dir_all(tool.join("20.11").join("bin")).unwrap();
    std::fs::write(tool.join("20.11").join("bin").join("tool.exe"), b"new").unwrap();

    vmanager()
        .arg("use")
        .arg(&tool)
        .arg("18.20")
        .arg("--config")
        .arg(&config)
        .assert()
        .success();
    let before = std::fs::read_to_string(tool.join("shim").join("tool.ps1")).unwrap();
    assert!(before.contains("current\\tool.exe"), "{before}");

    vmanager()
        .args(["folder", "add"])
        .arg(&tool)
        .arg("--config")
        .arg(&config)
        .arg("--keep")
        .arg("1")
        .assert()
        .success();

    // Keeping only the newest archives 18.20, the version `current` points at.
    vmanager()
        .args(["run", "--config"])
        .arg(&config)
        .assert()
        .success()
        .stdout(predicate::str::contains("archived 18.20"));

    // `current` is dangling; discovery falls back to 20.11 and the shim is rewritten to match.
    let after = std::fs::read_to_string(tool.join("shim").join("tool.ps1")).unwrap();
    assert!(after.contains("current\\bin\\tool.exe"), "{after}");
}
