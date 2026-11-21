//! `vmanager pin` - choose which version of each tool the current directory uses.

mod interactive;

use interactive::{interactive, registered_tools, save, unpack, version_choices};
mod screen;

#[cfg(test)]
mod tests;

use std::io::Write;

use crate::archive;
use crate::commands::Context;
use crate::commands::r#use::regenerate_shims;
use crate::error::{Error, Result};
use crate::pinfile::{self};

#[derive(Debug, clap::Args)]
pub struct Args {
    /// A registered folder's name, e.g. `nodejs` [default: open the menu]
    #[arg(value_name = "TOOL")]
    tool: Option<String>,

    /// The version to pin [default: show the current pin]
    // Named `target`: a positional `version` collides with clap's `--version`.
    #[arg(value_name = "VERSION", requires = "tool", conflicts_with = "clear")]
    target: Option<String>,

    /// Remove the tool's pin instead of setting it
    #[arg(long, requires = "tool")]
    clear: bool,
}

pub fn run(args: &Args, ctx: &Context) -> Result<()> {
    let db = ctx.open_database()?;
    let tools = registered_tools(db.folders()?)?;
    let pin_path = archive::canonical_dir(&std::env::current_dir()?)?.join(pinfile::FILE_NAME);
    let pins = pinfile::read_or_empty(&pin_path)?;

    let Some(name) = &args.tool else {
        return interactive(ctx, &db, &tools, &pin_path, pins);
    };

    if args.clear {
        let mut cleared = pins;
        if cleared.remove(name).is_none() {
            return Err(Error::NotFound {
                kind: "pin",
                name: format!("{name} in {}", pin_path.display()),
            });
        }
        save(&db, &pin_path, &cleared)?;
        if !ctx.is_quiet() {
            writeln!(
                std::io::stdout().lock(),
                "unpinned {name} in {}",
                pin_path.display()
            )?;
        }
        return Ok(());
    }

    let Some(version) = &args.target else {
        if !ctx.is_quiet() {
            let mut out = std::io::stdout().lock();
            match pins.get(name) {
                Some(version) => writeln!(out, "{name} -> {version}  ({})", pin_path.display())?,
                None => writeln!(out, "{name} is not pinned in {}", pin_path.display())?,
            }
        }
        return Ok(());
    };

    let tool = tools
        .iter()
        .find(|tool| &tool.name == name)
        .ok_or_else(|| Error::NotFound {
            kind: "registered tool",
            name: name.clone(),
        })?;
    let choice = version_choices(&tool.path)?
        .into_iter()
        .find(|choice| &choice.name == version)
        .ok_or_else(|| Error::NotFound {
            kind: "version",
            name: format!("{version} of {name}"),
        })?;

    if choice.archived {
        unpack(ctx, tool, version)?;
    }
    let mut pinned = pins;
    pinned.insert(name.clone(), version.clone());
    save(&db, &pin_path, &pinned)?;
    regenerate_shims(ctx, &tool.path)?;

    if !ctx.is_quiet() {
        writeln!(
            std::io::stdout().lock(),
            "pinned {name} -> {version}  ({})",
            pin_path.display()
        )?;
    }
    Ok(())
}
