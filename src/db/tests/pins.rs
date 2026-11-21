use super::*;

#[test]
fn pin_files_are_remembered_once_and_can_be_forgotten() {
    let db = Database::open_in_memory().unwrap();
    db.add_pin_file(Path::new("/proj/b/.vmanagerversions"))
        .unwrap();
    db.add_pin_file(Path::new("/proj/a/.vmanagerversions"))
        .unwrap();
    db.add_pin_file(Path::new("/proj/a/.vmanagerversions"))
        .unwrap();

    assert_eq!(
        db.pin_files().unwrap(),
        [
            PathBuf::from("/proj/a/.vmanagerversions"),
            PathBuf::from("/proj/b/.vmanagerversions")
        ]
    );

    db.remove_pin_file(Path::new("/proj/a/.vmanagerversions"))
        .unwrap();
    assert_eq!(
        db.pin_files().unwrap(),
        [PathBuf::from("/proj/b/.vmanagerversions")]
    );
}
