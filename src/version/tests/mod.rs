use super::sort::sort;
use super::*;
use crate::error::Error;

mod list;
mod number;
mod sort;

fn folder(name: &str, modified_secs: u64) -> VersionFolder {
    VersionFolder {
        path: PathBuf::from("/tools").join(name),
        name: name.to_string(),
        version: Version::parse(name),
        modified: SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(modified_secs),
    }
}

fn names(listing: &Listing) -> Vec<&str> {
    listing
        .versions
        .iter()
        .map(|entry| entry.name.as_str())
        .collect()
}
