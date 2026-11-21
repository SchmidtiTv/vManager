use super::interactive::{merge, registered_tools, version_choices};
use std::path::PathBuf;

use crate::db::FolderRecord;
use crate::menu::ToolChoice;
use crate::pinfile::Pins;

fn record(path: &str) -> FolderRecord {
    FolderRecord {
        id: 1,
        path: PathBuf::from(path),
        keep: None,
        added_at: String::new(),
    }
}

#[test]
fn two_registered_folders_with_the_same_name_are_an_error_naming_both() {
    let err = registered_tools(vec![record("/a/nodejs"), record("/b/nodejs")])
        .err()
        .expect("duplicate names must be rejected");
    let message = err.to_string();
    assert!(
        message.contains("/a/nodejs") || message.contains("\\a\\nodejs"),
        "{message}"
    );
    assert!(message.contains("nodejs"), "{message}");
}

#[test]
fn merge_applies_choices_and_keeps_pins_for_other_tools() {
    let pins = Pins::from([
        ("nodejs".to_string(), "18.20".to_string()),
        ("python".to_string(), "3.12".to_string()),
        ("unregistered".to_string(), "1.0".to_string()),
    ]);
    let chosen = [
        ToolChoice {
            name: "nodejs".to_string(),
            versions: Vec::new(),
            pinned: Some("22.16.0".to_string()),
        },
        ToolChoice {
            name: "python".to_string(),
            versions: Vec::new(),
            pinned: None,
        },
    ];

    assert_eq!(
        merge(pins, &chosen),
        Pins::from([
            ("nodejs".to_string(), "22.16.0".to_string()),
            ("unregistered".to_string(), "1.0".to_string()),
        ])
    );
}

#[test]
fn version_choices_list_unpacked_and_archived_oldest_first() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir(dir.path().join("4.10")).unwrap();
    std::fs::create_dir(dir.path().join("4.2")).unwrap();
    std::fs::write(dir.path().join("4.1.vmversion"), b"").unwrap();

    let choices = version_choices(dir.path()).unwrap();
    let names: Vec<(&str, bool)> = choices
        .iter()
        .map(|choice| (choice.name.as_str(), choice.archived))
        .collect();
    assert_eq!(names, [("4.1", true), ("4.2", false), ("4.10", false)]);
}
