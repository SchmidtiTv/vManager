use super::*;

#[test]
fn write_shims_creates_one_file_per_discovered_command() {
    let dir = tempfile::tempdir().unwrap();
    let root = tool(
        dir.path(),
        "22.16.0",
        &["node.exe", "npm.exe"],
        Some("22.16.0"),
    );

    let reports = write_shims(&root).unwrap();
    assert_eq!(reports.len(), 2);
    assert!(reports.iter().all(|r| r.outcome == ShimOutcome::Created));

    let shim_dir = root.join(SHIM_DIR_NAME);
    assert!(shim_dir.join("node.ps1").is_file());
    assert!(shim_dir.join("npm.ps1").is_file());

    let launcher = std::fs::read_to_string(shim_dir.join("node.cmd")).unwrap();
    assert!(launcher.starts_with(LAUNCHER_HEADER), "{launcher}");
    assert!(
        launcher.contains(r#"-File "%~dp0node.ps1" %*"#),
        "{launcher}"
    );
    assert!(shim_dir.join("npm.cmd").is_file());
}

#[test]
fn regenerating_with_no_change_reports_unchanged_and_rewrites_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let root = tool(dir.path(), "1.0", &["tool.exe"], Some("1.0"));

    write_shims(&root).unwrap();
    let before = std::fs::metadata(root.join(SHIM_DIR_NAME).join("tool.ps1"))
        .unwrap()
        .modified()
        .unwrap();

    std::thread::sleep(std::time::Duration::from_millis(10));
    let reports = write_shims(&root).unwrap();

    assert_eq!(
        reports,
        [ShimReport {
            command: "tool".to_string(),
            outcome: ShimOutcome::Unchanged,
        }]
    );
    let after = std::fs::metadata(root.join(SHIM_DIR_NAME).join("tool.ps1"))
        .unwrap()
        .modified()
        .unwrap();
    assert_eq!(before, after, "an unchanged shim must not be rewritten");
}

#[test]
fn a_shim_generated_before_pinning_existed_is_rewritten_with_the_lookup() {
    let dir = tempfile::tempdir().unwrap();
    let root = tool(dir.path(), "1.0", &["tool.exe"], Some("1.0"));
    let shim = ensure_dir(&root).unwrap().join("tool.ps1");
    let old = format!("{HEADER}\n$Root = Split-Path -Parent $PSScriptRoot\n& $Exe @args\n");
    std::fs::write(&shim, old).unwrap();

    write_shims(&root).unwrap();

    let content = std::fs::read_to_string(&shim).unwrap();
    assert!(content.contains(crate::pinfile::FILE_NAME), "{content}");
}

#[test]
fn a_hand_dropped_script_is_never_clobbered() {
    let dir = tempfile::tempdir().unwrap();
    let root = tool(dir.path(), "1.0", &["node.exe"], Some("1.0"));
    let shim_dir = ensure_dir(&root).unwrap();
    std::fs::write(shim_dir.join("node.ps1"), "# hand-written, not ours\n").unwrap();

    let reports = write_shims(&root).unwrap();
    assert_eq!(
        reports,
        [ShimReport {
            command: "node".to_string(),
            outcome: ShimOutcome::Foreign,
        }]
    );
    assert_eq!(
        std::fs::read_to_string(shim_dir.join("node.ps1")).unwrap(),
        "# hand-written, not ours\n"
    );
    assert!(
        !shim_dir.join("node.cmd").exists(),
        "no launcher forwarding to a script vmanager did not write"
    );
}

#[test]
fn a_stale_generated_shim_is_removed_when_its_command_disappears() {
    let dir = tempfile::tempdir().unwrap();
    let root = tool(dir.path(), "1.0", &["node.exe", "npm.exe"], Some("1.0"));
    write_shims(&root).unwrap();

    // npm.exe is gone, as when a tool drops a binary between releases.
    std::fs::remove_file(root.join(link::LINK_NAME).join("npm.exe")).unwrap();

    let reports = write_shims(&root).unwrap();
    assert!(
        reports
            .iter()
            .any(|r| r.command == "npm" && r.outcome == ShimOutcome::Removed)
    );
    assert!(!root.join(SHIM_DIR_NAME).join("npm.ps1").exists());
    assert!(!root.join(SHIM_DIR_NAME).join("npm.cmd").exists());
    assert!(root.join(SHIM_DIR_NAME).join("node.ps1").exists());
    assert!(root.join(SHIM_DIR_NAME).join("node.cmd").exists());
    assert_eq!(
        reports.iter().filter(|r| r.command == "npm").count(),
        1,
        "the launcher is not reported separately"
    );
}
