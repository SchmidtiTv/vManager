use assert_cmd::Command;

/// A `vmanager` invocation with a clean environment.
pub fn vmanager() -> Command {
    let mut cmd = Command::cargo_bin("vmanager").expect("binary is built");
    cmd.env_remove("VMANAGER_CONFIG")
        .env_remove("RUST_LOG")
        .env("NO_COLOR", "1");
    cmd
}

/// A config file pointing every data path at a throwaway directory.
pub fn isolated() -> (tempfile::TempDir, std::path::PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let config = dir.path().join("config.toml");
    // A TOML literal string: a basic string would treat Windows backslashes as escapes.
    std::fs::write(
        &config,
        format!("data_dir = '{}'\n", dir.path().join("data").display()),
    )
    .unwrap();
    (dir, config)
}

/// A tool folder holding one subfolder per version, each with a file in it.
pub fn tool_folder(root: &std::path::Path, name: &str, versions: &[&str]) -> std::path::PathBuf {
    let tool = root.join(name);
    for version in versions {
        let path = tool.join(version);
        std::fs::create_dir_all(&path).unwrap();
        std::fs::write(path.join("tool.exe"), format!("{name} {version}")).unwrap();
    }
    tool
}

/// A registered tool folder plus an empty project directory to pin from.
pub fn pinned_setup(
    versions: &[&str],
) -> (
    tempfile::TempDir,
    std::path::PathBuf,
    std::path::PathBuf,
    std::path::PathBuf,
) {
    let (dir, config) = isolated();
    let tool = tool_folder(dir.path(), "node", versions);
    let project = dir.path().join("project");
    std::fs::create_dir_all(&project).unwrap();

    vmanager()
        .args(["folder", "add"])
        .arg(&tool)
        .arg("--config")
        .arg(&config)
        .assert()
        .success();

    (dir, config, tool, project)
}

/// The shim for `command` inside `tool`'s shim folder.
pub fn shim(tool: &std::path::Path, command: &str) -> std::path::PathBuf {
    tool.join("shim")
        .join(format!("{command}{}", std::env::consts::EXE_SUFFIX))
}

/// The bytes of the `vmshim` binary every shim is a copy of.
pub fn shim_binary() -> Vec<u8> {
    std::fs::read(assert_cmd::cargo::cargo_bin("vmshim")).unwrap()
}
