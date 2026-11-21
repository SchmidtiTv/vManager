use super::*;

#[test]
fn fresh_database_is_fully_migrated() {
    let db = Database::open_in_memory().unwrap();
    assert_eq!(db.schema_version().unwrap(), Database::target_version());
    assert!(db.folders().unwrap().is_empty());
}

#[test]
fn opening_twice_is_idempotent() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("nested").join("vmanager.db");

    let first = Database::open(&path).unwrap();
    let id = folder_with_archive(&first, "/tools/blender", "/tools/blender/1.0.7z");
    drop(first);

    let second = Database::open(&path).unwrap();
    assert_eq!(second.schema_version().unwrap(), Database::target_version());
    assert_eq!(second.folders().unwrap().len(), 1);
    assert_eq!(second.archive_count_for_folder(id).unwrap(), 1);
}

#[test]
fn a_database_from_the_future_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("vmanager.db");

    let conn = Connection::open(&path).unwrap();
    conn.pragma_update(None, "user_version", 999_i64).unwrap();
    drop(conn);

    let err = Database::open(&path).unwrap_err();
    assert!(matches!(err, Error::Database(_)), "{err}");
    assert!(err.to_string().contains("upgrade vmanager"), "{err}");
}
