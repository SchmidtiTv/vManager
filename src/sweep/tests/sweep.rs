use super::*;

#[test]
fn archives_the_folder_and_deletes_it() {
    let dir = tools(&["1.0", "2.0", "3.0"]);
    let plan = plan(dir.path(), 2).unwrap();
    let victim = &plan.victims[0];

    let outcome = sweep_one(dir.path(), victim, &Options::default()).unwrap();

    let Outcome::Archived { summary, deleted } = outcome else {
        panic!("expected the version to be archived, got {outcome:?}");
    };
    assert!(deleted);
    assert_eq!(summary.file_count, 1);

    let dest = dir.path().join("1.0.vmversion");
    assert!(dest.is_file(), "the archive should be next to the versions");
    assert!(
        !dir.path().join("1.0").exists(),
        "the folder should be gone"
    );
    assert!(dir.path().join("2.0").exists(), "2.0 must be untouched");
    assert!(dir.path().join("3.0").exists(), "3.0 must be untouched");
}

#[test]
fn keep_source_archives_without_deleting() {
    let dir = tools(&["1.0", "2.0", "3.0"]);
    let plan = plan(dir.path(), 2).unwrap();
    let options = Options {
        keep_source: true,
        ..Options::default()
    };

    let outcome = sweep_one(dir.path(), &plan.victims[0], &options).unwrap();

    assert!(matches!(outcome, Outcome::Archived { deleted: false, .. }));
    assert!(dir.path().join("1.0.vmversion").is_file());
    assert!(dir.path().join("1.0").is_dir(), "nothing should be deleted");
}

#[test]
fn a_dry_run_touches_nothing() {
    let dir = tools(&["1.0", "2.0", "3.0"]);
    let plan = plan(dir.path(), 2).unwrap();
    let options = Options {
        dry_run: true,
        ..Options::default()
    };

    let outcome = sweep_one(dir.path(), &plan.victims[0], &options).unwrap();

    assert!(matches!(outcome, Outcome::Planned));
    assert_eq!(outcome.freed_bytes(), 0);
    assert!(!dir.path().join("1.0.vmversion").exists());
    assert!(dir.path().join("1.0").is_dir());
}

#[test]
fn only_a_deleted_folder_counts_as_freed_space() {
    let kept_dir = tools(&["1.0", "2.0", "3.0"]);
    let kept_plan = plan(kept_dir.path(), 2).unwrap();
    let kept = Options {
        keep_source: true,
        ..Options::default()
    };

    // The archive exists either way; only removing the folder frees disk.
    assert_eq!(
        sweep_one(kept_dir.path(), &kept_plan.victims[0], &kept)
            .unwrap()
            .freed_bytes(),
        0
    );

    let dir = tools(&["1.0", "2.0", "3.0"]);
    let deleted_plan = plan(dir.path(), 2).unwrap();
    let outcome = sweep_one(dir.path(), &deleted_plan.victims[0], &Options::default()).unwrap();
    let Outcome::Archived { ref summary, .. } = outcome else {
        panic!("expected an archive, got {outcome:?}");
    };
    assert_eq!(
        outcome.freed_bytes(),
        summary.source_bytes.saturating_sub(summary.archive_bytes)
    );
}

#[test]
fn an_existing_archive_is_skipped_not_overwritten() {
    let dir = tools(&["1.0", "2.0", "3.0"]);
    let plan = plan(dir.path(), 2).unwrap();
    std::fs::write(dir.path().join("1.0.vmversion"), b"not really an archive").unwrap();

    let outcome = sweep_one(dir.path(), &plan.victims[0], &Options::default()).unwrap();

    let Outcome::Skipped { reason } = outcome else {
        panic!("expected a skip, got {outcome:?}");
    };
    assert!(reason.contains("--force"), "{reason}");
    // Neither the stale archive nor the folder is destroyed while the two disagree.
    assert_eq!(
        std::fs::read(dir.path().join("1.0.vmversion")).unwrap(),
        b"not really an archive"
    );
    assert!(dir.path().join("1.0").is_dir());
}

#[test]
fn force_replaces_an_existing_archive() {
    let dir = tools(&["1.0", "2.0", "3.0"]);
    let plan = plan(dir.path(), 2).unwrap();
    std::fs::write(dir.path().join("1.0.vmversion"), b"stale").unwrap();

    let options = Options {
        archive: archive::Options {
            overwrite: true,
            ..archive::Options::default()
        },
        ..Options::default()
    };
    let outcome = sweep_one(dir.path(), &plan.victims[0], &options).unwrap();

    assert!(matches!(outcome, Outcome::Archived { deleted: true, .. }));
    assert!(!dir.path().join("1.0").exists());
}

#[test]
fn an_empty_version_folder_fails_without_deleting_it() {
    let dir = tools(&["2.0", "3.0"]);
    let empty = dir.path().join("1.0");
    std::fs::create_dir(&empty).unwrap();

    let plan = plan(dir.path(), 2).unwrap();
    assert_eq!(victim_names(&plan), ["1.0"]);

    // `archive::create` refuses an empty folder; the folder must survive.
    assert!(sweep_one(dir.path(), &plan.victims[0], &Options::default()).is_err());
    assert!(empty.is_dir());
}
