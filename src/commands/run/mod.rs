//! `vmanager run` - the daily sweep; one folder failing does not stop the others.

mod folder;
mod targets;

use folder::{regenerate_shims, sweep_folder};
use targets::{pinned_versions, targets};

pub use targets::tool_name;

use std::collections::HashMap;
use std::io::Write;
use std::path::PathBuf;

use crate::archive::{self, human_bytes};
use crate::commands::Context;
use crate::error::{Error, Result};
use crate::sweep::{self};

#[derive(Debug, clap::Args)]
pub struct Args {
    /// Sweep only this folder; repeatable [default: every registered folder]
    #[arg(long, value_name = "FOLDER")]
    folder: Vec<PathBuf>,

    /// Versions to keep unpacked, overriding the configured and per-folder values
    #[arg(short, long, value_parser = clap::value_parser!(u32).range(1..))]
    keep: Option<u32>,

    /// Report what would be archived without changing anything
    #[arg(short = 'n', long)]
    dry_run: bool,

    /// Write the archives but leave the version folders in place
    #[arg(long)]
    keep_source: bool,

    /// Replace an archive that already exists
    #[arg(short, long)]
    force: bool,

    /// Compression level, 0 (fastest) to 9 (smallest)
    #[arg(short, long, value_parser = clap::value_parser!(u32).range(archive::MIN_LEVEL as i64..=archive::MAX_LEVEL as i64))]
    level: Option<u32>,

    /// Compression threads; more threads are faster and compress slightly worse
    #[arg(short, long, value_parser = clap::value_parser!(u32).range(1..=256))]
    threads: Option<u32>,

    /// Skip files and folders with this name; repeatable
    #[arg(short = 'x', long, value_name = "NAME")]
    exclude: Vec<String>,
}

/// Running totals across every folder in one sweep.
#[derive(Debug, Default)]
struct Totals {
    archived: u64,
    planned: u64,
    skipped: u64,
    /// Versions that aged out of the newest few but a `.vmanagerversions` still pins.
    protected: u64,
    failed: u64,
    freed: u64,
}

pub fn run(args: &Args, ctx: &Context) -> Result<()> {
    let config = ctx.config()?;
    let db = ctx.open_database()?;

    let options = sweep::Options {
        archive: archive::Options {
            level: args.level.unwrap_or(config.compression_level()?),
            threads: args.threads.unwrap_or(config.compression_threads()?),
            exclude: args.exclude.clone(),
            overwrite: args.force,
        },
        dry_run: args.dry_run,
        keep_source: args.keep_source,
    };

    // Validated before any folder is touched, so a config typo is an error, not a surprising sweep.
    let default_keep = config.keep_versions()?;

    let targets = targets(args, &db)?;
    if targets.is_empty() {
        if !ctx.is_quiet() {
            let mut out = std::io::stdout().lock();
            writeln!(out, "no folders registered yet")?;
            writeln!(out, "register one with `vmanager folder add <FOLDER>`")?;
        }
        return Ok(());
    }

    // Read before any folder is touched: an unparseable pin file means nothing may be archived.
    let pinned = pinned_versions(&db, args.dry_run)?;
    let no_pins = HashMap::new();

    let mut totals = Totals::default();

    for target in &targets {
        // `--keep` overrides this run; otherwise the folder's own setting wins over the config default.
        let keep = args
            .keep
            .or_else(|| target.record.as_ref().and_then(|record| record.keep))
            .unwrap_or(default_keep);

        let pins = tool_name(&target.path)
            .and_then(|name| pinned.get(&name))
            .unwrap_or(&no_pins);

        match sweep_folder(ctx, &db, target, keep, &options, pins, &mut totals) {
            Ok(()) => {
                // Regenerated even if nothing was archived: `current` may have been swept out from under.
                if !args.dry_run
                    && let Err(err) = regenerate_shims(ctx, &db, target)
                {
                    tracing::error!(folder = %target.path.display(), error = %err, "shim regeneration failed");
                    eprintln!("error: {}: {err}", target.path.display());
                    totals.failed += 1;
                }
            }
            Err(err) => {
                // Report and carry on: the next folder may be perfectly healthy.
                tracing::error!(folder = %target.path.display(), error = %err, "sweep failed");
                eprintln!("error: {}: {err}", target.path.display());
                totals.failed += 1;
            }
        }
    }

    report(ctx, &totals, args.dry_run)?;

    if totals.failed > 0 {
        return Err(Error::Archive(format!(
            "{} of {} folder(s) could not be swept",
            totals.failed,
            targets.len()
        )));
    }

    Ok(())
}

fn report(ctx: &Context, totals: &Totals, dry_run: bool) -> Result<()> {
    if ctx.is_quiet() {
        return Ok(());
    }

    let mut out = std::io::stdout().lock();
    if dry_run {
        writeln!(
            out,
            "\ndry run: {} version(s) would be archived, {} skipped, {} protected",
            totals.planned, totals.skipped, totals.protected
        )?;
        return Ok(());
    }

    writeln!(
        out,
        "\n{} archived, {} skipped, {} protected, {} failed, {} freed",
        totals.archived,
        totals.skipped,
        totals.protected,
        totals.failed,
        human_bytes(totals.freed)
    )?;
    Ok(())
}
