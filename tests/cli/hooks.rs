use predicates::prelude::*;

use crate::support::*;

#[test]
fn hook_set_patches_an_already_existing_shim_immediately() {
    let (dir, config) = isolated();
    let tool = tool_folder(dir.path(), "node", &["18.20"]);
    let hook_script = dir.path().join("hook.ps1");
    std::fs::write(&hook_script, "# hook\n").unwrap();

    vmanager()
        .arg("use")
        .arg(&tool)
        .arg("18.20")
        .arg("--config")
        .arg(&config)
        .assert()
        .success();

    vmanager()
        .args(["hook", "set"])
        .arg(&tool)
        .arg("tool")
        .arg(&hook_script)
        .arg("--config")
        .arg(&config)
        .assert()
        .success()
        .stdout(predicate::str::contains("updated"));

    let canonical_hook = hook_script.canonicalize().unwrap();
    let content = std::fs::read_to_string(tool.join("shim").join("tool.ps1")).unwrap();
    assert!(
        content.contains(&canonical_hook.display().to_string()),
        "{content}"
    );
}

#[test]
fn hook_set_before_the_shim_exists_takes_effect_on_the_next_use() {
    let (dir, config) = isolated();
    let tool = tool_folder(dir.path(), "node", &["18.20"]);
    let hook_script = dir.path().join("hook.ps1");
    std::fs::write(&hook_script, "# hook\n").unwrap();

    vmanager()
        .args(["folder", "add"])
        .arg(&tool)
        .arg("--config")
        .arg(&config)
        .assert()
        .success();

    vmanager()
        .args(["hook", "set"])
        .arg(&tool)
        .arg("tool")
        .arg(&hook_script)
        .arg("--config")
        .arg(&config)
        .assert()
        .success()
        .stdout(predicate::str::contains("no shim yet"));
    assert!(!tool.join("shim").join("tool.ps1").exists());

    vmanager()
        .arg("use")
        .arg(&tool)
        .arg("18.20")
        .arg("--config")
        .arg(&config)
        .assert()
        .success();

    let canonical_hook = hook_script.canonicalize().unwrap();
    let content = std::fs::read_to_string(tool.join("shim").join("tool.ps1")).unwrap();
    assert!(
        content.contains(&canonical_hook.display().to_string()),
        "{content}"
    );
}

#[test]
fn hook_remove_clears_the_hook_from_an_existing_shim() {
    let (dir, config) = isolated();
    let tool = tool_folder(dir.path(), "node", &["18.20"]);
    let hook_script = dir.path().join("hook.ps1");
    std::fs::write(&hook_script, "# hook\n").unwrap();

    vmanager()
        .arg("use")
        .arg(&tool)
        .arg("18.20")
        .arg("--config")
        .arg(&config)
        .assert()
        .success();
    vmanager()
        .args(["hook", "set"])
        .arg(&tool)
        .arg("tool")
        .arg(&hook_script)
        .arg("--config")
        .arg(&config)
        .assert()
        .success();

    vmanager()
        .args(["hook", "remove"])
        .arg(&tool)
        .arg("tool")
        .arg("--config")
        .arg(&config)
        .assert()
        .success()
        .stdout(predicate::str::contains("updated"));

    let content = std::fs::read_to_string(tool.join("shim").join("tool.ps1")).unwrap();
    assert!(!content.contains("$Hook"), "{content}");
}

#[test]
fn removing_an_unconfigured_hook_is_not_found() {
    let (dir, config) = isolated();
    let tool = tool_folder(dir.path(), "node", &["18.20"]);

    vmanager()
        .args(["hook", "remove"])
        .arg(&tool)
        .arg("tool")
        .arg("--config")
        .arg(&config)
        .assert()
        .code(4);
}

#[test]
fn hook_set_on_a_missing_script_is_not_found() {
    let (dir, config) = isolated();
    let tool = tool_folder(dir.path(), "node", &["18.20"]);

    vmanager()
        .args(["hook", "set"])
        .arg(&tool)
        .arg("tool")
        .arg(dir.path().join("absent.ps1"))
        .arg("--config")
        .arg(&config)
        .assert()
        .code(4);
}

#[test]
fn hook_list_shows_configured_hooks_and_can_be_narrowed_to_a_folder() {
    let (dir, config) = isolated();
    let node = tool_folder(dir.path(), "node", &["18.20"]);
    let godot = tool_folder(dir.path(), "godot", &["4.1"]);
    let hook_script = dir.path().join("hook.ps1");
    std::fs::write(&hook_script, "# hook\n").unwrap();

    for tool in [&node, &godot] {
        vmanager()
            .args(["hook", "set"])
            .arg(tool)
            .arg("tool")
            .arg(&hook_script)
            .arg("--config")
            .arg(&config)
            .assert()
            .success();
    }

    vmanager()
        .args(["hook", "list", "--config"])
        .arg(&config)
        .assert()
        .success()
        .stdout(predicate::str::contains("node").and(predicate::str::contains("godot")));

    vmanager()
        .args(["hook", "list", "--folder"])
        .arg(&node)
        .arg("--config")
        .arg(&config)
        .assert()
        .success()
        .stdout(predicate::str::contains("node"))
        .stdout(predicate::str::contains("godot").not());
}
