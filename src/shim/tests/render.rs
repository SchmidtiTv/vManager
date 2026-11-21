use super::*;

#[test]
fn rendered_script_runs_the_hook_before_the_exe_and_propagates_failure() {
    let script = render_script("node.exe", Some(Path::new(r"C:\hooks\setup.ps1")));

    assert!(is_generated(&script));
    assert_eq!(parse_exe_marker(&script).as_deref(), Some("node.exe"));

    let hook_pos = script.find("& $Hook").unwrap();
    let exe_pos = script.find("& $Exe").unwrap();
    assert!(hook_pos < exe_pos, "the hook must run before the exe");

    // A failing hook must exit non-zero without ever reaching `& $Exe`.
    let abort_pos = script.find("exit $LASTEXITCODE\n}").unwrap_or_else(|| {
        script
            .find("exit 1")
            .expect("a failed hook aborts explicitly")
    });
    assert!(
        abort_pos < exe_pos,
        "abort-on-hook-failure must precede the exe launch"
    );
}

#[test]
fn rendered_script_lets_a_pin_file_retarget_the_exe_before_launch() {
    let script = render_script("bin\\node.exe", None);

    let default_pos = script.find("'current\\bin\\node.exe'").unwrap();
    let pin_pos = script.find(".vmanagerversions").unwrap();
    let exe_pos = script.find("& $Exe").unwrap();
    assert!(default_pos < pin_pos && pin_pos < exe_pos, "{script}");
    assert!(
        script.contains("Join-Path (Join-Path $Root $Pinned) 'bin\\node.exe'"),
        "{script}"
    );
}

#[test]
fn rendered_script_without_a_hook_launches_the_exe_directly() {
    let script = render_script("node.exe", None);
    assert!(!script.contains("$Hook"));
    assert!(script.contains("& $Exe @args"));
}

#[test]
fn ps1_and_bat_targets_are_launched_directly_like_exe() {
    for relative in ["deploy.ps1", "bin\\build.bat"] {
        let script = render_script(relative, None);
        assert!(script.contains("& $Exe @args"), "{relative}: {script}");
    }
}

#[test]
fn sh_and_zsh_targets_are_launched_through_their_interpreter() {
    let sh = render_script("install.sh", None);
    assert!(sh.contains("& bash $Exe @args"), "{sh}");

    let zsh = render_script("setup.zsh", None);
    assert!(zsh.contains("& zsh $Exe @args"), "{zsh}");

    // Case-insensitively, matching how discovery matches extensions.
    let sh_upper = render_script("install.SH", None);
    assert!(sh_upper.contains("& bash $Exe @args"), "{sh_upper}");
}

#[test]
fn a_hook_still_runs_before_an_interpreted_script_target() {
    let script = render_script("install.sh", Some(Path::new(r"C:\hooks\setup.ps1")));
    let hook_pos = script.find("& $Hook").unwrap();
    let exe_pos = script.find("& bash $Exe @args").unwrap();
    assert!(hook_pos < exe_pos, "the hook must run before the target");
}
