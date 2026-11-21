use super::Database;
use crate::error::{Error, Result};

/// Ordered schema migrations. The index + 1 is the resulting `user_version`.
pub(super) const MIGRATIONS: &[&str] = &[
    // v1 - record of every archive written.
    r#"
    CREATE TABLE archives (
        id            INTEGER PRIMARY KEY,
        source_path   TEXT    NOT NULL,
        archive_path  TEXT    NOT NULL UNIQUE,
        file_count    INTEGER NOT NULL CHECK (file_count >= 0),
        source_bytes  INTEGER NOT NULL CHECK (source_bytes >= 0),
        archive_bytes INTEGER NOT NULL CHECK (archive_bytes >= 0),
        created_at    TEXT    NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
    );

    CREATE INDEX archives_created_at ON archives (created_at DESC);
    "#,
    // v2 - the registry of folders `vmanager run` sweeps, linked from archives.
    r#"
    CREATE TABLE folders (
        id       INTEGER PRIMARY KEY,
        path     TEXT    NOT NULL UNIQUE,
        keep     INTEGER          CHECK (keep IS NULL OR keep >= 1),
        added_at TEXT    NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
    );

    ALTER TABLE archives ADD COLUMN folder_id INTEGER
        REFERENCES folders (id) ON DELETE SET NULL;

    CREATE INDEX archives_folder_id ON archives (folder_id);
    "#,
    // v3 - hooks, keyed by folder path rather than `folder_id` so they work on unregistered folders.
    r#"
    CREATE TABLE hooks (
        id          INTEGER PRIMARY KEY,
        folder_path TEXT    NOT NULL,
        command     TEXT    NOT NULL,
        script_path TEXT    NOT NULL,
        added_at    TEXT    NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now')),
        UNIQUE (folder_path, command)
    );

    CREATE INDEX hooks_folder_path ON hooks (folder_path);
    "#,
    // v4 - every `.vmanagerversions` written by `vmanager pin`, read by `vmanager run` before archiving.
    r#"
    CREATE TABLE pin_files (
        id       INTEGER PRIMARY KEY,
        path     TEXT    NOT NULL UNIQUE,
        added_at TEXT    NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
    );
    "#,
    // v5 - hooks were removed; drop their table.
    "DROP TABLE hooks;",
];

impl Database {
    /// Apply every migration the database has not seen yet.
    pub(super) fn migrate(&mut self) -> Result<()> {
        let current = self.schema_version()? as usize;

        if current > MIGRATIONS.len() {
            return Err(Error::Database(format!(
                "database `{}` has schema version {current}, but this build only knows up to {}; \
                 upgrade vmanager",
                self.path.display(),
                MIGRATIONS.len()
            )));
        }

        for (index, migration) in MIGRATIONS.iter().enumerate().skip(current) {
            let version = index + 1;
            tracing::debug!(version, "applying migration");

            // Each migration is atomic with its version bump.
            let tx = self.conn.transaction()?;
            tx.execute_batch(migration)?;
            tx.pragma_update(None, "user_version", version as i64)?;
            tx.commit()?;
        }

        Ok(())
    }
}
