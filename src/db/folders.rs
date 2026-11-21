use std::path::{Path, PathBuf};

use rusqlite::{OptionalExtension, params};

use super::Database;
use crate::error::{Error, Result};

/// One row of the `folders` table: a folder `vmanager run` watches.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FolderRecord {
    pub id: i64,
    /// The folder holding one tool's version subfolders.
    pub path: PathBuf,
    /// How many versions to keep unpacked, overriding the configured default.
    pub keep: Option<u32>,
    /// UTC, ISO-8601, written by SQLite.
    pub added_at: String,
}

impl Database {
    /// Register a folder; an already-known one has its `keep` updated, and the flag says which happened.
    pub fn add_folder(&self, path: &Path, keep: Option<u32>) -> Result<(i64, bool)> {
        let existing = self.folder_by_path(path)?;

        self.conn.execute(
            "INSERT INTO folders (path, keep) VALUES (?1, ?2)
             ON CONFLICT (path) DO UPDATE SET keep = excluded.keep",
            params![path.to_string_lossy(), keep],
        )?;

        match existing {
            Some(record) => Ok((record.id, false)),
            None => Ok((self.conn.last_insert_rowid(), true)),
        }
    }

    /// Every registered folder, in registration order.
    pub fn folders(&self) -> Result<Vec<FolderRecord>> {
        let mut statement = self
            .conn
            .prepare("SELECT id, path, keep, added_at FROM folders ORDER BY id")?;

        let rows = statement.query_map([], row_to_folder)?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    /// Look up a registered folder by path.
    pub fn folder_by_path(&self, path: &Path) -> Result<Option<FolderRecord>> {
        Ok(self
            .conn
            .query_row(
                "SELECT id, path, keep, added_at FROM folders WHERE path = ?1",
                [path.to_string_lossy()],
                row_to_folder,
            )
            .optional()?)
    }

    /// Unregister a folder; its archives keep their records but lose the back-reference.
    pub fn remove_folder(&self, path: &Path) -> Result<FolderRecord> {
        let record = self.folder_by_path(path)?.ok_or_else(|| Error::NotFound {
            kind: "registered folder",
            name: path.display().to_string(),
        })?;

        self.conn
            .execute("DELETE FROM folders WHERE id = ?1", [record.id])?;
        Ok(record)
    }
}

fn row_to_folder(row: &rusqlite::Row<'_>) -> rusqlite::Result<FolderRecord> {
    Ok(FolderRecord {
        id: row.get(0)?,
        path: PathBuf::from(row.get::<_, String>(1)?),
        keep: row.get::<_, Option<i64>>(2)?.map(|keep| keep as u32),
        added_at: row.get(3)?,
    })
}
