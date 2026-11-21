use std::any::Any;
use std::panic::AssertUnwindSafe;
use std::path::Path;

use sevenz_rust2::{ArchiveEntry, ArchiveWriter, SourceReader, encoder_options::Lzma2Options};

use super::lazy::LazyFile;
use super::paths::{canonical_dir, normalized};
use super::walk::{measure, walk};
use super::{MAX_BLOCK_BYTES, MAX_LEVEL, MIN_LEVEL, MT_CHUNK_SIZE, Options, Summary};
use crate::error::{Error, Result};

/// Archive the directory `source` into `dest`, creating parent directories as needed.
pub fn create(source: &Path, dest: &Path, options: &Options) -> Result<Summary> {
    let source = canonical_dir(source)?;
    let dest = normalized(dest)?;

    if dest.exists() && !options.overwrite {
        return Err(Error::Archive(format!(
            "`{}` already exists; pass --force to overwrite it",
            dest.display()
        )));
    }

    // Writing into the folder being archived would race the walk against its own output.
    if dest.starts_with(&source) {
        return Err(Error::Archive(format!(
            "destination `{}` is inside the folder being archived; use --output to write it elsewhere",
            dest.display()
        )));
    }

    let (file_count, source_bytes) = measure(&source, options)?;
    if file_count == 0 {
        return Err(Error::Archive(format!(
            "`{}` contains no files to archive",
            source.display()
        )));
    }

    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent)?;
    }

    tracing::info!(
        source = %source.display(),
        dest = %dest.display(),
        files = file_count,
        level = options.level,
        "creating archive"
    );

    let written = catch_panics(&source, || {
        write_archive(&source, &dest, options, MAX_BLOCK_BYTES)
    });

    match written {
        Ok(()) => {}
        Err(err) => {
            // A half-written archive is worse than none: it looks usable.
            if let Err(cleanup) = std::fs::remove_file(&dest)
                && cleanup.kind() != std::io::ErrorKind::NotFound
            {
                tracing::warn!(path = %dest.display(), error = %cleanup, "could not remove partial archive");
            }
            return Err(err);
        }
    }

    let archive_bytes = std::fs::metadata(&dest)?.len();

    Ok(Summary {
        source,
        archive: dest,
        file_count,
        source_bytes,
        archive_bytes,
    })
}

/// Run the compressor, turning a panic inside it into an ordinary error so one folder fails, not the sweep.
pub(super) fn catch_panics<T>(source: &Path, compress: impl FnOnce() -> Result<T>) -> Result<T> {
    std::panic::catch_unwind(AssertUnwindSafe(compress)).unwrap_or_else(|payload| {
        Err(Error::Archive(format!(
            "compressing `{}` panicked: {}; the source folder was left alone",
            source.display(),
            panic_message(&*payload)
        )))
    })
}

/// The text a panic carried, for the payloads `panic!` actually produces.
fn panic_message(payload: &(dyn Any + Send)) -> &str {
    if let Some(text) = payload.downcast_ref::<&'static str>() {
        text
    } else if let Some(text) = payload.downcast_ref::<String>() {
        text
    } else {
        "no message"
    }
}

/// Compress the tree; split out so `create` can clean up after a failure.
pub(super) fn write_archive(
    source: &Path,
    dest: &Path,
    options: &Options,
    block_bytes: u64,
) -> Result<()> {
    // Names are relative to the parent so the folder name stays in the archive.
    let root = source.parent().unwrap_or(source);
    let files = walk(source, options)?;

    let mut writer = ArchiveWriter::create(dest).map_err(archive_error)?;
    writer.set_content_methods(vec![lzma2_options(options).into()]);

    let (mut entries, mut readers) = (Vec::new(), Vec::new());
    let mut pending = 0u64;

    for file in files {
        if file.path == dest {
            continue;
        }

        // The file that would pass the limit starts the next block; an oversized file gets its own.
        if !entries.is_empty() && pending + file.size > block_bytes {
            push_block(&mut writer, &mut entries, &mut readers)?;
            pending = 0;
        }

        let name = file
            .path
            .strip_prefix(root)
            .unwrap_or(&file.path)
            .to_string_lossy()
            .to_string();
        entries.push(ArchiveEntry::from_path(&file.path, name));
        readers.push(LazyFile::new(file.path).into());
        pending += file.size;
    }

    if !entries.is_empty() {
        push_block(&mut writer, &mut entries, &mut readers)?;
    }

    // `finish` flushes the 7z footer; a failure here means a truncated file.
    writer.finish()?;
    Ok(())
}

/// Compress one solid block, leaving the buffers empty for the next.
fn push_block<W: std::io::Write + std::io::Seek>(
    writer: &mut ArchiveWriter<W>,
    entries: &mut Vec<ArchiveEntry>,
    readers: &mut Vec<SourceReader<LazyFile>>,
) -> Result<()> {
    tracing::debug!(files = entries.len(), "compressing block");
    writer
        .push_archive_entries(std::mem::take(entries), std::mem::take(readers))
        .map_err(archive_error)?;
    Ok(())
}

fn lzma2_options(options: &Options) -> Lzma2Options {
    let level = options.level.clamp(MIN_LEVEL, MAX_LEVEL);
    if options.threads > 1 {
        Lzma2Options::from_level_mt(level, options.threads, MT_CHUNK_SIZE)
    } else {
        Lzma2Options::from_level(level)
    }
}

fn archive_error(err: sevenz_rust2::Error) -> Error {
    Error::Archive(err.to_string())
}
