use super::*;
use crate::archive::Summary;
use crate::error::Error;

mod archives;
mod folders;
mod hooks;
mod migrations;
mod pins;

fn summary(archive: &str) -> Summary {
    Summary {
        source: PathBuf::from("/data/photos"),
        archive: PathBuf::from(archive),
        file_count: 3,
        source_bytes: 1024,
        archive_bytes: 256,
    }
}

/// Register a folder and record one archive against it.
fn folder_with_archive(db: &Database, path: &str, archive: &str) -> i64 {
    let (id, _) = db.add_folder(Path::new(path), None).unwrap();
    db.record_archive(&summary(archive), Some(id)).unwrap();
    id
}
