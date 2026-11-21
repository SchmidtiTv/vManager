use super::*;

#[test]
fn ensure_dir_creates_an_empty_shim_folder() {
    let dir = tempfile::tempdir().unwrap();
    let shim_dir = ensure_dir(dir.path()).unwrap();
    assert!(shim_dir.is_dir());
    assert_eq!(shim_dir, dir.path().join(SHIM_DIR_NAME));
    // Idempotent: a second call must not fail or clear the dir.
    std::fs::write(shim_dir.join("node.ps1"), "x").unwrap();
    ensure_dir(dir.path()).unwrap();
    assert!(shim_dir.join("node.ps1").exists());
}

#[test]
fn discovers_exes_under_current_when_it_is_set() {
    let dir = tempfile::tempdir().unwrap();
    let root = tool(
        dir.path(),
        "22.16.0",
        &["node.exe", "bin\\npm.exe"],
        Some("22.16.0"),
    );

    let entries = discover(&root).unwrap();
    assert_eq!(commands(&entries), ["node", "npm"]);

    let npm = entries.iter().find(|e| e.command == "npm").unwrap();
    assert_eq!(npm.relative, "bin\\npm.exe");
}

#[test]
fn discovers_cmd_bat_ps1_sh_and_zsh_scripts_alongside_exes() {
    let dir = tempfile::tempdir().unwrap();
    let root = tool(
        dir.path(),
        "1.0",
        &[
            "node.exe",
            "deploy.ps1",
            "build.bat",
            "corepack.cmd",
            "install.sh",
            "setup.zsh",
        ],
        Some("1.0"),
    );

    let entries = discover(&root).unwrap();
    assert_eq!(
        commands(&entries),
        ["build", "corepack", "deploy", "install", "node", "setup"]
    );
}

#[test]
fn one_name_in_one_folder_picks_the_highest_priority_extension() {
    let dir = tempfile::tempdir().unwrap();
    let root = tool(
        dir.path(),
        "1.0",
        &["install.ps1", "install.exe", "npm.ps1", "npm.cmd"],
        Some("1.0"),
    );

    let entries = discover(&root).unwrap();
    let relative: Vec<&str> = entries
        .iter()
        .map(|entry| entry.relative.as_str())
        .collect();
    assert_eq!(relative, ["install.exe", "npm.cmd"]);
}

#[test]
fn falls_back_to_the_newest_unpacked_version_without_current() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    std::fs::create_dir_all(root.join("1.0")).unwrap();
    std::fs::write(root.join("1.0").join("tool.exe"), b"old").unwrap();
    std::fs::create_dir_all(root.join("2.0")).unwrap();
    std::fs::write(root.join("2.0").join("tool.exe"), b"new").unwrap();

    let entries = discover(root).unwrap();
    assert_eq!(entries.len(), 1);
    assert_eq!(
        entries[0].source,
        root.join("2.0").join("tool.exe"),
        "should read the newest version, not the oldest"
    );
}

#[test]
fn a_folder_with_nothing_extracted_yet_discovers_nothing() {
    let dir = tempfile::tempdir().unwrap();
    assert!(discover(dir.path()).unwrap().is_empty());
}

#[test]
fn the_shim_directory_and_archives_are_never_picked_up() {
    let dir = tempfile::tempdir().unwrap();
    let root = tool(dir.path(), "1.0", &["tool.exe"], Some("1.0"));

    // A shim subfolder and a `.vmversion` inside the active version must not be picked up.
    std::fs::create_dir_all(root.join(link::LINK_NAME).join(SHIM_DIR_NAME)).unwrap();
    std::fs::write(
        root.join(link::LINK_NAME)
            .join(SHIM_DIR_NAME)
            .join("decoy.exe"),
        b"x",
    )
    .unwrap();
    std::fs::write(root.join(link::LINK_NAME).join("old.vmversion"), b"x").unwrap();

    let entries = discover(&root).unwrap();
    assert_eq!(commands(&entries), ["tool"]);
}

#[test]
fn nothing_below_the_root_or_bin_is_discovered() {
    let dir = tempfile::tempdir().unwrap();
    let root = tool(
        dir.path(),
        "1.0",
        &["node.exe", "bin\\cmake.exe"],
        Some("1.0"),
    );

    // Real-world shapes: cmake's helpers ship as `.bat` and `.sh`; corepack keeps copies in `node_modules`.
    write_exes(
        &root.join(link::LINK_NAME),
        &[
            "share\\cmake-3.31\\Modules\\Squish4RunTestCase.bat",
            "share\\cmake-3.31\\Modules\\Squish4RunTestCase.sh",
            "node_modules\\corepack\\shims\\corepack.ps1",
            "bin\\nested\\helper.exe",
        ],
    );

    let entries = discover(&root).unwrap();
    assert_eq!(commands(&entries), ["cmake", "node"]);
}

#[test]
fn same_command_from_two_paths_is_a_collision() {
    let dir = tempfile::tempdir().unwrap();
    let root = tool(
        dir.path(),
        "1.0",
        &["node.exe", "bin\\node.exe"],
        Some("1.0"),
    );

    let err = discover(&root).unwrap_err();
    assert!(matches!(err, Error::Shim(_)));
    let message = err.to_string();
    assert!(message.contains("node"), "{message}");
    assert!(message.contains("bin"), "{message}");
}

#[test]
fn relative_paths_always_use_backslashes() {
    let dir = tempfile::tempdir().unwrap();
    let root = tool(dir.path(), "1.0", &["bin\\tool.exe"], Some("1.0"));

    let entries = discover(&root).unwrap();
    assert_eq!(entries[0].relative, "bin\\tool.exe");
}
