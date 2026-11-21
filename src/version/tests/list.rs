use super::*;

#[test]
fn lists_only_directories() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir(dir.path().join("1.0")).unwrap();
    std::fs::create_dir(dir.path().join("2.0")).unwrap();
    // An archive a previous run wrote must not be mistaken for a version.
    std::fs::write(dir.path().join("0.9.vmversion"), b"7z").unwrap();

    let listing = list(dir.path()).unwrap();
    assert_eq!(names(&listing), ["1.0", "2.0"]);
}

#[cfg(unix)]
#[test]
fn symlinked_versions_are_skipped() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir(dir.path().join("1.0")).unwrap();
    std::os::unix::fs::symlink(dir.path().join("1.0"), dir.path().join("2.0")).unwrap();

    let listing = list(dir.path()).unwrap();
    assert_eq!(names(&listing), ["1.0"]);
}

#[test]
fn archives_are_listed_oldest_first_with_their_size() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("4.10.vmversion"), b"newer archive").unwrap();
    std::fs::write(dir.path().join("4.9.vmversion"), b"older").unwrap();
    // Not archives: a live version, and an unrelated file.
    std::fs::create_dir(dir.path().join("4.11")).unwrap();
    std::fs::write(dir.path().join("notes.txt"), b"hello").unwrap();

    let archived = archived(dir.path()).unwrap();

    let names: Vec<&str> = archived.iter().map(|entry| entry.name.as_str()).collect();
    assert_eq!(names, ["4.9", "4.10"]);
    assert_eq!(archived[0].bytes, 5);
    assert_eq!(archived[1].bytes, 13);
    // The name is the version, with the extension stripped back off.
    assert_eq!(archived[1].version.as_ref().unwrap().parts(), &[4, 10]);
}

#[test]
fn a_folder_with_no_archives_lists_none() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir(dir.path().join("1.0")).unwrap();

    assert!(archived(dir.path()).unwrap().is_empty());
}

#[test]
fn listing_a_missing_folder_is_not_found() {
    let dir = tempfile::tempdir().unwrap();
    assert!(matches!(
        list(&dir.path().join("absent")),
        Err(Error::NotFound { .. })
    ));
}
