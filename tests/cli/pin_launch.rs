#[cfg(windows)]
#[test]
fn a_shim_launches_the_version_pinned_for_its_working_directory() {
    let (dir, config, tool, project) = pinned_setup(&["1.0", "2.0"]);
    for version in ["1.0", "2.0"] {
        // A `.bat` that says which version ran, in place of the dummy exe.
        std::fs::remove_file(tool.join(version).join("tool.exe")).unwrap();
        std::fs::write(
            tool.join(version).join("tool.bat"),
            format!("@echo node {version}\r\n"),
        )
        .unwrap();
    }

    vmanager()
        .arg("use")
        .arg(&tool)
        .arg("2.0")
        .arg("--config")
        .arg(&config)
        .assert()
        .success();
    vmanager()
        .current_dir(&project)
        .args(["pin", "node", "1.0", "--config"])
        .arg(&config)
        .assert()
        .success();

    let shim = tool.join("shim").join("tool.ps1");
    let launch = |cwd: &std::path::Path| {
        let output = std::process::Command::new("powershell")
            .args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-File"])
            .arg(&shim)
            .current_dir(cwd)
            .output()
            .unwrap();
        String::from_utf8_lossy(&output.stdout).into_owned()
    };

    // A subdirectory finds the pin file above it.
    let nested = project.join("src");
    std::fs::create_dir_all(&nested).unwrap();
    assert!(launch(&nested).contains("node 1.0"));
    // Outside the project, `current` applies.
    assert!(launch(dir.path()).contains("node 2.0"));

    // The `.cmd` launcher, for callers that cannot run a `.ps1`, behaves the same.
    let launcher = tool.join("shim").join("tool.cmd");
    let via_cmd = |cwd: &std::path::Path| {
        let output = std::process::Command::new(&launcher)
            .current_dir(cwd)
            .output()
            .unwrap();
        String::from_utf8_lossy(&output.stdout).into_owned()
    };
    assert!(via_cmd(&nested).contains("node 1.0"));
    assert!(via_cmd(dir.path()).contains("node 2.0"));

    // Hand-written pins in any shape TOML accepts are honoured...
    let edited = dir.path().join("edited");
    std::fs::create_dir_all(&edited).unwrap();
    std::fs::write(
        edited.join(".vmanagerversions"),
        "node = '1.0'  # legacy build\n",
    )
    .unwrap();
    assert!(launch(&edited).contains("node 1.0"));

    // ...and one the shim cannot read aborts instead of running `current`.
    std::fs::write(edited.join(".vmanagerversions"), "node = 1.0\n").unwrap();
    let output = launch(&edited);
    assert!(!output.contains("node 2.0"), "{output}");

    // A pin pointing out of the tool folder never runs what it points at.
    let outside = dir.path().join("evil");
    std::fs::create_dir_all(&outside).unwrap();
    std::fs::write(outside.join("tool.bat"), "@echo escaped\r\n").unwrap();
    std::fs::write(edited.join(".vmanagerversions"), "node = \"..\\\\evil\"\n").unwrap();
    let output = launch(&edited);
    assert!(!output.contains("escaped"), "{output}");
}
