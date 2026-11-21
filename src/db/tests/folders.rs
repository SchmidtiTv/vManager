use super::*;

#[test]
fn registers_and_lists_folders() {
    let db = Database::open_in_memory().unwrap();
    let (id, inserted) = db.add_folder(Path::new("/tools/blender"), Some(3)).unwrap();
    assert!(inserted);

    let folders = db.folders().unwrap();
    assert_eq!(folders.len(), 1);
    assert_eq!(folders[0].id, id);
    assert_eq!(folders[0].path, PathBuf::from("/tools/blender"));
    assert_eq!(folders[0].keep, Some(3));
}

#[test]
fn registering_a_known_folder_updates_its_keep() {
    let db = Database::open_in_memory().unwrap();
    let (first, _) = db.add_folder(Path::new("/tools/godot"), Some(2)).unwrap();

    let (second, inserted) = db.add_folder(Path::new("/tools/godot"), Some(5)).unwrap();
    assert_eq!(first, second, "the row should be reused, not duplicated");
    assert!(!inserted);
    assert_eq!(db.folders().unwrap().len(), 1);
    assert_eq!(db.folders().unwrap()[0].keep, Some(5));

    // Clearing the override is an update too, not a no-op.
    db.add_folder(Path::new("/tools/godot"), None).unwrap();
    assert_eq!(db.folders().unwrap()[0].keep, None);
}

#[test]
fn removing_an_unregistered_folder_is_not_found() {
    let db = Database::open_in_memory().unwrap();
    assert!(matches!(
        db.remove_folder(Path::new("/tools/absent")),
        Err(Error::NotFound {
            kind: "registered folder",
            ..
        })
    ));
}

#[test]
fn unregistering_orphans_its_archives_instead_of_dropping_them() {
    let db = Database::open_in_memory().unwrap();
    let id = folder_with_archive(&db, "/tools/blender", "/tools/blender/4.1.7z");
    assert_eq!(db.archive_count_for_folder(id).unwrap(), 1);

    db.remove_folder(Path::new("/tools/blender")).unwrap();

    // SET NULL rather than CASCADE: the .7z is still on disk, so its record survives.
    assert_eq!(db.archive_count_for_folder(id).unwrap(), 0);
    let orphans: i64 = db
        .conn
        .query_row(
            "SELECT COUNT(*) FROM archives WHERE folder_id IS NULL",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(orphans, 1);
}
