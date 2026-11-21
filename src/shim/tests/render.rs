use super::*;

#[test]
fn rendered_script_lets_a_pin_file_retarget_the_exe_before_launch() {
    let script = render_script("bin\\node.exe");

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
fn rendered_script_launches_the_exe_directly() {
    let script = render_script("node.exe");
    assert!(script.contains("& $Exe @args"));
}

#[test]
fn ps1_and_bat_targets_are_launched_directly_like_exe() {
    for relative in ["deploy.ps1", "bin\\build.bat"] {
        let script = render_script(relative);
        assert!(script.contains("& $Exe @args"), "{relative}: {script}");
    }
}

#[test]
fn sh_and_zsh_targets_are_launched_through_their_interpreter() {
    let sh = render_script("install.sh");
    assert!(sh.contains("& bash $Exe @args"), "{sh}");

    let zsh = render_script("setup.zsh");
    assert!(zsh.contains("& zsh $Exe @args"), "{zsh}");

    // Case-insensitively, matching how discovery matches extensions.
    let sh_upper = render_script("install.SH");
    assert!(sh_upper.contains("& bash $Exe @args"), "{sh_upper}");
}
