use std::io::{IsTerminal, Write};
use std::path::{Path, PathBuf};

use super::screen::choose;
use crate::commands::Context;
use crate::commands::run::tool_name;
use crate::commands::r#use::regenerate_shims;
use crate::db::{Database, FolderRecord};
use crate::error::{Error, Result};
use crate::menu::{self, ToolChoice, VersionChoice};
use crate::pinfile::{self, Pins};
use crate::sweep;
use crate::version::{self, Version};

/// A registered folder, named the way a pin file names it.
pub(super) struct Tool {
    pub(super) name: String,
    pub(super) path: PathBuf,
}

/// The menu path: let the user pick, then unpack, save and regenerate.
pub(super) fn interactive(
    ctx: &Context,
    db: &Database,
    tools: &[Tool],
    pin_path: &Path,
    pins: Pins,
) -> Result<()> {
    if !std::io::stdin().is_terminal() || !std::io::stderr().is_terminal() {
        return Err(Error::Pin(
            "the pin menu needs an interactive terminal; use `vmanager pin <TOOL> <VERSION>` instead"
                .to_string(),
        ));
    }
    if tools.is_empty() {
        if !ctx.is_quiet() {
            let mut out = std::io::stdout().lock();
            writeln!(out, "no folders registered yet")?;
            writeln!(out, "register one with `vmanager folder add <FOLDER>`")?;
        }
        return Ok(());
    }

    let choices = tools
        .iter()
        .map(|tool| {
            Ok(ToolChoice {
                name: tool.name.clone(),
                versions: version_choices(&tool.path)?,
                pinned: pins.get(&tool.name).cloned(),
            })
        })
        .collect::<Result<Vec<_>>>()?;

    let title = format!("Pin tool versions in {}", pin_path.display());
    let colorize = ctx.globals().color.should_colorize();
    let Some(chosen) = choose(menu::open(choices), &title, colorize)? else {
        if !ctx.is_quiet() {
            writeln!(std::io::stdout().lock(), "nothing saved")?;
        }
        return Ok(());
    };

    for (tool, choice) in tools.iter().zip(&chosen) {
        let archived = choice.pinned.as_ref().filter(|pinned| {
            choice
                .versions
                .iter()
                .any(|version| &&version.name == pinned && version.archived)
        });
        if let Some(version) = archived {
            unpack(ctx, tool, version)?;
        }
    }

    let merged = merge(pins, &chosen);
    save(db, pin_path, &merged)?;
    for (tool, choice) in tools.iter().zip(&chosen) {
        if choice.pinned.is_some() {
            regenerate_shims(ctx, &tool.path)?;
        }
    }

    if !ctx.is_quiet() {
        let mut out = std::io::stdout().lock();
        for choice in &chosen {
            match &choice.pinned {
                Some(version) => writeln!(out, "pinned {} -> {version}", choice.name)?,
                None => writeln!(out, "{} not pinned", choice.name)?,
            }
        }
        writeln!(out, "saved {}", pin_path.display())?;
    }
    Ok(())
}

/// Every registered folder by name; duplicate names are an error since a pin file could not tell them apart.
pub(super) fn registered_tools(folders: Vec<FolderRecord>) -> Result<Vec<Tool>> {
    let mut tools: Vec<Tool> = Vec::new();
    for record in folders {
        let name = tool_name(&record.path).ok_or_else(|| {
            Error::Pin(format!(
                "`{}` has no folder name to pin it by",
                record.path.display()
            ))
        })?;
        if let Some(existing) = tools.iter().find(|tool| tool.name == name) {
            return Err(Error::Pin(format!(
                "`{}` and `{}` are both registered as `{name}`; pin files name tools by folder name, so rename or unregister one of them",
                existing.path.display(),
                record.path.display()
            )));
        }
        tools.push(Tool {
            name,
            path: record.path,
        });
    }
    Ok(tools)
}

/// Every version of the tool in `folder`, oldest first; one both archived and unpacked counts as unpacked.
pub(super) fn version_choices(folder: &Path) -> Result<Vec<VersionChoice>> {
    let mut found: Vec<(Option<Version>, VersionChoice)> = version::list(folder)?
        .versions
        .into_iter()
        .map(|unpacked| {
            (
                unpacked.version,
                VersionChoice {
                    name: unpacked.name,
                    archived: false,
                },
            )
        })
        .collect();

    for archived in version::archived(folder)? {
        if !found.iter().any(|(_, choice)| choice.name == archived.name) {
            found.push((
                archived.version,
                VersionChoice {
                    name: archived.name,
                    archived: true,
                },
            ));
        }
    }

    found.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.name.cmp(&b.1.name)));
    Ok(found.into_iter().map(|(_, choice)| choice).collect())
}

/// The pin file's entries with the menu's choices applied; unregistered tools are kept as they were.
pub(super) fn merge(pins: Pins, chosen: &[ToolChoice]) -> Pins {
    chosen.iter().fold(pins, |mut merged, choice| {
        match &choice.pinned {
            Some(version) => merged.insert(choice.name.clone(), version.clone()),
            None => merged.remove(&choice.name),
        };
        merged
    })
}

pub(super) fn unpack(ctx: &Context, tool: &Tool, version: &str) -> Result<()> {
    let files = sweep::restore(&tool.path, version)?;
    if !ctx.is_quiet() {
        writeln!(
            std::io::stdout().lock(),
            "unpacked {} {version}  {files} file(s)",
            tool.name
        )?;
    }
    Ok(())
}

/// Write the pin file and remember it, so `vmanager run` protects its pins.
pub(super) fn save(db: &Database, pin_path: &Path, pins: &Pins) -> Result<()> {
    pinfile::write(pin_path, pins)?;
    db.add_pin_file(pin_path)
}
