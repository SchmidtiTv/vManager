use super::*;

#[test]
fn archives_a_folder() {
    let dir = fixture();
    let source = dir.path().join("photos");
    let dest = dir.path().join("out").join("photos.7z");

    let summary = create(&source, &dest, &Options::default()).unwrap();

    assert!(dest.is_file());
    assert_eq!(summary.file_count, 3);
    assert_eq!(summary.source_bytes, 5 + 6 + 4);
    assert_eq!(
        summary.archive_bytes,
        std::fs::metadata(&dest).unwrap().len()
    );
}

#[test]
fn writes_a_real_7z_container() {
    let dir = fixture();
    let dest = dir.path().join("photos.7z");
    create(&dir.path().join("photos"), &dest, &Options::default()).unwrap();

    // 7z signature: '7z' BC AF 27 1C
    let bytes = std::fs::read(&dest).unwrap();
    assert_eq!(&bytes[..6], &[b'7', b'z', 0xBC, 0xAF, 0x27, 0x1C]);
}

#[test]
fn the_archive_round_trips_with_the_folder_name_intact() {
    let dir = fixture();
    let dest = dir.path().join("photos.7z");
    create(&dir.path().join("photos"), &dest, &Options::default()).unwrap();

    let out = dir.path().join("restored");
    sevenz_rust2::decompress_file(&dest, &out).unwrap();

    // Entry names are relative to the source's parent, as with `7z a photos.7z photos`.
    assert_eq!(
        std::fs::read_to_string(out.join("photos/a.txt")).unwrap(),
        "hello"
    );
    assert_eq!(
        std::fs::read_to_string(out.join("photos/sub/b.txt")).unwrap(),
        "world!"
    );
    assert_eq!(
        std::fs::read_to_string(out.join("photos/.git/config")).unwrap(),
        "junk"
    );
}

#[test]
fn excluded_files_are_absent_from_the_archive() {
    let dir = fixture();
    let dest = dir.path().join("photos.7z");
    let options = Options {
        exclude: vec![".git".to_string(), "b.txt".to_string()],
        ..Options::default()
    };
    create(&dir.path().join("photos"), &dest, &options).unwrap();

    let out = dir.path().join("restored");
    sevenz_rust2::decompress_file(&dest, &out).unwrap();

    assert!(out.join("photos/a.txt").exists());
    assert!(!out.join("photos/.git").exists());
    assert!(!out.join("photos/sub/b.txt").exists());
}

#[test]
fn exclusions_are_matched_by_component() {
    let dir = fixture();
    let options = Options {
        exclude: vec![".git".to_string()],
        ..Options::default()
    };

    let summary = create(
        &dir.path().join("photos"),
        &dir.path().join("photos.7z"),
        &options,
    )
    .unwrap();

    assert_eq!(summary.file_count, 2, "the .git folder should be skipped");
    assert_eq!(summary.source_bytes, 5 + 6);
}

#[test]
fn refuses_to_overwrite_without_force() {
    let dir = fixture();
    let source = dir.path().join("photos");
    let dest = dir.path().join("photos.7z");

    create(&source, &dest, &Options::default()).unwrap();
    assert!(matches!(
        create(&source, &dest, &Options::default()),
        Err(Error::Archive(_))
    ));

    let overwrite = Options {
        overwrite: true,
        ..Options::default()
    };
    create(&source, &dest, &overwrite).unwrap();
}

#[test]
fn refuses_to_write_into_the_source_folder() {
    let dir = fixture();
    let source = dir.path().join("photos");

    let err = create(&source, &source.join("self.7z"), &Options::default()).unwrap_err();
    assert!(err.to_string().contains("inside the folder"), "{err}");
}

/// The destination guard must survive differently spelled paths; a symlink stands in for Windows `\\?\` and 8.3 names.
#[cfg(unix)]
#[test]
fn refuses_to_write_into_the_source_folder_by_another_name() {
    let dir = fixture();
    let source = dir.path().join("photos");
    let link = dir.path().join("link");
    std::os::unix::fs::symlink(&source, &link).unwrap();

    let err = create(&source, &link.join("self.7z"), &Options::default()).unwrap_err();
    assert!(err.to_string().contains("inside the folder"), "{err}");
}

#[test]
fn rejects_missing_and_non_directory_sources() {
    let dir = fixture();

    assert!(matches!(
        create(
            &dir.path().join("absent"),
            &dir.path().join("x.7z"),
            &Options::default()
        ),
        Err(Error::NotFound { .. })
    ));

    assert!(matches!(
        create(
            &dir.path().join("photos").join("a.txt"),
            &dir.path().join("x.7z"),
            &Options::default()
        ),
        Err(Error::Archive(_))
    ));
}

#[test]
fn rejects_an_empty_folder() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("empty");
    std::fs::create_dir(&source).unwrap();

    let err = create(&source, &dir.path().join("x.7z"), &Options::default()).unwrap_err();
    assert!(err.to_string().contains("no files"), "{err}");
}
