use super::*;

#[test]
fn parses_the_digit_runs_in_a_name() {
    assert_eq!(Version::parse("4.2").unwrap().parts(), &[4, 2]);
    assert_eq!(Version::parse("v4.2.1").unwrap().parts(), &[4, 2, 1]);
    assert_eq!(Version::parse("Blender-4.2").unwrap().parts(), &[4, 2]);
    assert_eq!(Version::parse("2026-08-04").unwrap().parts(), &[2026, 8, 4]);
    assert_eq!(Version::parse("1_0_0-beta").unwrap().parts(), &[1, 0, 0]);
}

#[test]
fn a_name_without_digits_has_no_version() {
    assert!(Version::parse("current").is_none());
    assert!(Version::parse("").is_none());
    assert!(Version::parse(".cache").is_none());
}

#[test]
fn versions_compare_numerically_not_lexically() {
    // "4.10" is newer than "4.9" but sorts before it as a string.
    assert!(Version::parse("4.9") < Version::parse("4.10"));
    assert!(Version::parse("1.2") < Version::parse("1.2.1"));
    assert!(Version::parse("2.0") > Version::parse("1.99.99"));
}

#[test]
fn three_component_versions_order_on_the_patch_number() {
    // Every digit run is a component, so patch releases order like major ones.
    let listing = sort(vec![
        folder("4.10.4", 100),
        folder("4.9.12", 200),
        folder("4.10.3", 300),
        folder("4.10", 400),
    ]);

    assert_eq!(names(&listing), ["4.9.12", "4.10", "4.10.3", "4.10.4"]);
}

#[test]
fn a_version_number_too_large_for_u64_saturates() {
    let huge = "9".repeat(40);
    assert_eq!(Version::parse(&huge).unwrap().parts(), &[u64::MAX]);
}

#[test]
fn versions_render_dotted() {
    assert_eq!(Version::parse("v4.2.1").unwrap().to_string(), "4.2.1");
}
