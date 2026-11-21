//! Subcommand implementations, one module per subcommand.

pub mod completions;
pub mod folder;
pub mod hook;
pub mod list;
pub mod pin;
pub mod run;
pub mod schedule;
pub mod shim;
pub mod r#use;

use std::cell::OnceCell;
use std::path::{Path, PathBuf};

use crate::cli::GlobalArgs;
use crate::config::Config;
use crate::db::Database;
use crate::error::Result;

/// State shared by every subcommand; config is read lazily so `completions` works without it.
pub struct Context {
    globals: GlobalArgs,
    config: OnceCell<(Config, PathBuf)>,
}

impl Context {
    pub fn new(globals: GlobalArgs) -> Self {
        Self {
            globals,
            config: OnceCell::new(),
        }
    }

    pub fn globals(&self) -> &GlobalArgs {
        &self.globals
    }

    /// Whether `--quiet` suppressed informational output.
    pub fn is_quiet(&self) -> bool {
        self.globals.quiet
    }

    /// The loaded configuration, read from disk on first call.
    pub fn config(&self) -> Result<&Config> {
        self.load().map(|(config, _)| config)
    }

    /// The path the configuration was read from.
    pub fn config_path(&self) -> Result<&Path> {
        self.load().map(|(_, path)| path.as_path())
    }

    /// Returned by value: a held connection would keep a write lock alive.
    pub fn open_database(&self) -> Result<Database> {
        Database::open(&self.config()?.database_path()?)
    }

    fn load(&self) -> Result<&(Config, PathBuf)> {
        if let Some(loaded) = self.config.get() {
            return Ok(loaded);
        }

        let loaded = Config::load(self.globals.config.as_deref())?;
        Ok(self.config.get_or_init(|| loaded))
    }
}
