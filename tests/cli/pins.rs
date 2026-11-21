use predicates::prelude::*;

use crate::support::*;

#[test]
fn a_pinned_version_is_written_to_the_directory_and_survives_the_sweep() {
    let (_dir, config, tool, project) = pinned_setup(&["1.0", "2.0", "3.0"]);

    vmanager()
        .current_dir(&project)
        .args(["pin", "node", "1.0", "--config"])
        .arg(&config)
        .assert()
        .success()
        .stdout(predicate::str::contains("pinned node -> 1.0"));

    let content = std::fs::read_to_string(project.join(".vmanagerversions")).unwrap();
    assert!(content.contains("\"node\" = \"1.0\""), "{content}");

    vmanager()
        .args(["run", "--config"])
        .arg(&config)
        .assert()
        .success()
        .stdout(predicate::str::contains("keeping 1.0 (pinned by"))
        .stdout(predicate::str::contains(
            "0 archived, 0 skipped, 1 protected",
        ));
    assert!(tool.join("1.0").is_dir());

    vmanager()
        .current_dir(&project)
        .args(["pin", "node", "--config"])
        .arg(&config)
        .assert()
        .success()
        .stdout(predicate::str::contains("node -> 1.0"));
}

#[test]
fn pinning_an_archived_version_unpacks_it() {
    let (_dir, config, tool, project) = pinned_setup(&["1.0", "2.0", "3.0"]);

    vmanager()
        .args(["run", "--config"])
        .arg(&config)
        .assert()
        .success();
    assert!(tool.join("1.0.vmversion").is_file());

    vmanager()
        .current_dir(&project)
        .args(["pin", "node", "1.0", "--config"])
        .arg(&config)
        .assert()
        .success()
        .stdout(predicate::str::contains("unpacked node 1.0"));

    assert_eq!(
        std::fs::read_to_string(tool.join("1.0").join("tool.exe")).unwrap(),
        "node 1.0"
    );
    assert!(!tool.join("1.0.vmversion").exists());
}

#[test]
fn a_cleared_or_deleted_pin_no_longer_protects_its_version() {
    let (_dir, config, tool, project) = pinned_setup(&["1.0", "2.0", "3.0"]);

    vmanager()
        .current_dir(&project)
        .args(["pin", "node", "1.0", "--config"])
        .arg(&config)
        .assert()
        .success();
    vmanager()
        .current_dir(&project)
        .args(["pin", "node", "--clear", "--config"])
        .arg(&config)
        .assert()
        .success()
        .stdout(predicate::str::contains("unpinned node"));

    vmanager()
        .current_dir(&project)
        .args(["pin", "node", "--clear", "--config"])
        .arg(&config)
        .assert()
        .code(4);

    vmanager()
        .current_dir(&project)
        .args(["pin", "node", "1.0", "--config"])
        .arg(&config)
        .assert()
        .success();
    std::fs::remove_file(project.join(".vmanagerversions")).unwrap();

    vmanager()
        .args(["run", "--config"])
        .arg(&config)
        .assert()
        .success()
        .stderr(predicate::str::contains("pin file no longer exists"))
        .stdout(predicate::str::contains("archived 1.0"));
    assert!(tool.join("1.0.vmversion").is_file());
}

#[test]
fn pinning_an_unknown_version_or_tool_is_not_found() {
    let (_dir, config, _tool, project) = pinned_setup(&["1.0"]);

    vmanager()
        .current_dir(&project)
        .args(["pin", "node", "9.9", "--config"])
        .arg(&config)
        .assert()
        .code(4);
    vmanager()
        .current_dir(&project)
        .args(["pin", "python", "3.12", "--config"])
        .arg(&config)
        .assert()
        .code(4);
    assert!(!project.join(".vmanagerversions").exists());
}

#[test]
fn an_unparseable_pin_file_stops_the_sweep_before_anything_is_archived() {
    let (_dir, config, tool, project) = pinned_setup(&["1.0", "2.0", "3.0"]);

    vmanager()
        .current_dir(&project)
        .args(["pin", "node", "2.0", "--config"])
        .arg(&config)
        .assert()
        .success();
    std::fs::write(project.join(".vmanagerversions"), "node = 1\n").unwrap();

    vmanager()
        .args(["run", "--config"])
        .arg(&config)
        .assert()
        .code(1)
        .stderr(predicate::str::contains("not a valid pin file"));
    assert!(tool.join("1.0").is_dir());
}

#[test]
fn the_pin_menu_refuses_to_open_without_a_terminal() {
    let (_dir, config, _tool, project) = pinned_setup(&["1.0"]);

    vmanager()
        .current_dir(&project)
        .args(["pin", "--config"])
        .arg(&config)
        .assert()
        .code(1)
        .stderr(predicate::str::contains("interactive terminal"));
}
