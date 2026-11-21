use super::*;

#[test]
fn setting_and_reading_back_a_hook() {
    let db = Database::open_in_memory().unwrap();
    db.set_hook(
        Path::new("/tools/nodejs"),
        "node",
        Path::new("/hooks/node.ps1"),
    )
    .unwrap();

    let hook = db
        .hook(Path::new("/tools/nodejs"), "node")
        .unwrap()
        .expect("just set");
    assert_eq!(hook.folder_path, PathBuf::from("/tools/nodejs"));
    assert_eq!(hook.command, "node");
    assert_eq!(hook.script_path, PathBuf::from("/hooks/node.ps1"));
}

#[test]
fn setting_a_hook_again_updates_it_rather_than_duplicating() {
    let db = Database::open_in_memory().unwrap();
    db.set_hook(Path::new("/tools/nodejs"), "node", Path::new("/a.ps1"))
        .unwrap();
    db.set_hook(Path::new("/tools/nodejs"), "node", Path::new("/b.ps1"))
        .unwrap();

    let hooks = db.hooks_for_folder(Path::new("/tools/nodejs")).unwrap();
    assert_eq!(hooks.len(), 1);
    assert_eq!(hooks[0].script_path, PathBuf::from("/b.ps1"));
}

#[test]
fn the_same_command_can_have_different_hooks_in_different_folders() {
    let db = Database::open_in_memory().unwrap();
    db.set_hook(Path::new("/tools/nodejs"), "node", Path::new("/a.ps1"))
        .unwrap();
    db.set_hook(Path::new("/tools/other-node"), "node", Path::new("/b.ps1"))
        .unwrap();

    assert_eq!(
        db.hook(Path::new("/tools/nodejs"), "node")
            .unwrap()
            .unwrap()
            .script_path,
        PathBuf::from("/a.ps1")
    );
    assert_eq!(
        db.hook(Path::new("/tools/other-node"), "node")
            .unwrap()
            .unwrap()
            .script_path,
        PathBuf::from("/b.ps1")
    );
}

#[test]
fn a_hook_can_be_set_without_the_folder_being_registered() {
    // Hooks must be settable on unregistered folders, as `use` works on them too.
    let db = Database::open_in_memory().unwrap();
    db.set_hook(Path::new("/tools/nodejs"), "node", Path::new("/a.ps1"))
        .unwrap();
    assert!(db.folders().unwrap().is_empty());
    assert!(
        db.hook(Path::new("/tools/nodejs"), "node")
            .unwrap()
            .is_some()
    );
}

#[test]
fn removing_a_hook_returns_the_record_and_deletes_it() {
    let db = Database::open_in_memory().unwrap();
    db.set_hook(Path::new("/tools/nodejs"), "node", Path::new("/a.ps1"))
        .unwrap();

    let removed = db.remove_hook(Path::new("/tools/nodejs"), "node").unwrap();
    assert_eq!(removed.script_path, PathBuf::from("/a.ps1"));
    assert!(
        db.hook(Path::new("/tools/nodejs"), "node")
            .unwrap()
            .is_none()
    );
}

#[test]
fn removing_an_unconfigured_hook_is_not_found() {
    let db = Database::open_in_memory().unwrap();
    assert!(matches!(
        db.remove_hook(Path::new("/tools/nodejs"), "node"),
        Err(Error::NotFound { kind: "hook", .. })
    ));
}

#[test]
fn hooks_lists_every_configured_hook_across_folders() {
    let db = Database::open_in_memory().unwrap();
    db.set_hook(Path::new("/tools/nodejs"), "node", Path::new("/a.ps1"))
        .unwrap();
    db.set_hook(Path::new("/tools/nodejs"), "npm", Path::new("/b.ps1"))
        .unwrap();
    db.set_hook(Path::new("/tools/godot"), "godot", Path::new("/c.ps1"))
        .unwrap();

    assert_eq!(db.hooks().unwrap().len(), 3);
    assert_eq!(
        db.hooks_for_folder(Path::new("/tools/nodejs"))
            .unwrap()
            .len(),
        2
    );
    assert_eq!(
        db.hooks_for_folder(Path::new("/tools/godot"))
            .unwrap()
            .len(),
        1
    );
}
