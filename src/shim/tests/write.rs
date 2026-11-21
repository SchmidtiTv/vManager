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

    let reports = write_shims(&root, &HashMap::new()).unwrap();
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

    write_shims(&root, &HashMap::new()).unwrap();
    let before = std::fs::metadata(root.join(SHIM_DIR_NAME).join("tool.ps1"))
        .unwrap()
        .modified()
        .unwrap();

    std::thread::sleep(std::time::Duration::from_millis(10));
    let reports = write_shims(&root, &HashMap::new()).unwrap();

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
    let old = format!(
        "{HEADER}\n{EXE_MARKER}tool.exe\n$Root = Split-Path -Parent $PSScriptRoot\n& $Exe @args\n"
    );
    std::fs::write(&shim, old).unwrap();

    write_shims(&root, &HashMap::new()).unwrap();

    let content = std::fs::read_to_string(&shim).unwrap();
    assert!(content.contains(crate::pinfile::FILE_NAME), "{content}");
}

#[test]
fn a_hand_dropped_script_is_never_clobbered() {
    let dir = tempfile::tempdir().unwrap();
    let root = tool(dir.path(), "1.0", &["node.exe"], Some("1.0"));
    let shim_dir = ensure_dir(&root).unwrap();
    std::fs::write(shim_dir.join("node.ps1"), "# hand-written, not ours\n").unwrap();

    let reports = write_shims(&root, &HashMap::new()).unwrap();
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
    write_shims(&root, &HashMap::new()).unwrap();

    // npm.exe is gone, as when a tool drops a binary between releases.
    std::fs::remove_file(root.join(link::LINK_NAME).join("npm.exe")).unwrap();

    let reports = write_shims(&root, &HashMap::new()).unwrap();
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

#[test]
fn a_hook_appears_in_the_written_script() {
    let dir = tempfile::tempdir().unwrap();
    let root = tool(dir.path(), "1.0", &["node.exe"], Some("1.0"));
    let mut hooks = HashMap::new();
    hooks.insert("node".to_string(), PathBuf::from(r"C:\hooks\node.ps1"));

    write_shims(&root, &hooks).unwrap();
    let content = std::fs::read_to_string(root.join(SHIM_DIR_NAME).join("node.ps1")).unwrap();
    assert!(content.contains(r"C:\hooks\node.ps1"));
}

#[test]
fn repatch_on_a_not_yet_created_shim_is_a_no_op() {
    let dir = tempfile::tempdir().unwrap();
    let root = tool(dir.path(), "1.0", &["node.exe"], Some("1.0"));
    ensure_dir(&root).unwrap();

    let result = repatch_hook(&root, "node", Some(Path::new("hook.ps1"))).unwrap();
    assert_eq!(result, Repatch::NotYetCreated);
    assert!(!root.join(SHIM_DIR_NAME).join("node.ps1").exists());
}

#[test]
fn repatch_updates_an_existing_shim_without_rediscovering() {
    let dir = tempfile::tempdir().unwrap();
    let root = tool(dir.path(), "1.0", &["node.exe"], Some("1.0"));
    write_shims(&root, &HashMap::new()).unwrap();

    // Remove the exe: repatch must still succeed from the recorded relative path.
    std::fs::remove_file(root.join(link::LINK_NAME).join("node.exe")).unwrap();

    let hook = Path::new(r"C:\hooks\node.ps1");
    let result = repatch_hook(&root, "node", Some(hook)).unwrap();
    assert!(matches!(result, Repatch::Updated { .. }));

    let content = std::fs::read_to_string(root.join(SHIM_DIR_NAME).join("node.ps1")).unwrap();
    assert!(content.contains(r"C:\hooks\node.ps1"));
    assert_eq!(parse_exe_marker(&content).as_deref(), Some("node.exe"));

    let cleared = repatch_hook(&root, "node", None).unwrap();
    assert!(matches!(cleared, Repatch::Updated { .. }));
    let content = std::fs::read_to_string(root.join(SHIM_DIR_NAME).join("node.ps1")).unwrap();
    assert!(!content.contains("$Hook"));
}

#[test]
fn repatch_leaves_a_foreign_script_alone() {
    let dir = tempfile::tempdir().unwrap();
    let root = tool(dir.path(), "1.0", &["node.exe"], Some("1.0"));
    let shim_dir = ensure_dir(&root).unwrap();
    std::fs::write(shim_dir.join("node.ps1"), "# not ours\n").unwrap();

    let result = repatch_hook(&root, "node", Some(Path::new("hook.ps1"))).unwrap();
    assert_eq!(result, Repatch::Foreign);
    assert_eq!(
        std::fs::read_to_string(shim_dir.join("node.ps1")).unwrap(),
        "# not ours\n"
    );
}
