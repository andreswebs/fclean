use std::collections::HashSet;
use std::fs::{self, Metadata};
use std::path::Path;

/// Disk space held by a directory tree, as `du` counts it: allocated blocks,
/// with a hard-linked file counted once. Entries that cannot be read are left
/// out, so the figure is a lower bound.
pub(crate) fn disk_usage(dir: &Path) -> u64 {
    let mut total = fs::symlink_metadata(dir).map_or(0, |meta| allocated(&meta));
    let mut seen_links = HashSet::new();
    let mut pending = vec![dir.to_path_buf()];
    while let Some(dir) = pending.pop() {
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let Ok(meta) = entry.metadata() else {
                continue;
            };
            if meta.is_dir() {
                pending.push(entry.path());
            } else if !first_sighting(&meta, &mut seen_links) {
                continue;
            }
            total += allocated(&meta);
        }
    }
    total
}

#[cfg(unix)]
fn allocated(meta: &Metadata) -> u64 {
    use std::os::unix::fs::MetadataExt;
    meta.blocks() * 512
}

#[cfg(not(unix))]
fn allocated(meta: &Metadata) -> u64 {
    meta.len()
}

#[cfg(unix)]
fn first_sighting(meta: &Metadata, seen: &mut HashSet<(u64, u64)>) -> bool {
    use std::os::unix::fs::MetadataExt;
    meta.nlink() < 2 || seen.insert((meta.dev(), meta.ino()))
}

#[cfg(not(unix))]
fn first_sighting(_meta: &Metadata, _seen: &mut HashSet<(u64, u64)>) -> bool {
    true
}
