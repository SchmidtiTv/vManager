use predicates::prelude::*;

use crate::support::*;

#[test]
fn list_shows_archived_and_unpacked_versions_oldest_first() {
    let (dir, config) = isolated();
    let tool = tool_folder(dir.path(), "blender", &["4.1", "4.2", "4.3", "4.10"]);

    vmanager()
        .args(["folder", "add"])
        .arg(&tool)
        .arg("--config")
        .arg(&config)
        .assert()
        .success();
    vmanager()
        .args(["run", "--config"])
        .arg(&config)
        .assert()
        .success();

    let rendered = String::from_utf8(
        vmanager()
            .args(["list", "--config"])
            .arg(&config)
            .assert()
            .success()
            .get_output()
            .stdout
            .clone(),
    )
    .unwrap();

    // Oldest first, archives above unpacked versions, 4.10 last.
    let order: Vec<&str> = rendered
        .lines()
        .filter_map(|line| line.strip_prefix("  "))
        .map(|line| line.split_whitespace().next().unwrap_or_default())
        .collect();
    assert_eq!(order, ["4.1", "4.2", "4.3", "4.10"], "got:\n{rendered}");

    assert!(
        rendered.contains("keep 2, 2 unpacked, 2 archived"),
        "{rendered}"
    );
    assert!(rendered.contains("archived"), "{rendered}");
    assert!(rendered.contains("unpacked"), "{rendered}");
    // The original size comes from the database, not from the .vmversion.
    assert!(rendered.contains("in 1 file(s)"), "{rendered}");
}

#[test]
fn list_can_be_narrowed_to_one_state_or_one_folder() {
    let (dir, config) = isolated();
    let blender = tool_folder(dir.path(), "blender", &["1.0", "2.0", "3.0"]);
    let godot = tool_folder(dir.path(), "godot", &["1.0", "2.0"]);

    for folder in [&blender, &godot] {
        vmanager()
            .args(["folder", "add"])
            .arg(folder)
            .arg("--config")
            .arg(&config)
            .assert()
            .success();
    }
    vmanager()
        .args(["run", "--config"])
        .arg(&config)
        .assert()
        .success();

    vmanager()
        .args(["list", "--archived", "--config"])
        .arg(&config)
        .assert()
        .success()
        .stdout(predicate::str::contains("archived"))
        .stdout(predicate::str::contains("unpacked\n").not());

    vmanager()
        .args(["list", "--unpacked", "--config"])
        .arg(&config)
        .assert()
        .success()
        .stdout(predicate::str::contains("archived  ").not());

    vmanager()
        .args(["list", "--folder"])
        .arg(&godot)
        .arg("--config")
        .arg(&config)
        .assert()
        .success()
        .stdout(predicate::str::contains("godot"))
        .stdout(predicate::str::contains("blender").not());
}

#[test]
fn list_reports_an_archive_the_database_has_never_seen() {
    let (dir, config) = isolated();
    let tool = tool_folder(dir.path(), "blender", &["2.0"]);
    // An archive with no database record must still be listed.
    std::fs::write(tool.join("1.0.vmversion"), b"pretend archive").unwrap();

    vmanager()
        .args(["list", "--folder"])
        .arg(&tool)
        .arg("--config")
        .arg(&config)
        .assert()
        .success()
        .stdout(predicate::str::contains("1.0"))
        .stdout(predicate::str::contains("not in the database"));
}

#[test]
fn list_survives_a_folder_that_has_gone_missing() {
    let (dir, config) = isolated();
    let tool = tool_folder(dir.path(), "blender", &["1.0", "2.0"]);

    vmanager()
        .args(["folder", "add"])
        .arg(&tool)
        .arg("--config")
        .arg(&config)
        .assert()
        .success();
    std::fs::remove_dir_all(&tool).unwrap();

    vmanager()
        .args(["list", "--config"])
        .arg(&config)
        .assert()
        .success()
        .stdout(predicate::str::contains("unavailable"));
}
