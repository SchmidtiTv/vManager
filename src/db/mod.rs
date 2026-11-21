//! SQLite storage; migrations are additive: append to [`MIGRATIONS`], never edit a shipped entry.

mod archives;
mod folders;
mod hooks;
mod migrations;
mod pins;

#[cfg(test)]
mod tests;

pub use archives::ArchiveRecord;
pub use folders::FolderRecord;
pub use hooks::HookRecord;

use std::path::{Path, PathBuf};
use std::time::Duration;

use rusqlite::Connection;

use crate::error::Result;
use migrations::MIGRATIONS;

/// How long to wait for another process to release a write lock.
const BUSY_TIMEOUT: Duration = Duration::from_secs(5);

/// An open connection to the vManager database.
#[derive(Debug)]
pub struct Database {
    conn: Connection,
    path: PathBuf,
}

impl Database {
    /// Open (creating if needed) the database at `path` and migrate it.
    pub fn open(path: &Path) -> Result<Self> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        let conn = Connection::open(path)?;
        let mut db = Self {
            conn,
            path: path.to_path_buf(),
        };
        db.configure()?;
        db.migrate()?;

        tracing::debug!(path = %path.display(), version = db.schema_version()?, "database ready");
        Ok(db)
    }

    /// A private in-memory database. Used by tests.
    pub fn open_in_memory() -> Result<Self> {
        let mut db = Self {
            conn: Connection::open_in_memory()?,
            path: PathBuf::from(":memory:"),
        };
        db.configure()?;
        db.migrate()?;
        Ok(db)
    }

    /// Path this database was opened from.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// The schema version currently applied.
    pub fn schema_version(&self) -> Result<u32> {
        Ok(self
            .conn
            .pragma_query_value(None, "user_version", |row| row.get(0))?)
    }

    /// The newest schema version this build knows how to produce.
    pub fn target_version() -> u32 {
        MIGRATIONS.len() as u32
    }

    /// Connection-level settings applied on every open.
    fn configure(&mut self) -> Result<()> {
        self.conn.busy_timeout(BUSY_TIMEOUT)?;
        self.conn
            .execute_batch("PRAGMA foreign_keys = ON; PRAGMA synchronous = NORMAL;")?;

        // WAL keeps readers from blocking the writer; in-memory databases report "memory".
        let _mode: String = self
            .conn
            .query_row("PRAGMA journal_mode = WAL", [], |row| row.get(0))?;
        Ok(())
    }
}
