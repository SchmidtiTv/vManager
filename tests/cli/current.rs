use predicates::prelude::*;
use vmanager::link;

use crate::support::*;

#[test]
fn use_points_current_at_a_version_and_reports_it_back() {
    // `isolated`: setting a version opens the database, which must not be the real one.
    let (dir, config) = isolated();
    let tool = tool_folder(dir.path(), "node", &["18.20", "20.11"]);

    vmanager()
        .arg("use")
        .arg(&tool)
        .arg("20.11")
        .arg("--config")
        .arg(&config)
        .assert()
        .success()
        .stdout(predicate::str::contains("current"))
        .stdout(predicate::str::contains("20.11"));

    // Asking again with no version reports what it is currently set to.
    vmanager()
        .arg("use")
        .arg(&tool)
        .arg("--config")
        .arg(&config)
        .assert()
        .success()
        .stdout(predicate::str::contains("20.11"));

    // `list` marks the entry it points at.
    vmanager()
        .args(["list", "--folder"])
        .arg(&tool)
        .arg("--config")
        .arg(&config)
        .assert()
        .success()
        .stdout(predicate::str::contains("20.11").and(predicate::str::contains("(current)")))
        .stdout(predicate::str::contains("18.20  unpacked\n"));
}

#[test]
fn use_can_be_repointed_and_then_cleared() {
    let (dir, config) = isolated();
    let tool = tool_folder(dir.path(), "node", &["18.20", "20.11"]);

    vmanager()
        .arg("use")
        .arg(&tool)
        .arg("18.20")
        .arg("--config")
        .arg(&config)
        .assert()
        .success();
    vmanager()
        .arg("use")
        .arg(&tool)
        .arg("20.11")
        .arg("--config")
        .arg(&config)
        .assert()
        .success();

    vmanager()
        .arg("use")
        .arg(&tool)
        .arg("--config")
        .arg(&config)
        .assert()
        .success()
        .stdout(predicate::str::contains("20.11"));

    vmanager()
        .arg("use")
        .arg(&tool)
        .arg("--clear")
        .arg("--config")
        .arg(&config)
        .assert()
        .success()
        .stdout(predicate::str::contains("cleared"));

    vmanager()
        .arg("use")
        .arg(&tool)
        .arg("--config")
        .arg(&config)
        .assert()
        .success()
        .stdout(predicate::str::contains("no current link"));
}

#[test]
fn use_on_a_version_that_does_not_exist_is_not_found() {
    let (dir, config) = isolated();
    let tool = tool_folder(dir.path(), "node", &["18.20"]);

    vmanager()
        .arg("use")
        .arg(&tool)
        .arg("99.0")
        .arg("--config")
        .arg(&config)
        .assert()
        .code(4);
}

#[test]
fn use_and_a_version_number_conflict_with_clear() {
    let (dir, config) = isolated();
    let tool = tool_folder(dir.path(), "node", &["18.20"]);

    vmanager()
        .arg("use")
        .arg(&tool)
        .arg("18.20")
        .arg("--clear")
        .arg("--config")
        .arg(&config)
        .assert()
        .code(2);
}

#[test]
fn the_current_link_is_not_swept_as_a_version() {
    let (dir, config) = isolated();
    let tool = tool_folder(dir.path(), "node", &["18.20", "20.11"]);

    // Points at the surviving version so the link does not also go stale.
    vmanager()
        .arg("use")
        .arg(&tool)
        .arg("20.11")
        .arg("--config")
        .arg(&config)
        .assert()
        .success();

    vmanager()
        .args(["folder", "add"])
        .arg(&tool)
        .arg("--config")
        .arg(&config)
        .arg("--keep")
        .arg("1")
        .assert()
        .success();

    // The `current` link beside the versions must never be mistaken for one.
    vmanager()
        .args(["run", "--config"])
        .arg(&config)
        .assert()
        .success()
        .stdout(predicate::str::contains("archived 18.20"));

    assert_eq!(link::current(&tool).unwrap().as_deref(), Some("20.11"));
    assert!(tool.join("20.11").is_dir());
}
