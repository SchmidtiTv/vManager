use std::cmp::Ordering;
use std::path::PathBuf;

use super::{Listing, OrderKey, RESERVED_NAMES, VersionFolder};

/// Split candidates into versions and ignored folders, oldest first; kept separate from [`list`] for testing.
pub(super) fn sort(candidates: Vec<VersionFolder>) -> Listing {
    // Reserved names are excluded before the numbered/unnumbered decision.
    let (candidates, reserved): (Vec<_>, Vec<_>) = candidates
        .into_iter()
        .partition(|entry| !RESERVED_NAMES.contains(&entry.name.as_str()));

    let numbered = candidates.iter().any(|entry| entry.version.is_some());

    if !numbered {
        // Nothing is numbered: modification time decides.
        let mut candidates = candidates;
        candidates.sort_by(|a, b| {
            a.modified
                .cmp(&b.modified)
                .then_with(|| a.name.cmp(&b.name))
        });
        return Listing {
            versions: candidates,
            ignored: reserved.into_iter().map(|entry| entry.path).collect(),
            order: OrderKey::Modified,
        };
    }

    let (mut versions, ignored): (Vec<_>, Vec<_>) = candidates
        .into_iter()
        .partition(|entry| entry.version.is_some());

    versions.sort_by(compare);

    let mut ignored: Vec<PathBuf> = ignored.into_iter().map(|entry| entry.path).collect();
    ignored.extend(reserved.into_iter().map(|entry| entry.path));
    ignored.sort();

    Listing {
        versions,
        ignored,
        order: OrderKey::Version,
    }
}

/// Order two numbered folders oldest first, breaking ties by name for determinism.
fn compare(a: &VersionFolder, b: &VersionFolder) -> Ordering {
    match (&a.version, &b.version) {
        (Some(left), Some(right)) => left.cmp(right).then_with(|| a.name.cmp(&b.name)),
        // Unreachable in practice; the name fallback keeps the ordering total.
        _ => a.name.cmp(&b.name),
    }
}
