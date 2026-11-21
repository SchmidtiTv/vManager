use super::*;

#[test]
fn the_archive_restores_to_the_original_folder() {
    let dir = tools(&["1.0", "2.0", "3.0"]);
    let plan = plan(dir.path(), 2).unwrap();
    sweep_one(dir.path(), &plan.victims[0], &Options::default()).unwrap();

    let out = dir.path().join("restored");
    sevenz_rust2::decompress_file(dir.path().join("1.0.vmversion"), &out).unwrap();
    assert_eq!(
        std::fs::read_to_string(out.join("1.0").join("tool.exe")).unwrap(),
        "build 1.0"
    );
}

#[test]
fn restore_unpacks_the_version_and_removes_its_archive() {
    let dir = tools(&["1.0", "2.0", "3.0"]);
    let plan = plan(dir.path(), 2).unwrap();
    sweep_one(dir.path(), &plan.victims[0], &Options::default()).unwrap();

    assert_eq!(restore(dir.path(), "1.0").unwrap(), 1);
    assert_eq!(
        std::fs::read_to_string(dir.path().join("1.0").join("tool.exe")).unwrap(),
        "build 1.0"
    );
    assert!(!dir.path().join("1.0.vmversion").exists());
}

#[test]
fn legacy_7z_archives_are_renamed_to_the_current_extension() {
    let dir = tools(&["3.0"]);
    std::fs::write(dir.path().join("1.0.7z"), b"old").unwrap();
    std::fs::write(dir.path().join("2.0.vmversion"), b"new").unwrap();

    let renamed = rename_legacy_archives(dir.path()).unwrap();

    assert_eq!(
        renamed,
        [Renamed {
            from: dir.path().join("1.0.7z"),
            to: dir.path().join("1.0.vmversion"),
        }]
    );
    assert_eq!(
        std::fs::read(dir.path().join("1.0.vmversion")).unwrap(),
        b"old"
    );
    assert!(rename_legacy_archives(dir.path()).unwrap().is_empty());
}

#[test]
fn a_legacy_archive_whose_new_name_is_taken_is_an_error() {
    let dir = tools(&["3.0"]);
    std::fs::write(dir.path().join("1.0.7z"), b"old").unwrap();
    std::fs::write(dir.path().join("1.0.vmversion"), b"new").unwrap();

    assert!(rename_legacy_archives(dir.path()).is_err());
    assert!(dir.path().join("1.0.7z").is_file());
}

#[test]
fn verification_rejects_a_mismatched_archive() {
    let dir = tools(&["1.0", "2.0", "3.0"]);
    let plan = plan(dir.path(), 2).unwrap();
    let dest = dir.path().join("1.0.vmversion");

    let mut summary =
        archive::create(&plan.victims[0].path, &dest, &archive::Options::default()).unwrap();
    verify(&summary).expect("a freshly written archive should verify");

    // Claim more files than the archive holds, as a truncated write would.
    summary.file_count += 1;
    let err = verify(&summary).unwrap_err();
    assert!(err.to_string().contains("left alone"), "{err}");
}

#[test]
fn verification_rejects_an_unreadable_archive() {
    let dir = tools(&["1.0"]);
    let dest = dir.path().join("broken.vmversion");
    std::fs::write(&dest, b"garbage").unwrap();

    let summary = Summary {
        source: dir.path().join("1.0"),
        archive: dest,
        file_count: 1,
        source_bytes: 9,
        archive_bytes: 7,
    };
    assert!(verify(&summary).is_err());
}
