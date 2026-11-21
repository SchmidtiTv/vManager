use predicates::prelude::*;

use crate::support::*;

#[test]
fn registering_a_folder_and_sweeping_it_archives_the_oldest_versions() {
    let (dir, config) = isolated();
    let tool = tool_folder(dir.path(), "blender", &["4.1", "4.2", "4.3", "4.10"]);

    vmanager()
        .args(["folder", "add"])
        .arg(&tool)
        .arg("--config")
        .arg(&config)
        .assert()
        .success()
        .stdout(predicate::str::contains("registered"))
        .stdout(predicate::str::contains("4 version(s) present"));

    vmanager()
        .args(["run", "--config"])
        .arg(&config)
        .assert()
        .success()
        .stdout(predicate::str::contains("archived 4.1"))
        .stdout(predicate::str::contains("archived 4.2"))
        .stdout(predicate::str::contains("2 archived"));

    // 4.10 is kept and 4.2 is not: the ordering is numeric.
    assert!(tool.join("4.1.vmversion").is_file());
    assert!(tool.join("4.2.vmversion").is_file());
    assert!(!tool.join("4.1").exists());
    assert!(!tool.join("4.2").exists());
    assert!(tool.join("4.3").is_dir());
    assert!(tool.join("4.10").is_dir());

    vmanager()
        .args(["list", "--config"])
        .arg(&config)
        .assert()
        .success()
        .stdout(predicate::str::contains("keep 2, 2 unpacked, 2 archived"));
}

#[test]
fn a_second_sweep_has_nothing_left_to_do() {
    let (dir, config) = isolated();
    let tool = tool_folder(dir.path(), "godot", &["1.0", "2.0", "3.0"]);

    let sweep = || {
        let mut cmd = vmanager();
        cmd.args(["folder", "add"])
            .arg(&tool)
            .arg("--config")
            .arg(&config);
        cmd
    };
    sweep().assert().success();

    vmanager()
        .args(["run", "--config"])
        .arg(&config)
        .assert()
        .success()
        .stdout(predicate::str::contains("1 archived"));

    // The leftover .vmversion must not be mistaken for a version, or each run would eat another.
    vmanager()
        .args(["run", "--config"])
        .arg(&config)
        .assert()
        .success()
        .stdout(predicate::str::contains("nothing to archive"))
        .stdout(predicate::str::contains("0 archived"));

    assert!(tool.join("2.0").is_dir());
    assert!(tool.join("3.0").is_dir());
}

#[test]
fn a_dry_run_reports_without_touching_anything() {
    let (dir, config) = isolated();
    let tool = tool_folder(dir.path(), "blender", &["1.0", "2.0", "3.0"]);

    vmanager()
        .args(["folder", "add"])
        .arg(&tool)
        .arg("--config")
        .arg(&config)
        .assert()
        .success();

    vmanager()
        .args(["run", "--dry-run", "--config"])
        .arg(&config)
        .assert()
        .success()
        .stdout(predicate::str::contains("would archive 1.0"))
        .stdout(predicate::str::contains("dry run"));

    assert!(tool.join("1.0").is_dir(), "a dry run must not delete");
    assert!(
        !tool.join("1.0.vmversion").exists(),
        "a dry run must not write"
    );
}

#[test]
fn keep_source_writes_the_archive_but_leaves_the_folder() {
    let (dir, config) = isolated();
    let tool = tool_folder(dir.path(), "blender", &["1.0", "2.0", "3.0"]);

    vmanager()
        .args(["run", "--keep-source", "--folder"])
        .arg(&tool)
        .arg("--config")
        .arg(&config)
        .assert()
        .success()
        .stdout(predicate::str::contains("folder kept"));

    assert!(tool.join("1.0.vmversion").is_file());
    assert!(tool.join("1.0").is_dir());
}

#[test]
fn keep_is_taken_from_the_flag_then_the_folder_then_the_config() {
    let (dir, config) = isolated();

    // A per-folder override of 1 beats the configured default of 3.
    std::fs::write(
        &config,
        format!(
            "data_dir = '{}'\nkeep_versions = 3\n",
            dir.path().join("data").display()
        ),
    )
    .unwrap();

    let tool = tool_folder(dir.path(), "blender", &["1.0", "2.0", "3.0", "4.0"]);
    vmanager()
        .args(["folder", "add"])
        .arg(&tool)
        .args(["--keep", "1", "--config"])
        .arg(&config)
        .assert()
        .success();

    vmanager()
        .args(["run", "--dry-run", "--config"])
        .arg(&config)
        .assert()
        .success()
        .stdout(predicate::str::contains("keeping 1"))
        .stdout(predicate::str::contains("3 version(s) would be archived"));

    // ...and an explicit --keep beats both.
    vmanager()
        .args(["run", "--dry-run", "--keep", "2", "--config"])
        .arg(&config)
        .assert()
        .success()
        .stdout(predicate::str::contains("keeping 2"))
        .stdout(predicate::str::contains("2 version(s) would be archived"));
}

#[test]
fn a_run_with_nothing_registered_says_so() {
    let (_dir, config) = isolated();

    vmanager()
        .args(["run", "--config"])
        .arg(&config)
        .assert()
        .success()
        .stdout(predicate::str::contains("no folders registered yet"));
}

#[test]
fn folders_without_version_numbers_are_left_alone() {
    let (dir, config) = isolated();
    let tool = tool_folder(dir.path(), "blender", &["1.0", "2.0", "3.0"]);
    std::fs::create_dir(tool.join("current")).unwrap();
    std::fs::write(tool.join("current").join("tool.exe"), "live").unwrap();

    vmanager()
        .args(["run", "--folder"])
        .arg(&tool)
        .arg("--config")
        .arg(&config)
        .assert()
        .success()
        .stdout(predicate::str::contains("ignoring"))
        .stdout(predicate::str::contains("1 archived"));

    assert!(tool.join("current").is_dir(), "`current` is not a version");
    assert!(!tool.join("current.vmversion").exists());
}
