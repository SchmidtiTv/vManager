use super::*;

/// The step that follows pressing `key` in `menu`.
pub fn press(menu: Menu, key: Key) -> Step {
    if key == Key::Quit {
        return Step::Quit;
    }

    match menu.screen {
        Screen::Tools { cursor } => {
            let rows = menu.tools.len() + 1;
            let on_save = cursor == menu.tools.len();
            match key {
                Key::Up => Step::Open(Menu {
                    screen: Screen::Tools {
                        cursor: up(cursor, rows),
                    },
                    ..menu
                }),
                Key::Down => Step::Open(Menu {
                    screen: Screen::Tools {
                        cursor: down(cursor, rows),
                    },
                    ..menu
                }),
                Key::Save => Step::Save(menu.tools),
                Key::Enter if on_save => Step::Save(menu.tools),
                Key::Enter => {
                    let screen = Screen::Versions {
                        tool: cursor,
                        cursor: initial_version_cursor(&menu.tools[cursor]),
                    };
                    Step::Open(Menu { screen, ..menu })
                }
                Key::Back | Key::Quit => Step::Quit,
            }
        }
        Screen::Versions { tool, cursor } => {
            let rows = menu.tools[tool].versions.len() + 1;
            let back = Screen::Tools { cursor: tool };
            match key {
                Key::Up => Step::Open(Menu {
                    screen: Screen::Versions {
                        tool,
                        cursor: up(cursor, rows),
                    },
                    ..menu
                }),
                Key::Down => Step::Open(Menu {
                    screen: Screen::Versions {
                        tool,
                        cursor: down(cursor, rows),
                    },
                    ..menu
                }),
                Key::Enter => {
                    let pinned = menu.tools[tool]
                        .versions
                        .get(cursor)
                        .map(|version| version.name.clone());
                    let tools = menu
                        .tools
                        .into_iter()
                        .enumerate()
                        .map(|(index, choice)| {
                            if index == tool {
                                ToolChoice {
                                    pinned: pinned.clone(),
                                    ..choice
                                }
                            } else {
                                choice
                            }
                        })
                        .collect();
                    Step::Open(Menu {
                        tools,
                        screen: back,
                    })
                }
                Key::Back => Step::Open(Menu {
                    screen: back,
                    ..menu
                }),
                // Saving is done from the tool list, where every pin is visible.
                Key::Save => Step::Open(menu),
                Key::Quit => Step::Quit,
            }
        }
    }
}

/// The pinned version's row, or the newest version when nothing is pinned.
pub(super) fn initial_version_cursor(tool: &ToolChoice) -> usize {
    tool.pinned
        .as_deref()
        .and_then(|pinned| {
            tool.versions
                .iter()
                .position(|version| version.name == pinned)
        })
        .unwrap_or(tool.versions.len().saturating_sub(1))
}

fn up(cursor: usize, rows: usize) -> usize {
    (cursor + rows - 1) % rows
}

fn down(cursor: usize, rows: usize) -> usize {
    (cursor + 1) % rows
}
