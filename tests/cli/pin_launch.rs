use std::path::Path;

use crate::support::*;

/// A script that prints which version ran, in place of the stand-in exe.
fn version_script(dir: &Path, version: &str) {
    std::fs::remove_file(dir.join("tool.exe")).unwrap();
    if cfg!(windows) {
        std::fs::write(dir.join("tool.bat"), format!("@echo node {version}\r\n")).unwrap();
    } else {
        std::fs::write(dir.join("tool.sh"), format!("echo node {version}\n")).unwrap();
    }
}

#[test]
fn a_shim_launches_the_version_pinned_for_its_working_directory() {
    let (dir, config, tool, project) = pinned_setup(&["1.0", "2.0"]);
    for version in ["1.0", "2.0"] {
        version_script(&tool.join(version), version);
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

    let launch = |cwd: &Path| {
        let output = std::process::Command::new(shim(&tool, "tool"))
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
    version_script_at(&outside);
    std::fs::write(edited.join(".vmanagerversions"), "node = \"../evil\"\n").unwrap();
    let output = launch(&edited);
    assert!(!output.contains("escaped"), "{output}");
}

fn version_script_at(dir: &Path) {
    if cfg!(windows) {
        std::fs::write(dir.join("tool.bat"), "@echo escaped\r\n").unwrap();
    } else {
        std::fs::write(dir.join("tool.sh"), "echo escaped\n").unwrap();
    }
}

#[test]
fn a_shim_passes_arguments_and_the_exit_code_through() {
    let (_dir, config, tool, project) = pinned_setup(&["1.0"]);
    let version = tool.join("1.0");
    std::fs::remove_file(version.join("tool.exe")).unwrap();
    if cfg!(windows) {
        std::fs::write(version.join("tool.bat"), "@echo args %*\r\n@exit /b 7\r\n").unwrap();
    } else {
        std::fs::write(version.join("tool.sh"), "echo args \"$@\"\nexit 7\n").unwrap();
    }
    vmanager()
        .arg("use")
        .arg(&tool)
        .arg("1.0")
        .arg("--config")
        .arg(&config)
        .assert()
        .success();

    let output = std::process::Command::new(shim(&tool, "tool"))
        .args(["one", "two"])
        .current_dir(&project)
        .output()
        .unwrap();
    assert!(
        String::from_utf8_lossy(&output.stdout).contains("args one two"),
        "{output:?}"
    );
    assert_eq!(output.status.code(), Some(7));
}
