use super::*;

#[test]
fn write_shims_copies_the_binary_once_per_discovered_command() {
    let dir = tempfile::tempdir().unwrap();
    let root = tool(
        dir.path(),
        "22.16.0",
        &["node.exe", "npm.cmd"],
        Some("22.16.0"),
    );
    let binary = fake_binary(dir.path(), "shim v1");

    let reports = write_shims(&root, || Ok(binary.clone())).unwrap();
    assert_eq!(reports.len(), 2);
    assert!(reports.iter().all(|r| r.outcome == ShimOutcome::Created));

    let shim_dir = root.join(SHIM_DIR_NAME);
    for command in ["node", "npm"] {
        let content = std::fs::read_to_string(shim_path(&shim_dir, command)).unwrap();
        assert_eq!(content, "shim v1");
    }
}

#[test]
fn regenerating_with_no_change_reports_unchanged_and_rewrites_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let root = tool(dir.path(), "1.0", &["tool.exe"], Some("1.0"));
    let binary = fake_binary(dir.path(), "shim v1");
    let shim = shim_path(&root.join(SHIM_DIR_NAME), "tool");

    write_shims(&root, || Ok(binary.clone())).unwrap();
    let before = std::fs::metadata(&shim).unwrap().modified().unwrap();

    std::thread::sleep(std::time::Duration::from_millis(10));
    let reports = write_shims(&root, || Ok(binary.clone())).unwrap();

    assert_eq!(
        reports,
        [ShimReport {
            command: "tool".to_string(),
            outcome: ShimOutcome::Unchanged,
        }]
    );
    let after = std::fs::metadata(&shim).unwrap().modified().unwrap();
    assert_eq!(before, after, "an unchanged shim must not be rewritten");
}

#[test]
fn a_new_shim_binary_replaces_every_shim() {
    let dir = tempfile::tempdir().unwrap();
    let root = tool(dir.path(), "1.0", &["tool.exe"], Some("1.0"));
    write_shims(&root, || Ok(fake_binary(dir.path(), "shim v1"))).unwrap();

    let reports = write_shims(&root, || Ok(fake_binary(dir.path(), "shim v2"))).unwrap();
    assert_eq!(reports[0].outcome, ShimOutcome::Updated);

    let shim_dir = root.join(SHIM_DIR_NAME);
    let content = std::fs::read_to_string(shim_path(&shim_dir, "tool")).unwrap();
    assert_eq!(content, "shim v2");
    let leftovers: Vec<_> = std::fs::read_dir(&shim_dir)
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .filter(|name| {
            let name = name.to_string_lossy();
            name.ends_with(".old") || name.ends_with(".new")
        })
        .collect();
    assert!(leftovers.is_empty(), "{leftovers:?}");
}

#[test]
fn a_hand_dropped_file_is_never_clobbered() {
    let dir = tempfile::tempdir().unwrap();
    let root = tool(dir.path(), "1.0", &["node.exe"], Some("1.0"));
    let shim_dir = ensure_dir(&root).unwrap();
    let mine = shim_path(&shim_dir, "node");
    std::fs::write(&mine, "hand-written, not ours").unwrap();

    let reports = write_shims(&root, || Ok(fake_binary(dir.path(), "shim v1"))).unwrap();
    assert_eq!(
        reports,
        [ShimReport {
            command: "node".to_string(),
            outcome: ShimOutcome::Foreign,
        }]
    );
    assert_eq!(
        std::fs::read_to_string(&mine).unwrap(),
        "hand-written, not ours"
    );
}

#[test]
fn a_stale_generated_shim_is_removed_when_its_command_disappears() {
    let dir = tempfile::tempdir().unwrap();
    let root = tool(dir.path(), "1.0", &["node.exe", "npm.exe"], Some("1.0"));
    let binary = fake_binary(dir.path(), "shim v1");
    write_shims(&root, || Ok(binary.clone())).unwrap();

    // npm.exe is gone, as when a tool drops a binary between releases.
    std::fs::remove_file(root.join(link::LINK_NAME).join("npm.exe")).unwrap();

    let reports = write_shims(&root, || Ok(binary.clone())).unwrap();
    assert!(
        reports
            .iter()
            .any(|r| r.command == "npm" && r.outcome == ShimOutcome::Removed)
    );
    let shim_dir = root.join(SHIM_DIR_NAME);
    assert!(!shim_path(&shim_dir, "npm").exists());
    assert!(shim_path(&shim_dir, "node").exists());
}

#[test]
fn legacy_script_shims_are_removed_but_hand_written_scripts_stay() {
    let dir = tempfile::tempdir().unwrap();
    let root = tool(dir.path(), "1.0", &["node.exe"], Some("1.0"));
    let shim_dir = ensure_dir(&root).unwrap();
    std::fs::write(
        shim_dir.join("node.ps1"),
        format!("{LEGACY_HEADER}\n& $Exe\n"),
    )
    .unwrap();
    std::fs::write(
        shim_dir.join("node.cmd"),
        format!("{LEGACY_LAUNCHER_HEADER}\r\n"),
    )
    .unwrap();
    std::fs::write(shim_dir.join("deploy.ps1"), "# mine\n").unwrap();

    write_shims(&root, || Ok(fake_binary(dir.path(), "shim v1"))).unwrap();

    assert!(!shim_dir.join("node.ps1").exists());
    assert!(!shim_dir.join("node.cmd").exists());
    assert!(shim_dir.join("deploy.ps1").exists());
}
