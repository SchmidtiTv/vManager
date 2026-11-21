use std::collections::HashSet;
use std::io::Write;

use super::targets::{Target, ToolPins};
use super::*;
use crate::archive::human_bytes;
use crate::commands::Context;
use crate::db::Database;
use crate::error::Result;
use crate::shim;
use crate::sweep::{self, Outcome};

pub(super) fn sweep_folder(
    ctx: &Context,
    db: &Database,
    target: &Target,
    keep: u32,
    options: &sweep::Options,
    pins: &ToolPins,
    totals: &mut Totals,
) -> Result<()> {
    let pinned: HashSet<String> = pins.keys().cloned().collect();
    let plan = sweep::plan(&target.path, keep)?.protect(&pinned);
    let quiet = ctx.is_quiet();
    let mut out = std::io::stdout().lock();

    if !quiet {
        writeln!(
            out,
            "{}  {} version(s), keeping {keep}",
            plan.root.display(),
            plan.version_count()
        )?;
        for ignored in &plan.ignored {
            writeln!(out, "  ignoring {} (no version number)", ignored.display())?;
        }
        for protected in &plan.protected {
            let files: Vec<String> = pins[&protected.name]
                .iter()
                .map(|file| file.display().to_string())
                .collect();
            writeln!(
                out,
                "  keeping {} (pinned by {})",
                protected.name,
                files.join(", ")
            )?;
        }
    }
    totals.protected += plan.protected.len() as u64;

    // Not under `--dry-run`, which must leave the disk exactly as it found it.
    if !options.dry_run {
        for renamed in sweep::rename_legacy_archives(&target.path)? {
            // A database problem is only a warning; the file already has its new name.
            if let Err(err) = db.rename_archive(&renamed.from, &renamed.to) {
                tracing::warn!(error = %err, archive = %renamed.to.display(), "archive renamed but its record could not be updated");
            }
            if !quiet {
                writeln!(
                    out,
                    "  renamed {} -> {}",
                    renamed
                        .from
                        .file_name()
                        .unwrap_or_default()
                        .to_string_lossy(),
                    renamed.to.file_name().unwrap_or_default().to_string_lossy()
                )?;
            }
        }
    }

    if plan.is_empty() {
        if !quiet {
            writeln!(out, "  nothing to archive")?;
        }
        return Ok(());
    }

    for victim in &plan.victims {
        let outcome = sweep::sweep_one(&plan.root, victim, options)?;
        totals.freed += outcome.freed_bytes();

        match &outcome {
            Outcome::Archived { summary, deleted } => {
                totals.archived += 1;
                record(db, summary, target);

                if !quiet {
                    writeln!(
                        out,
                        "  archived {} -> {}  {} file(s), {} -> {}{}",
                        victim.name,
                        summary
                            .archive
                            .file_name()
                            .unwrap_or(summary.archive.as_os_str())
                            .to_string_lossy(),
                        summary.file_count,
                        human_bytes(summary.source_bytes),
                        human_bytes(summary.archive_bytes),
                        if *deleted {
                            format!(", freed {}", human_bytes(outcome.freed_bytes()))
                        } else {
                            ", folder kept".to_string()
                        },
                    )?;
                }
            }
            Outcome::Planned => {
                totals.planned += 1;
                if !quiet {
                    writeln!(
                        out,
                        "  would archive {} -> {}",
                        victim.name,
                        sweep::destination(&plan.root, victim)
                            .file_name()
                            .unwrap_or_default()
                            .to_string_lossy()
                    )?;
                }
            }
            Outcome::Skipped { reason } => {
                totals.skipped += 1;
                if !quiet {
                    writeln!(out, "  skipped {}: {reason}", victim.name)?;
                }
            }
        }
    }

    Ok(())
}

/// Rebuild a target's `shim\` against `current`, or the newest unpacked version.
pub(super) fn regenerate_shims(ctx: &Context, db: &Database, target: &Target) -> Result<()> {
    let hooks = db
        .hooks_for_folder(&target.path)?
        .into_iter()
        .map(|hook| (hook.command, hook.script_path))
        .collect();

    let reports = shim::write_shims(&target.path, &hooks)?;
    if !ctx.is_quiet() && !reports.is_empty() {
        writeln!(
            std::io::stdout().lock(),
            "  shim: {} command(s)",
            reports.len()
        )?;
    }
    Ok(())
}

/// Save the archive to the database; a failure only warns, since the files are the source of truth.
pub(super) fn record(db: &Database, summary: &crate::archive::Summary, target: &Target) {
    let folder_id = target.record.as_ref().map(|record| record.id);
    match db.record_archive(summary, folder_id) {
        Ok(id) => tracing::info!(id, "recorded archive"),
        Err(err) => tracing::warn!(
            error = %err,
            archive = %summary.archive.display(),
            "archive created but could not be recorded in the database"
        ),
    }
}
