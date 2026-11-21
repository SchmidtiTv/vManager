//! Configuration layers, lowest to highest: defaults, TOML file, `VMANAGER_*` env vars, CLI flags.

#[cfg(test)]
mod tests;

use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::error::{Error, Result};

/// Qualifier/organization/application triple used to locate platform directories.
const APP_NAME: &str = "vmanager";

/// File name looked up inside the platform config directory.
const CONFIG_FILE: &str = "config.toml";

/// Database file name inside the data directory.
const DATABASE_FILE: &str = "vmanager.db";

/// How many versions of a tool stay unpacked when `keep_versions` is unset.
pub const DEFAULT_KEEP_VERSIONS: u32 = 2;

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    /// Directory for vManager's data; defaults to the platform data directory.
    pub data_dir: Option<PathBuf>,

    /// SQLite database file. Defaults to `vmanager.db` inside `data_dir`.
    pub database: Option<PathBuf>,

    /// Versions of each folder to keep unpacked; defaults to [`DEFAULT_KEEP_VERSIONS`].
    pub keep_versions: Option<u32>,

    /// LZMA2 level for `vmanager run`; defaults to [`crate::archive::DEFAULT_LEVEL`].
    pub compression_level: Option<u32>,

    /// Compression threads used by `vmanager run`. Defaults to 1.
    pub compression_threads: Option<u32>,
}

impl Config {
    /// The config file path; an explicit override wins over the platform directory.
    pub fn resolve_path(explicit: Option<&Path>) -> Result<PathBuf> {
        match explicit {
            Some(path) => Ok(path.to_path_buf()),
            None => Ok(Self::default_dir()?.join(CONFIG_FILE)),
        }
    }

    /// Load the config file, or defaults when missing; also returns the path read.
    pub fn load(explicit: Option<&Path>) -> Result<(Self, PathBuf)> {
        let path = Self::resolve_path(explicit)?;

        let raw = match std::fs::read_to_string(&path) {
            Ok(raw) => raw,
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
                tracing::debug!(path = %path.display(), "no config file, using defaults");
                return Ok((Self::default(), path));
            }
            Err(source) => {
                return Err(Error::ConfigRead {
                    path: path.clone(),
                    source,
                });
            }
        };

        let config = toml::from_str(&raw).map_err(|source| Error::ConfigParse {
            path: path.clone(),
            source,
        })?;

        tracing::debug!(path = %path.display(), "loaded config");
        Ok((config, path))
    }

    /// How many versions to keep unpacked; zero is rejected, not clamped, so a typo is not hidden.
    pub fn keep_versions(&self) -> Result<u32> {
        match self.keep_versions {
            Some(0) => Err(Error::Other(anyhow::anyhow!(
                "`keep_versions` must be at least 1"
            ))),
            Some(keep) => Ok(keep),
            None => Ok(DEFAULT_KEEP_VERSIONS),
        }
    }

    /// LZMA2 compression level for `vmanager run`.
    pub fn compression_level(&self) -> Result<u32> {
        match self.compression_level {
            Some(level) if level > crate::archive::MAX_LEVEL => Err(Error::Other(anyhow::anyhow!(
                "`compression_level` must be between {} and {}",
                crate::archive::MIN_LEVEL,
                crate::archive::MAX_LEVEL
            ))),
            Some(level) => Ok(level),
            None => Ok(crate::archive::DEFAULT_LEVEL),
        }
    }

    /// Compression threads for `vmanager run`.
    pub fn compression_threads(&self) -> Result<u32> {
        match self.compression_threads {
            Some(0) => Err(Error::Other(anyhow::anyhow!(
                "`compression_threads` must be at least 1"
            ))),
            Some(threads) => Ok(threads),
            None => Ok(1),
        }
    }

    /// The data directory, resolved against the platform default when unset.
    pub fn data_dir(&self) -> Result<PathBuf> {
        match &self.data_dir {
            Some(dir) => Ok(dir.clone()),
            None => Ok(directories::ProjectDirs::from("", "", APP_NAME)
                .ok_or(Error::NoConfigDir)?
                .data_dir()
                .to_path_buf()),
        }
    }

    /// The SQLite database path, resolved against `data_dir` when unset.
    pub fn database_path(&self) -> Result<PathBuf> {
        match &self.database {
            Some(path) => Ok(path.clone()),
            None => Ok(self.data_dir()?.join(DATABASE_FILE)),
        }
    }

    /// Platform config directory for this application.
    fn default_dir() -> Result<PathBuf> {
        Ok(directories::ProjectDirs::from("", "", APP_NAME)
            .ok_or(Error::NoConfigDir)?
            .config_dir()
            .to_path_buf())
    }
}
