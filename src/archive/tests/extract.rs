use super::*;

#[test]
fn extract_restores_the_folder_it_was_made_from() {
    let dir = fixture();
    let source = dir.path().join("photos");
    let dest = dir.path().join("photos.7z");
    create(&source, &dest, &Options::default()).unwrap();
    std::fs::remove_dir_all(&source).unwrap();

    assert_eq!(extract(&dest, &source).unwrap(), 3);
    assert_eq!(
        std::fs::read_to_string(source.join("sub/b.txt")).unwrap(),
        "world!"
    );
    assert!(dest.is_file(), "the archive is the caller's to delete");
}

#[test]
fn extract_refuses_an_archive_with_entries_outside_its_version_folder() {
    let dir = tempfile::tempdir().unwrap();
    for (index, stray) in ["1.0/../shim/node.ps1", "shim/node.ps1"].iter().enumerate() {
        let archive = dir.path().join(format!("evil{index}.vmversion"));
        let mut writer = ArchiveWriter::create(&archive).unwrap();
        writer
            .push_archive_entry(ArchiveEntry::new_file("1.0/tool.exe"), Some(&b"ok"[..]))
            .unwrap();
        writer
            .push_archive_entry(ArchiveEntry::new_file(stray), Some(&b"evil"[..]))
            .unwrap();
        writer.finish().unwrap();

        let dest = dir.path().join("1.0");
        let err = extract(&archive, &dest).unwrap_err();
        assert!(err.to_string().contains("refusing"), "{stray}: {err}");
        assert!(!dest.exists(), "{stray}: nothing may be unpacked");
        assert!(!dir.path().join("shim").exists(), "{stray}");
    }
}

#[test]
fn extract_refuses_to_unpack_over_an_existing_folder() {
    let dir = fixture();
    let source = dir.path().join("photos");
    let dest = dir.path().join("photos.7z");
    create(&source, &dest, &Options::default()).unwrap();

    assert!(extract(&dest, &source).is_err());
}

#[test]
fn extract_into_a_name_the_archive_does_not_hold_cleans_up() {
    let dir = fixture();
    let dest = dir.path().join("photos.7z");
    create(&dir.path().join("photos"), &dest, &Options::default()).unwrap();

    let renamed = dir.path().join("elsewhere").join("videos");
    std::fs::create_dir_all(renamed.parent().unwrap()).unwrap();
    assert!(extract(&dest, &renamed).is_err());
    assert!(!renamed.exists());
}
