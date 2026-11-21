use super::*;

fn tool(name: &str, versions: &[(&str, bool)], pinned: Option<&str>) -> ToolChoice {
    ToolChoice {
        name: name.to_string(),
        versions: versions
            .iter()
            .map(|(name, archived)| VersionChoice {
                name: name.to_string(),
                archived: *archived,
            })
            .collect(),
        pinned: pinned.map(str::to_string),
    }
}

fn sample() -> Menu {
    open(vec![
        tool("nodejs", &[("18.20", true), ("22.16.0", false)], None),
        tool("blender", &[("4.2", false)], Some("4.2")),
    ])
}

/// Press every key in turn, expecting the menu to stay open throughout.
fn presses(menu: Menu, keys: &[Key]) -> Menu {
    keys.iter().fold(menu, |menu, key| match press(menu, *key) {
        Step::Open(next) => next,
        other => panic!("expected the menu to stay open after {key:?}, got {other:?}"),
    })
}

#[test]
fn picking_a_version_pins_it_and_returns_to_the_tool_list() {
    let menu = presses(sample(), &[Key::Enter, Key::Up, Key::Enter]);

    assert_eq!(menu.screen, Screen::Tools { cursor: 0 });
    assert_eq!(menu.tools[0].pinned.as_deref(), Some("18.20"));
    assert_eq!(menu.tools[1].pinned.as_deref(), Some("4.2"));
}

#[test]
fn opening_a_tool_starts_on_its_pin_or_its_newest_version() {
    let unpinned = presses(sample(), &[Key::Enter]);
    assert_eq!(unpinned.screen, Screen::Versions { tool: 0, cursor: 1 });

    let pinned = presses(sample(), &[Key::Down, Key::Enter]);
    assert_eq!(pinned.screen, Screen::Versions { tool: 1, cursor: 0 });
}

#[test]
fn the_row_after_the_versions_clears_the_pin() {
    let menu = presses(sample(), &[Key::Down, Key::Enter, Key::Down, Key::Enter]);
    assert_eq!(menu.tools[1].pinned, None);
}

#[test]
fn back_leaves_the_pin_alone() {
    let menu = presses(sample(), &[Key::Down, Key::Enter, Key::Down, Key::Back]);
    assert_eq!(menu.screen, Screen::Tools { cursor: 1 });
    assert_eq!(menu.tools[1].pinned.as_deref(), Some("4.2"));
}

#[test]
fn the_cursor_wraps_around() {
    // Two tools plus "save and exit".
    assert_eq!(
        presses(sample(), &[Key::Up]).screen,
        Screen::Tools { cursor: 2 }
    );
    assert_eq!(
        presses(sample(), &[Key::Down, Key::Down, Key::Down]).screen,
        Screen::Tools { cursor: 0 }
    );
}

#[test]
fn save_returns_the_choices_from_the_key_or_the_last_row() {
    let menu = presses(sample(), &[Key::Enter, Key::Enter]);
    let expected = menu.tools.clone();

    assert_eq!(press(menu.clone(), Key::Save), Step::Save(expected.clone()));
    let on_save_row = presses(menu, &[Key::Up]);
    assert_eq!(press(on_save_row, Key::Enter), Step::Save(expected));
}

#[test]
fn save_is_ignored_inside_a_tool_and_quit_works_everywhere() {
    let inside = presses(sample(), &[Key::Enter]);
    assert_eq!(press(inside.clone(), Key::Save), Step::Open(inside.clone()));
    assert_eq!(press(inside, Key::Quit), Step::Quit);
    assert_eq!(press(sample(), Key::Back), Step::Quit);
}

#[test]
fn render_marks_the_cursor_pins_and_archived_versions() {
    let tools = render(&sample());
    assert_eq!(tools[0].text, "> nodejs   (not pinned)");
    assert!(tools[0].selected);
    assert_eq!(tools[1].text, "  blender  4.2");
    assert_eq!(tools[2].text, "  Save and exit");
    assert!(tools[3].dimmed);

    let versions = render(&presses(sample(), &[Key::Enter]));
    assert_eq!(versions[0].text, "  nodejs:");
    assert_eq!(versions[1].text, "  18.20    archived, unpacked on save");
    assert!(versions[1].dimmed);
    assert_eq!(versions[2].text, "> 22.16.0");
    assert_eq!(versions[3].text, "  (not pinned)");
}
