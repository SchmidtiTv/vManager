use super::*;

#[test]
fn keeps_the_newest_and_targets_the_rest() {
    let dir = tools(&["1.0", "2.0", "3.0", "4.0"]);
    let plan = plan(dir.path(), 2).unwrap();

    assert_eq!(victim_names(&plan), ["1.0", "2.0"]);
    assert_eq!(
        plan.kept
            .iter()
            .map(|entry| entry.name.as_str())
            .collect::<Vec<_>>(),
        ["3.0", "4.0"]
    );
    assert_eq!(plan.version_count(), 4);
}

#[test]
fn nothing_to_do_at_or_below_the_limit() {
    for versions in [&["1.0", "2.0"][..], &["1.0"][..], &[][..]] {
        let dir = tools(versions);
        let plan = plan(dir.path(), 2).unwrap();
        assert!(plan.is_empty(), "should be a no-op for {versions:?}");
    }
}

#[test]
fn a_keep_of_zero_still_keeps_one() {
    // The floor is one: sweeping every version would leave the tool unusable.
    let dir = tools(&["1.0", "2.0"]);
    let plan = plan(dir.path(), 0).unwrap();
    assert_eq!(victim_names(&plan), ["1.0"]);
}

#[test]
fn protecting_a_pinned_version_moves_it_out_of_the_victims() {
    let dir = tools(&["1.0", "2.0", "3.0", "4.0"]);
    let pinned = HashSet::from(["1.0".to_string()]);
    let plan = plan(dir.path(), 2).unwrap().protect(&pinned);

    assert_eq!(victim_names(&plan), ["2.0"]);
    assert_eq!(plan.protected[0].name, "1.0");
    assert_eq!(plan.version_count(), 4);
}

#[test]
fn protecting_a_version_that_is_already_kept_changes_nothing() {
    let dir = tools(&["1.0", "2.0", "3.0"]);
    let pinned = HashSet::from(["3.0".to_string()]);
    let plan = plan(dir.path(), 2).unwrap().protect(&pinned);

    assert_eq!(victim_names(&plan), ["1.0"]);
    assert!(plan.protected.is_empty());
}

#[test]
fn non_version_folders_are_never_swept() {
    let dir = tools(&["1.0", "2.0", "3.0"]);
    std::fs::create_dir(dir.path().join("current")).unwrap();

    let plan = plan(dir.path(), 2).unwrap();

    assert_eq!(victim_names(&plan), ["1.0"]);
    assert_eq!(plan.ignored, [dir.path().join("current")]);
}
