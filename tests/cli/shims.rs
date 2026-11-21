use vmanager::link;

use crate::support::*;

#[test]
fn folder_add_creates_an_empty_shim_directory() {
    let (dir, config) = isolated();
    let tool = tool_folder(dir.path(), "blender", &["4.1"]);

    vmanager()
        .args(["folder", "add"])
        .arg(&tool)
        .arg("--config")
        .arg(&config)
        .assert()
        .success();

    let shim_dir = tool.join("shim");
    assert!(shim_dir.is_dir());
    assert_eq!(std::fs::read_dir(&shim_dir).unwrap().count(), 0);
}

#[test]
fn folder_remove_leaves_the_shim_directory_and_its_scripts_on_disk() {
    let (dir, config) = isolated();
    let tool = tool_folder(dir.path(), "blender", &["4.1"]);

    vmanager()
        .args(["folder", "add"])
        .arg(&tool)
        .arg("--config")
        .arg(&config)
        .assert()
        .success();
    vmanager()
        .arg("use")
        .arg(&tool)
        .arg("4.1")
        .arg("--config")
        .arg(&config)
        .assert()
        .success();
    assert!(tool.join("shim").join("tool.ps1").is_file());

    vmanager()
        .args(["folder", "remove"])
        .arg(&tool)
        .arg("--config")
        .arg(&config)
        .assert()
        .success();

    // "nothing on disk is touched" applies to `shim\` too.
    assert!(tool.join("shim").join("tool.ps1").is_file());
}

#[test]
fn use_populates_a_shim_for_every_discovered_exe() {
    let (dir, config) = isolated();
    let tool = tool_folder(dir.path(), "node", &["18.20", "20.11"]);

    vmanager()
        .arg("use")
        .arg(&tool)
        .arg("20.11")
        .arg("--config")
        .arg(&config)
        .assert()
        .success();

    let script = tool.join("shim").join("tool.ps1");
    assert!(script.is_file());
    let content = std::fs::read_to_string(&script).unwrap();
    assert!(content.contains("DO NOT EDIT"), "{content}");
    // Resolved through `current`, not baked to `20.11`.
    assert!(content.contains("current\\tool.exe"), "{content}");
    assert!(!content.contains("20.11"), "{content}");
}

#[test]
fn use_shims_ps1_bat_sh_and_zsh_scripts_alongside_exes() {
    let (dir, config) = isolated();
    let tool = dir.path().join("mixed");
    let version = tool.join("1.0");
    std::fs::create_dir_all(&version).unwrap();
    std::fs::write(version.join("tool.exe"), b"exe").unwrap();
    std::fs::write(version.join("deploy.ps1"), b"# deploy").unwrap();
    std::fs::write(version.join("build.bat"), b"@echo build").unwrap();
    std::fs::write(version.join("install.sh"), b"#!/bin/sh\necho install").unwrap();
    std::fs::write(version.join("setup.zsh"), b"#!/bin/zsh\necho setup").unwrap();

    vmanager()
        .arg("use")
        .arg(&tool)
        .arg("1.0")
        .arg("--config")
        .arg(&config)
        .assert()
        .success();

    let shim_dir = tool.join("shim");
    for command in ["tool", "deploy", "build", "install", "setup"] {
        assert!(
            shim_dir.join(format!("{command}.ps1")).is_file(),
            "expected a shim for {command}"
        );
    }

    let sh_shim = std::fs::read_to_string(shim_dir.join("install.ps1")).unwrap();
    assert!(
        sh_shim.contains("& bash $Exe @args"),
        "a .sh target should be launched through bash: {sh_shim}"
    );

    let zsh_shim = std::fs::read_to_string(shim_dir.join("setup.ps1")).unwrap();
    assert!(
        zsh_shim.contains("& zsh $Exe @args"),
        "a .zsh target should be launched through zsh: {zsh_shim}"
    );

    let ps1_shim = std::fs::read_to_string(shim_dir.join("deploy.ps1")).unwrap();
    assert!(
        ps1_shim.contains("& $Exe @args"),
        "a .ps1 target should be launched directly: {ps1_shim}"
    );

    let bat_shim = std::fs::read_to_string(shim_dir.join("build.ps1")).unwrap();
    assert!(
        bat_shim.contains("& $Exe @args"),
        "a .bat target should be launched directly: {bat_shim}"
    );
}

#[test]
fn switching_to_a_version_with_the_same_exe_set_does_not_rewrite_the_shim() {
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
    let script = tool.join("shim").join("tool.ps1");
    let before = std::fs::metadata(&script).unwrap().modified().unwrap();

    std::thread::sleep(std::time::Duration::from_millis(20));
    vmanager()
        .arg("use")
        .arg(&tool)
        .arg("20.11")
        .arg("--config")
        .arg(&config)
        .assert()
        .success();

    let after = std::fs::metadata(&script).unwrap().modified().unwrap();
    assert_eq!(
        before, after,
        "the junction alone should retarget the shim; the file itself must not be rewritten"
    );
    assert_eq!(link::current(&tool).unwrap().as_deref(), Some("20.11"));
}
