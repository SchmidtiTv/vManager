use std::path::Path;

use sevenz_rust2::{ArchiveEntry, ArchiveWriter};

use super::create::{catch_panics, write_archive};
use super::*;
use crate::error::{Error, Result};

mod blocks;
mod create;
mod extract;

/// Build a small tree: `a.txt`, `sub/b.txt`, `.git/config`.
fn fixture() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("photos");
    std::fs::create_dir_all(root.join("sub")).unwrap();
    std::fs::create_dir_all(root.join(".git")).unwrap();
    std::fs::write(root.join("a.txt"), "hello").unwrap();
    std::fs::write(root.join("sub").join("b.txt"), "world!").unwrap();
    std::fs::write(root.join(".git").join("config"), "junk").unwrap();
    dir
}

#[test]
fn byte_sizes_are_human_readable() {
    assert_eq!(human_bytes(0), "0 B");
    assert_eq!(human_bytes(512), "512 B");
    assert_eq!(human_bytes(1024), "1.0 KiB");
    assert_eq!(human_bytes(1536), "1.5 KiB");
    assert_eq!(human_bytes(3 * 1024 * 1024), "3.0 MiB");
}
