use predicates::prelude::*;

use crate::support::*;

#[test]
fn the_config_environment_variable_is_honoured() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("from-env.toml");
    std::fs::write(&path, "keep_versions = 0\n").unwrap();

    // A file only VMANAGER_CONFIG points at must still be read and rejected.
    vmanager()
        .env("VMANAGER_CONFIG", &path)
        .arg("run")
        .assert()
        .failure()
        .stderr(predicate::str::contains("at least 1"));
}

#[test]
fn quiet_suppresses_progress_output() {
    let (dir, config) = isolated();
    let tool = tool_folder(dir.path(), "blender", &["1.0", "2.0"]);

    vmanager()
        .args(["folder", "add"])
        .arg(&tool)
        .args(["--quiet", "--config"])
        .arg(&config)
        .assert()
        .success()
        .stdout(predicate::str::is_empty());
}

#[test]
fn invalid_config_exits_with_the_config_code() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.toml");
    std::fs::write(&path, "this is not = = toml\n").unwrap();

    vmanager()
        .args(["run", "--config"])
        .arg(&path)
        .assert()
        .code(3)
        .stderr(predicate::str::contains("invalid config file"))
        .stderr(predicate::str::contains("caused by:"));
}

#[test]
fn an_unknown_config_key_is_rejected() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.toml");
    std::fs::write(&path, "keep_verisons = 3\n").unwrap();

    // Typos in a hand-written file must surface rather than be ignored.
    vmanager()
        .args(["run", "--config"])
        .arg(&path)
        .assert()
        .code(3);
}

#[test]
fn logs_go_to_stderr_not_stdout() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.toml");

    // `-vv` enables debug logging, which reports the missing config file.
    vmanager()
        .args(["list", "-vv", "--config"])
        .arg(&path)
        .assert()
        .success()
        .stdout(predicate::str::contains("DEBUG").not())
        .stderr(predicate::str::contains("no config file"));
}

#[test]
fn a_keep_of_zero_is_a_usage_error() {
    let (_dir, config) = isolated();

    vmanager()
        .args(["run", "--keep", "0", "--config"])
        .arg(&config)
        .assert()
        .code(2);
}

#[test]
fn an_invalid_keep_versions_is_a_config_error() {
    let (dir, config) = isolated();
    std::fs::write(
        &config,
        format!(
            "data_dir = '{}'\nkeep_versions = 0\n",
            dir.path().join("data").display()
        ),
    )
    .unwrap();

    vmanager()
        .args(["run", "--config"])
        .arg(&config)
        .assert()
        .failure()
        .stderr(predicate::str::contains("at least 1"));
}
