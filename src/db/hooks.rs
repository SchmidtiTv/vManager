use std::path::{Path, PathBuf};

use rusqlite::{OptionalExtension, params};

use super::Database;
use crate::error::{Error, Result};

/// One row of the `hooks` table: a pre-hook for a `(folder, command)` pair.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HookRecord {
    /// The folder the hook applies to, canonicalized like a registered folder's path.
    pub folder_path: PathBuf,
    /// The shim command name the hook runs ahead of, e.g. `node`.
    pub command: String,
    /// The hook script to run before the real executable.
    pub script_path: PathBuf,
    /// UTC, ISO-8601, written by SQLite.
    pub added_at: String,
}

impl Database {
    /// Configure the pre-hook for a `(folder, command)` pair, replacing any existing one.
    pub fn set_hook(&self, folder: &Path, command: &str, script: &Path) -> Result<()> {
        self.conn.execute(
            "INSERT INTO hooks (folder_path, command, script_path) VALUES (?1, ?2, ?3)
             ON CONFLICT (folder_path, command) DO UPDATE SET
                 script_path = excluded.script_path,
                 added_at    = strftime('%Y-%m-%dT%H:%M:%SZ', 'now')",
            params![folder.to_string_lossy(), command, script.to_string_lossy(),],
        )?;
        Ok(())
    }

    /// Remove the hook configured for a `(folder, command)` pair.
    pub fn remove_hook(&self, folder: &Path, command: &str) -> Result<HookRecord> {
        let record = self.hook(folder, command)?.ok_or_else(|| Error::NotFound {
            kind: "hook",
            name: format!("{command} on {}", folder.display()),
        })?;

        self.conn.execute(
            "DELETE FROM hooks WHERE folder_path = ?1 AND command = ?2",
            params![folder.to_string_lossy(), command],
        )?;
        Ok(record)
    }

    /// The hook configured for one `(folder, command)` pair, if any.
    pub fn hook(&self, folder: &Path, command: &str) -> Result<Option<HookRecord>> {
        Ok(self
            .conn
            .query_row(
                "SELECT folder_path, command, script_path, added_at
                   FROM hooks WHERE folder_path = ?1 AND command = ?2",
                params![folder.to_string_lossy(), command],
                row_to_hook,
            )
            .optional()?)
    }

    /// Every hook configured for one folder, ordered by command name.
    pub fn hooks_for_folder(&self, folder: &Path) -> Result<Vec<HookRecord>> {
        let mut statement = self.conn.prepare(
            "SELECT folder_path, command, script_path, added_at
               FROM hooks WHERE folder_path = ?1 ORDER BY command",
        )?;
        let rows = statement.query_map([folder.to_string_lossy()], row_to_hook)?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    /// Every configured hook, ordered by folder then command.
    pub fn hooks(&self) -> Result<Vec<HookRecord>> {
        let mut statement = self.conn.prepare(
            "SELECT folder_path, command, script_path, added_at
               FROM hooks ORDER BY folder_path, command",
        )?;
        let rows = statement.query_map([], row_to_hook)?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }
}

fn row_to_hook(row: &rusqlite::Row<'_>) -> rusqlite::Result<HookRecord> {
    Ok(HookRecord {
        folder_path: PathBuf::from(row.get::<_, String>(0)?),
        command: row.get(1)?,
        script_path: PathBuf::from(row.get::<_, String>(2)?),
        added_at: row.get(3)?,
    })
}
