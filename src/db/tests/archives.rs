use super::*;

#[test]
fn re_archiving_the_same_path_updates_the_row() {
    let db = Database::open_in_memory().unwrap();
    let id = folder_with_archive(&db, "/tools/blender", "/tools/blender/1.0.7z");

    // A forced re-run writes the same archive path; update the row instead of duplicating.
    let mut second = summary("/tools/blender/1.0.7z");
    second.file_count = 99;
    db.record_archive(&second, Some(id)).unwrap();

    assert_eq!(db.archive_count_for_folder(id).unwrap(), 1);
}

#[test]
fn an_archive_is_read_back_by_its_path() {
    let db = Database::open_in_memory().unwrap();
    folder_with_archive(&db, "/tools/blender", "/tools/blender/1.0.7z");

    let record = db
        .archive_at(Path::new("/tools/blender/1.0.7z"))
        .unwrap()
        .expect("the archive was just recorded");
    assert_eq!(record.source_path, PathBuf::from("/data/photos"));
    assert_eq!(record.file_count, 3);
    assert_eq!(record.source_bytes, 1024);
    assert_eq!(record.archive_bytes, 256);
    assert!(
        record.created_at.ends_with('Z') && record.created_at.len() == 20,
        "unexpected timestamp {}",
        record.created_at
    );
}

#[test]
fn an_unrecorded_archive_is_none_rather_than_an_error() {
    let db = Database::open_in_memory().unwrap();

    // An archive from another machine must still list.
    assert!(
        db.archive_at(Path::new("/tools/blender/9.9.7z"))
            .unwrap()
            .is_none()
    );
}

#[test]
fn archives_are_counted_per_folder() {
    let db = Database::open_in_memory().unwrap();
    let blender = folder_with_archive(&db, "/tools/blender", "/tools/blender/1.0.7z");
    let godot = folder_with_archive(&db, "/tools/godot", "/tools/godot/3.5.7z");
    db.record_archive(&summary("/tools/blender/2.0.7z"), Some(blender))
        .unwrap();

    assert_eq!(db.archive_count_for_folder(blender).unwrap(), 2);
    assert_eq!(db.archive_count_for_folder(godot).unwrap(), 1);
}
