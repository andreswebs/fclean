use std::fs;
use std::path::{Path, PathBuf};
use std::str::FromStr;

use walkdir::WalkDir;

use crate::exclude::Excludes;
use crate::{BroadRoot, Error};

/// A directory name to remove, parsed from `NAME` or
/// `NAME:MARKER[,MARKER...]`. With markers, it matches only where a file with
/// one of the marker names sits beside the directory.
#[derive(Clone, Debug, PartialEq)]
pub struct Target {
    name: String,
    markers: Vec<String>,
}

impl FromStr for Target {
    type Err = Error;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let (name, markers) = match text.split_once(':') {
            Some((name, markers)) => (name, markers.split(',').collect()),
            None => (text, Vec::new()),
        };
        check_component(name, "directory name")?;
        for marker in &markers {
            check_component(marker, "marker name")?;
        }
        Ok(Target {
            name: name.to_owned(),
            markers: markers.into_iter().map(str::to_owned).collect(),
        })
    }
}

fn check_component(text: &str, what: &str) -> Result<(), Error> {
    let reason = if text.is_empty() {
        format!("a {what} is missing")
    } else if text == "." || text == ".." || text.contains('/') {
        format!("{what} '{text}' must be a single path component")
    } else {
        return Ok(());
    };
    Err(Error::InvalidTarget { reason })
}

impl Target {
    fn matches(&self, dir: &Path) -> bool {
        if dir
            .file_name()
            .is_none_or(|name| name != self.name.as_str())
        {
            return false;
        }
        self.markers.is_empty()
            || dir
                .parent()
                .is_some_and(|parent| self.has_marker_in(parent))
    }

    // Names are compared from the directory listing, not by probing a path,
    // so that a case-insensitive filesystem cannot loosen the match.
    fn has_marker_in(&self, parent: &Path) -> bool {
        let Ok(entries) = fs::read_dir(parent) else {
            return false;
        };
        entries.flatten().any(|entry| {
            self.markers
                .iter()
                .any(|marker| entry.file_name() == marker.as_str())
                && entry.path().is_file()
        })
    }
}

/// Combines repeated names into one target each. A name given both bare and
/// with markers is rejected: the two ask for different things.
pub(crate) fn merge_targets(targets: &[Target]) -> Result<Vec<Target>, Error> {
    let mut merged: Vec<Target> = Vec::new();
    for target in targets {
        match merged.iter_mut().find(|seen| seen.name == target.name) {
            None => merged.push(target.clone()),
            Some(seen) if seen.markers.is_empty() != target.markers.is_empty() => {
                return Err(Error::ConflictingTarget {
                    name: target.name.clone(),
                });
            }
            Some(seen) => seen.markers.extend(target.markers.iter().cloned()),
        }
    }
    Ok(merged)
}

/// Turns the roots as given into canonical directories, none inside another.
pub(crate) fn resolve_roots(
    roots: &[PathBuf],
    home: Option<&Path>,
    allow_broad_roots: bool,
) -> Result<Vec<PathBuf>, Error> {
    let home = home.and_then(|home| home.canonicalize().ok());
    let mut resolved = Vec::new();
    for root in roots {
        let unusable = |reason: String| Error::UnusableRoot {
            root: root.clone(),
            reason,
        };
        let canonical = root
            .canonicalize()
            .map_err(|err| unusable(err.to_string()))?;
        if !canonical.is_dir() {
            return Err(unusable("not a directory".to_owned()));
        }
        let broad = if canonical.parent().is_none() {
            Some(BroadRoot::Filesystem)
        } else if home.as_deref() == Some(canonical.as_path()) {
            Some(BroadRoot::Home)
        } else {
            None
        };
        if let Some(kind) = broad
            && !allow_broad_roots
        {
            return Err(Error::RefusedRoot {
                root: root.clone(),
                kind,
            });
        }
        resolved.push(canonical);
    }
    resolved.sort();
    resolved.dedup();
    let mut outermost: Vec<PathBuf> = Vec::new();
    for root in resolved {
        if !outermost.iter().any(|kept| root.starts_with(kept)) {
            outermost.push(root);
        }
    }
    Ok(outermost)
}

/// A directory the walk could not look inside.
#[derive(Debug)]
pub struct Unreadable {
    pub path: PathBuf,
    pub reason: String,
}

#[derive(Debug, Default)]
pub(crate) struct Selection {
    pub(crate) candidates: Vec<PathBuf>,
    pub(crate) unreadable: Vec<Unreadable>,
}

pub(crate) struct Walk<'a> {
    pub(crate) roots: &'a [PathBuf],
    pub(crate) targets: &'a [Target],
    pub(crate) excludes: &'a Excludes,
    pub(crate) cross_filesystems: bool,
}

impl Walk<'_> {
    /// Finds the directories to remove. A match or an excluded directory is
    /// not descended into; symbolic links are neither followed nor matched.
    /// `visited` is called with the running count of directories examined.
    pub(crate) fn select(&self, mut visited: impl FnMut(usize)) -> Selection {
        let mut selection = Selection::default();
        let mut examined = 0;
        for root in self.roots {
            let excluded = self.excludes.matcher(root);
            let mut walk = WalkDir::new(root)
                .follow_links(false)
                .same_file_system(!self.cross_filesystems)
                .sort_by_file_name()
                .into_iter();
            while let Some(entry) = walk.next() {
                let entry = match entry {
                    Ok(entry) => entry,
                    Err(err) => {
                        selection.unreadable.push(Unreadable {
                            path: err.path().unwrap_or(root).to_path_buf(),
                            reason: err
                                .io_error()
                                .map_or_else(|| err.to_string(), |io| io.to_string()),
                        });
                        continue;
                    }
                };
                if entry.depth() == 0 || !entry.file_type().is_dir() {
                    continue;
                }
                examined += 1;
                visited(examined);
                if excluded.excludes(entry.path()) {
                    walk.skip_current_dir();
                } else if self
                    .targets
                    .iter()
                    .any(|target| target.matches(entry.path()))
                {
                    walk.skip_current_dir();
                    selection.candidates.push(entry.into_path());
                }
            }
        }
        selection
    }
}
