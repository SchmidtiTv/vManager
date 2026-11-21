use super::*;

#[test]
fn numbered_folders_sort_oldest_first() {
    let listing = sort(vec![
        folder("4.10", 300),
        folder("4.2", 100),
        folder("4.9", 200),
    ]);

    assert_eq!(listing.order, OrderKey::Version);
    assert_eq!(names(&listing), ["4.2", "4.9", "4.10"]);
}

#[test]
fn version_order_ignores_modification_time() {
    // Touching an old folder must not make it look new.
    let listing = sort(vec![folder("1.0", 9_999), folder("2.0", 1)]);
    assert_eq!(names(&listing), ["1.0", "2.0"]);
}

#[test]
fn unnumbered_folders_are_ignored_when_others_are_numbered() {
    let listing = sort(vec![
        folder("current", 500),
        folder("4.1", 100),
        folder("4.2", 200),
    ]);

    assert_eq!(names(&listing), ["4.1", "4.2"]);
    assert_eq!(listing.ignored, [PathBuf::from("/tools/current")]);
}

#[test]
fn modification_time_decides_when_nothing_is_numbered() {
    let listing = sort(vec![
        folder("newest", 300),
        folder("oldest", 100),
        folder("middle", 200),
    ]);

    assert_eq!(listing.order, OrderKey::Modified);
    assert_eq!(names(&listing), ["oldest", "middle", "newest"]);
    assert!(listing.ignored.is_empty());
}

#[test]
fn reserved_names_are_ignored_even_when_nothing_is_numbered() {
    // Without this, `current`/`shim` in a date-versioned folder would be swept as versions.
    let listing = sort(vec![
        folder("current", 500),
        folder("shim", 50),
        folder("oldest", 100),
        folder("newest", 200),
    ]);

    assert_eq!(listing.order, OrderKey::Modified);
    assert_eq!(names(&listing), ["oldest", "newest"]);
    assert_eq!(
        listing.ignored,
        [
            PathBuf::from("/tools/current"),
            PathBuf::from("/tools/shim")
        ]
    );
}

#[test]
fn reserved_names_are_ignored_alongside_numbered_versions() {
    let listing = sort(vec![
        folder("shim", 500),
        folder("4.1", 100),
        folder("4.2", 200),
    ]);

    assert_eq!(names(&listing), ["4.1", "4.2"]);
    assert_eq!(listing.ignored, [PathBuf::from("/tools/shim")]);
}

#[test]
fn equal_versions_break_the_tie_on_name() {
    let listing = sort(vec![folder("v4.1", 100), folder("4.1", 200)]);
    assert_eq!(names(&listing), ["4.1", "v4.1"]);
}
