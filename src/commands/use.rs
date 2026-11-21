//! `vmanager use` - point a registered folder's `current` link at one of its versions.

use std::io::Write;
use std::path::PathBuf;

use crate::archive;
use crate::commands::Context;
use crate::error::Result;
use crate::link;
use crate::shim;

#[derive(Debug, clap::Args)]
pub struct Args {
    /// A folder shown by `vmanager list`
    #[arg(value_name = "FOLDER")]
    folder: PathBuf,

    /// The version to point `current` at [default: show what it is set to]
    // Named `target`: a positional `version` collides with clap's propagated `--version`.
    #[arg(value_name = "VERSION", conflicts_with = "clear")]
    target: Option<String>,

    /// Remove the current link instead of setting it
    #[arg(long)]
    clear: bool,
}

pub fn run(args: &Args, ctx: &Context) -> Result<()> {
    let folder = archive::canonical_dir(&args.folder)?;
    let mut out = std::io::stdout().lock();

    if args.clear {
        let existed = link::clear(&folder)?;
        if !ctx.is_quiet() {
            if existed {
                writeln!(out, "cleared {}", folder.join(link::LINK_NAME).display())?;
            } else {
                writeln!(out, "{} has no current link", folder.display())?;
            }
        }
        return Ok(());
    }

    let Some(version) = &args.target else {
        if !ctx.is_quiet() {
            match link::current(&folder)? {
                Some(version) => writeln!(
                    out,
                    "{} -> {version}",
                    folder.join(link::LINK_NAME).display()
                )?,
                None => writeln!(out, "{} has no current link", folder.display())?,
            }
        }
        return Ok(());
    };

    let target = link::set(&folder, version)?;
    if !ctx.is_quiet() {
        writeln!(out, "{} -> {version}", target.display())?;
    }

    // Shims are regenerated because the new version may have a different layout of binaries.
    regenerate_shims(ctx, &folder)?;

    Ok(())
}

/// Rebuild `<folder>/shim/` against `current`, or the newest unpacked version.
pub fn regenerate_shims(ctx: &Context, folder: &std::path::Path) -> Result<()> {
    let db = ctx.open_database()?;
    let hooks = db
        .hooks_for_folder(folder)?
        .into_iter()
        .map(|hook| (hook.command, hook.script_path))
        .collect();

    let reports = shim::write_shims(folder, &hooks)?;
    if !ctx.is_quiet() && !reports.is_empty() {
        writeln!(
            std::io::stdout().lock(),
            "  shim: {} command(s)",
            reports.len()
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::GlobalArgs;

    /// A `Context` with its database under `root` instead of the platform data directory.
    fn ctx(root: &std::path::Path) -> Context {
        let config = root.join("config.toml");
        std::fs::write(
            &config,
            format!("data_dir = '{}'\n", root.join("data").display()),
        )
        .unwrap();
        Context::new(GlobalArgs {
            verbose: 0,
            quiet: false,
            config: Some(config),
            color: crate::cli::ColorChoice::Never,
        })
    }

    fn folder(root: &std::path::Path, versions: &[&str]) -> PathBuf {
        for version in versions {
            std::fs::create_dir_all(root.join(version)).unwrap();
        }
        root.to_path_buf()
    }

    #[test]
    fn args_without_a_version_are_valid() {
        use clap::Parser;

        #[derive(clap::Parser)]
        struct Wrapper {
            #[command(flatten)]
            args: Args,
        }

        let parsed = Wrapper::try_parse_from(["vmanager", "C:\\Tools\\Blender"]).unwrap();
        assert!(parsed.args.target.is_none());
        assert!(!parsed.args.clear);
    }

    #[test]
    fn version_and_clear_conflict() {
        use clap::Parser;

        #[derive(clap::Parser)]
        struct Wrapper {
            #[command(flatten)]
            args: Args,
        }

        assert!(
            Wrapper::try_parse_from(["vmanager", "C:\\Tools\\Blender", "4.1", "--clear"]).is_err()
        );
    }

    #[test]
    fn setting_and_then_showing_the_current_link() {
        let dir = tempfile::tempdir().unwrap();
        let tool = folder(dir.path(), &["4.1", "4.2"]);

        run(
            &Args {
                folder: tool.clone(),
                target: Some("4.2".into()),
                clear: false,
            },
            &ctx(dir.path()),
        )
        .unwrap();

        assert_eq!(link::current(&tool).unwrap().as_deref(), Some("4.2"));

        // Without a version it reports what is current.
        run(
            &Args {
                folder: tool.clone(),
                target: None,
                clear: false,
            },
            &ctx(dir.path()),
        )
        .unwrap();
    }

    #[test]
    fn clearing_removes_the_link() {
        let dir = tempfile::tempdir().unwrap();
        let tool = folder(dir.path(), &["4.1"]);

        run(
            &Args {
                folder: tool.clone(),
                target: Some("4.1".into()),
                clear: false,
            },
            &ctx(dir.path()),
        )
        .unwrap();

        run(
            &Args {
                folder: tool.clone(),
                target: None,
                clear: true,
            },
            &ctx(dir.path()),
        )
        .unwrap();

        assert_eq!(link::current(&tool).unwrap(), None);
    }
}
