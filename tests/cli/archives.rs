use predicates::prelude::*;

use crate::support::*;

#[test]
fn an_existing_archive_is_skipped_until_forced() {
    let (dir, config) = isolated();
    let tool = tool_folder(dir.path(), "blender", &["1.0", "2.0", "3.0"]);
    std::fs::write(tool.join("1.0.vmversion"), b"left over from something else").unwrap();

    let sweep = || {
        let mut cmd = vmanager();
        cmd.args(["run", "--folder"])
            .arg(&tool)
            .arg("--config")
            .arg(&config);
        cmd
    };

    sweep()
        .assert()
        .success()
        .stdout(predicate::str::contains("skipped 1.0"))
        .stdout(predicate::str::contains("--force"));
    assert!(tool.join("1.0").is_dir(), "the folder must survive a skip");

    sweep()
        .arg("--force")
        .assert()
        .success()
        .stdout(predicate::str::contains("archived 1.0"));
    assert!(!tool.join("1.0").exists());
}

#[test]
fn the_archive_of_a_swept_version_restores_it() {
    let (dir, config) = isolated();
    let tool = tool_folder(dir.path(), "blender", &["1.0", "2.0", "3.0"]);

    vmanager()
        .args(["run", "--folder"])
        .arg(&tool)
        .arg("--config")
        .arg(&config)
        .assert()
        .success();

    // Archiving rather than deleting means the old version can come back intact.
    let restored = dir.path().join("restored");
    sevenz_rust2::decompress_file(tool.join("1.0.vmversion"), &restored).unwrap();
    assert_eq!(
        std::fs::read_to_string(restored.join("1.0").join("tool.exe")).unwrap(),
        "blender 1.0"
    );
}

#[test]
fn archives_from_before_the_vmversion_extension_are_renamed_by_run() {
    let (dir, config) = isolated();
    let tool = tool_folder(dir.path(), "blender", &["4.1", "4.2", "4.3"]);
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

    // What an older vmanager would have left behind.
    std::fs::rename(tool.join("4.1.vmversion"), tool.join("4.1.7z")).unwrap();

    vmanager()
        .args(["run", "--dry-run", "--config"])
        .arg(&config)
        .assert()
        .success();
    assert!(tool.join("4.1.7z").is_file(), "a dry run must not rename");

    vmanager()
        .args(["run", "--config"])
        .arg(&config)
        .assert()
        .success()
        .stdout(predicate::str::contains("renamed 4.1.7z -> 4.1.vmversion"));
    assert!(tool.join("4.1.vmversion").is_file());

    // The database record followed the file, so the original size is known.
    vmanager()
        .args(["list", "--config"])
        .arg(&config)
        .assert()
        .success()
        .stdout(predicate::str::contains("from"))
        .stdout(predicate::str::contains("not in the database").not());
}

#[test]
fn one_broken_folder_does_not_stop_the_others() {
    let (dir, config) = isolated();
    let healthy = tool_folder(dir.path(), "blender", &["1.0", "2.0", "3.0"]);
    let gone = dir.path().join("unplugged-drive");
    std::fs::create_dir(&gone).unwrap();

    for folder in [&healthy, &gone] {
        vmanager()
            .args(["folder", "add"])
            .arg(folder)
            .arg("--config")
            .arg(&config)
            .assert()
            .success();
    }
    // `remove_dir_all`: `folder add` creates an empty `shim\` inside.
    std::fs::remove_dir_all(&gone).unwrap();

    // The missing folder fails the run only after the healthy one is swept.
    vmanager()
        .args(["run", "--config"])
        .arg(&config)
        .assert()
        .failure()
        .stdout(predicate::str::contains("1 archived"))
        .stderr(predicate::str::contains("not found"));

    assert!(healthy.join("1.0.vmversion").is_file());
}

#[test]
fn sweeping_an_unregistered_folder_works_without_registering_it() {
    let (dir, config) = isolated();
    let tool = tool_folder(dir.path(), "blender", &["1.0", "2.0", "3.0"]);

    vmanager()
        .args(["run", "--folder"])
        .arg(&tool)
        .arg("--config")
        .arg(&config)
        .assert()
        .success()
        .stdout(predicate::str::contains("1 archived"));

    // Sweeping without registering leaves the registry empty...
    vmanager()
        .args(["list", "--config"])
        .arg(&config)
        .assert()
        .success()
        .stdout(predicate::str::contains("no folders registered yet"));

    // ...but the archive is still on disk and the folder still gone.
    assert!(tool.join("1.0.vmversion").is_file());
    assert!(!tool.join("1.0").exists());
}
