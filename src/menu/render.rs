use super::*;

/// The lines that draw `menu`, top to bottom.
pub fn render(menu: &Menu) -> Vec<Line> {
    match menu.screen {
        Screen::Tools { cursor } => {
            let width = name_width(menu.tools.iter().map(|tool| tool.name.as_str()));
            let mut lines: Vec<Line> = menu
                .tools
                .iter()
                .enumerate()
                .map(|(index, tool)| {
                    let pinned = tool.pinned.as_deref().unwrap_or("(not pinned)");
                    row(
                        format!("{:<width$}  {pinned}", tool.name),
                        index == cursor,
                        false,
                    )
                })
                .collect();
            lines.push(row(
                "Save and exit".to_string(),
                cursor == menu.tools.len(),
                false,
            ));
            lines.push(hint("↑/↓ move · enter open · s save · q quit"));
            lines
        }
        Screen::Versions { tool, cursor } => {
            let choice = &menu.tools[tool];
            let width = name_width(choice.versions.iter().map(|version| version.name.as_str()));
            let mut lines = vec![row(format!("{}:", choice.name), false, false)];
            lines.extend(choice.versions.iter().enumerate().map(|(index, version)| {
                let marker = if choice.pinned.as_deref() == Some(version.name.as_str()) {
                    "  (pinned)"
                } else {
                    ""
                };
                let state = if version.archived {
                    "  archived, unpacked on save"
                } else {
                    ""
                };
                row(
                    format!("{:<width$}{state}{marker}", version.name),
                    index == cursor,
                    version.archived,
                )
            }));
            lines.push(row(
                "(not pinned)".to_string(),
                cursor == choice.versions.len(),
                false,
            ));
            lines.push(hint("↑/↓ move · enter pick · esc back · q quit"));
            lines
        }
    }
}

pub(super) fn name_width<'a>(names: impl Iterator<Item = &'a str>) -> usize {
    names.map(|name| name.chars().count()).max().unwrap_or(0)
}

fn row(text: String, selected: bool, dimmed: bool) -> Line {
    let prefix = if selected { "> " } else { "  " };
    Line {
        text: format!("{prefix}{text}"),
        selected,
        dimmed,
    }
}

fn hint(text: &str) -> Line {
    Line {
        text: text.to_string(),
        selected: false,
        dimmed: true,
    }
}
