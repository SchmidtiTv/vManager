use super::*;

/// A tool folder with versions `1.0` and `2.0`, `current` at `2.0`, and the shim path for `command`.
fn two_versions(root: &Path, command: &str) -> (PathBuf, PathBuf) {
    let tool_dir = root.join("node");
    write_exes(&tool_dir.join("1.0"), &[&format!("{command}.exe")]);
    write_exes(&tool_dir.join("2.0"), &[&format!("{command}.exe")]);
    write_exes(
        &tool_dir.join(link::LINK_NAME),
        &[&format!("{command}.exe")],
    );
    let shim = tool_dir.join(SHIM_DIR_NAME).join(format!("{command}.exe"));
    (tool_dir, shim)
}

fn pin(dir: &Path, content: &str) {
    std::fs::create_dir_all(dir).unwrap();
    std::fs::write(dir.join(crate::pinfile::FILE_NAME), content).unwrap();
}

#[test]
fn without_a_pin_the_current_version_runs() {
    let dir = tempfile::tempdir().unwrap();
    let (tool_dir, shim) = two_versions(dir.path(), "node");

    let launch = resolve(&shim, dir.path()).unwrap();
    assert_eq!(
        launch.program,
        tool_dir.join(link::LINK_NAME).join("node.exe")
    );
    assert!(launch.args.is_empty());
}

#[test]
fn a_pin_in_a_parent_directory_selects_its_version() {
    let dir = tempfile::tempdir().unwrap();
    let (tool_dir, shim) = two_versions(dir.path(), "node");
    let project = dir.path().join("project");
    pin(&project, "node = \"1.0\"\n");
    let nested = project.join("src").join("deep");
    std::fs::create_dir_all(&nested).unwrap();

    let launch = resolve(&shim, &nested).unwrap();
    assert_eq!(launch.program, tool_dir.join("1.0").join("node.exe"));
}

#[test]
fn a_nearer_pin_file_without_this_tool_is_skipped() {
    let dir = tempfile::tempdir().unwrap();
    let (tool_dir, shim) = two_versions(dir.path(), "node");
    let project = dir.path().join("project");
    pin(&project, "node = \"1.0\"\n");
    let sub = project.join("sub");
    pin(&sub, "godot = \"4.3\"\n");

    let launch = resolve(&shim, &sub).unwrap();
    assert_eq!(launch.program, tool_dir.join("1.0").join("node.exe"));
}

#[test]
fn a_pinned_version_that_is_not_unpacked_is_an_error_not_current() {
    let dir = tempfile::tempdir().unwrap();
    let (_, shim) = two_versions(dir.path(), "node");
    pin(dir.path(), "node = \"3.0\"\n");

    let err = resolve(&shim, dir.path()).unwrap_err();
    assert!(matches!(err, Error::Pin(_)), "{err}");
    assert!(err.to_string().contains("3.0"), "{err}");
}

#[test]
fn an_unreadable_or_escaping_pin_is_an_error_not_current() {
    let dir = tempfile::tempdir().unwrap();
    let (_, shim) = two_versions(dir.path(), "node");

    pin(dir.path(), "node = 1.0\n");
    assert!(matches!(resolve(&shim, dir.path()), Err(Error::Pin(_))));

    pin(dir.path(), "node = \"..\\\\evil\"\n");
    assert!(matches!(resolve(&shim, dir.path()), Err(Error::Pin(_))));
}

#[test]
fn a_missing_current_link_says_how_to_set_it() {
    let dir = tempfile::tempdir().unwrap();
    let tool_dir = dir.path().join("node");
    write_exes(&tool_dir.join("1.0"), &["node.exe"]);
    let shim = tool_dir.join(SHIM_DIR_NAME).join("node.exe");

    let err = resolve(&shim, dir.path()).unwrap_err();
    assert!(err.to_string().contains("vmanager use"), "{err}");
}

#[test]
fn the_target_is_found_in_bin_with_the_same_priority_as_discovery() {
    let dir = tempfile::tempdir().unwrap();
    write_exes(dir.path(), &["bin\\npm.ps1", "bin\\npm.cmd"]);

    let target = find_target(dir.path(), "npm").unwrap().unwrap();
    assert_eq!(target, dir.path().join("bin").join("npm.cmd"));
    assert!(find_target(dir.path(), "missing").unwrap().is_none());
}

#[test]
fn scripts_go_through_their_interpreter() {
    let dir = tempfile::tempdir().unwrap();
    let tool_dir = dir.path().join("node");
    write_exes(
        &tool_dir.join(link::LINK_NAME),
        &["deploy.ps1", "install.sh", "setup.zsh"],
    );
    let shim = |command: &str| tool_dir.join(SHIM_DIR_NAME).join(format!("{command}.exe"));

    let ps1 = resolve(&shim("deploy"), dir.path()).unwrap();
    assert_eq!(ps1.program, PathBuf::from("powershell.exe"));
    assert!(ps1.args.contains(&"-File".into()));
    assert_eq!(
        ps1.args.last().unwrap(),
        tool_dir
            .join(link::LINK_NAME)
            .join("deploy.ps1")
            .as_os_str()
    );

    assert_eq!(
        resolve(&shim("install"), dir.path()).unwrap().program,
        PathBuf::from("bash")
    );
    assert_eq!(
        resolve(&shim("setup"), dir.path()).unwrap().program,
        PathBuf::from("zsh")
    );
}
