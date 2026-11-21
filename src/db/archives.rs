use std::path::{Path, PathBuf};

use rusqlite::{OptionalExtension, params};

use super::Database;
use crate::archive::Summary;
use crate::error::Result;

/// What the `archives` table remembers about one `.7z`: the pre-compression size and file count.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArchiveRecord {
    /// The folder that was compressed.
    pub source_path: PathBuf,
    /// Files stored in the archive.
    pub file_count: u64,
    /// Size of those files before compression.
    pub source_bytes: u64,
    /// Size of the archive when it was written.
    pub archive_bytes: u64,
    /// UTC, ISO-8601 (`2026-08-04T11:30:00Z`), written by SQLite.
    pub created_at: String,
}

impl Database {
    /// Record a finished archive, attributing it to a registered folder.
    pub fn record_archive(&self, summary: &Summary, folder_id: Option<i64>) -> Result<i64> {
        self.conn.execute(
            "INSERT INTO archives (source_path, archive_path, file_count, source_bytes, archive_bytes, folder_id)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT (archive_path) DO UPDATE SET
                 source_path   = excluded.source_path,
                 file_count    = excluded.file_count,
                 source_bytes  = excluded.source_bytes,
                 archive_bytes = excluded.archive_bytes,
                 folder_id     = excluded.folder_id,
                 created_at    = strftime('%Y-%m-%dT%H:%M:%SZ', 'now')",
            params![
                summary.source.to_string_lossy(),
                summary.archive.to_string_lossy(),
                                // SQLite integers are signed; CHECK constraints keep these non-negative.
                summary.file_count as i64,
                summary.source_bytes as i64,
                summary.archive_bytes as i64,
                folder_id,
            ],
        )?;

        Ok(self.conn.last_insert_rowid())
    }

    /// Point the record of the archive at `from` to its new path `to`; no record is fine.
    pub fn rename_archive(&self, from: &Path, to: &Path) -> Result<()> {
        self.conn.execute(
            "UPDATE archives SET archive_path = ?2 WHERE archive_path = ?1",
            params![from.to_string_lossy(), to.to_string_lossy()],
        )?;
        Ok(())
    }

    /// What is known about the archive at `path`; `None` for an archive this database never wrote.
    pub fn archive_at(&self, path: &Path) -> Result<Option<ArchiveRecord>> {
        Ok(self
            .conn
            .query_row(
                "SELECT source_path, file_count, source_bytes, archive_bytes, created_at
                   FROM archives WHERE archive_path = ?1",
                [path.to_string_lossy()],
                |row| {
                    Ok(ArchiveRecord {
                        source_path: PathBuf::from(row.get::<_, String>(0)?),
                        file_count: row.get::<_, i64>(1)? as u64,
                        source_bytes: row.get::<_, i64>(2)? as u64,
                        archive_bytes: row.get::<_, i64>(3)? as u64,
                        created_at: row.get(4)?,
                    })
                },
            )
            .optional()?)
    }

    /// How many archives were created from a registered folder.
    pub fn archive_count_for_folder(&self, folder_id: i64) -> Result<u64> {
        Ok(self.conn.query_row(
            "SELECT COUNT(*) FROM archives WHERE folder_id = ?1",
            [folder_id],
            |row| row.get::<_, i64>(0),
        )? as u64)
    }
}
