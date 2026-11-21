use std::path::{Path, PathBuf};

use super::Database;
use crate::error::Result;

impl Database {
    /// Remember a pin file so `vmanager run` protects what it pins; a known one is a no-op.
    pub fn add_pin_file(&self, path: &Path) -> Result<()> {
        self.conn.execute(
            "INSERT INTO pin_files (path) VALUES (?1) ON CONFLICT (path) DO NOTHING",
            [path.to_string_lossy()],
        )?;
        Ok(())
    }

    /// Forget a pin file, e.g. once its project directory is gone.
    pub fn remove_pin_file(&self, path: &Path) -> Result<()> {
        self.conn.execute(
            "DELETE FROM pin_files WHERE path = ?1",
            [path.to_string_lossy()],
        )?;
        Ok(())
    }

    /// Every remembered pin file, ordered by path.
    pub fn pin_files(&self) -> Result<Vec<PathBuf>> {
        let mut statement = self
            .conn
            .prepare("SELECT path FROM pin_files ORDER BY path")?;
        let rows = statement.query_map([], |row| row.get::<_, String>(0).map(PathBuf::from))?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }
}
