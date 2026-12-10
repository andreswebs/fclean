use std::cmp::Reverse;
use std::fs;
use std::io;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use rayon::prelude::*;

use crate::Error;
use crate::exclude::Excludes;
use crate::measure::disk_usage;
use crate::select::{self, Target, Unreadable, Walk};

/// What to look for and where.
#[derive(Clone, Debug, Default)]
pub struct Options {
    pub roots: Vec<PathBuf>,
    pub targets: Vec<Target>,
    pub excludes: Excludes,
    /// The user's home directory, which is refused as a root unless
    /// `allow_broad_roots` is set.
    pub home: Option<PathBuf>,
    /// Accept the filesystem root or the home directory as a root.
    pub allow_broad_roots: bool,
    /// Descend into other filesystems mounted under a root.
    pub cross_filesystems: bool,
    /// Measure the disk usage of each candidate.
    pub measure: bool,
}

#[derive(Clone, Copy, Debug)]
pub enum Progress {
    Scanning { directories: usize },
    Measuring { done: usize, total: usize },
}

/// A directory that matched. `size` is its disk usage in bytes, present when
/// the plan was asked to measure.
#[derive(Clone, Debug)]
pub struct Candidate {
    pub path: PathBuf,
    pub size: Option<u64>,
}

/// The directories a run would remove. Building a plan deletes nothing.
#[derive(Debug)]
pub struct Plan {
    /// Largest first when measured, otherwise in path order.
    pub candidates: Vec<Candidate>,
    /// Directories that could not be searched, so the plan may be incomplete.
    pub unreadable: Vec<Unreadable>,
}

impl Plan {
    /// `progress` may be called from several threads while measuring.
    pub fn new(options: &Options, progress: impl Fn(Progress) + Sync) -> Result<Plan, Error> {
        let targets = select::merge_targets(&options.targets)?;
        let roots = select::resolve_roots(
            &options.roots,
            options.home.as_deref(),
            options.allow_broad_roots,
        )?;
        let selection = Walk {
            roots: &roots,
            targets: &targets,
            excludes: &options.excludes,
            cross_filesystems: options.cross_filesystems,
        }
        .select(|directories| progress(Progress::Scanning { directories }));

        let mut candidates: Vec<Candidate> = if options.measure {
            let total = selection.candidates.len();
            let done = AtomicUsize::new(0);
            selection
                .candidates
                .into_par_iter()
                .map(|path| {
                    let size = Some(disk_usage(&path));
                    let done = done.fetch_add(1, Ordering::Relaxed) + 1;
                    progress(Progress::Measuring { done, total });
                    Candidate { path, size }
                })
                .collect()
        } else {
            selection
                .candidates
                .into_iter()
                .map(|path| Candidate { path, size: None })
                .collect()
        };
        candidates.sort_by(|a, b| (Reverse(a.size), &a.path).cmp(&(Reverse(b.size), &b.path)));

        Ok(Plan {
            candidates,
            unreadable: selection.unreadable,
        })
    }

    /// Deletes every candidate in order, handing each outcome to `outcome` as
    /// it happens. A failure does not stop the rest; a directory that failed
    /// may have been partly emptied.
    pub fn apply(&self, mut outcome: impl FnMut(&Candidate, io::Result<()>)) {
        for candidate in &self.candidates {
            outcome(candidate, fs::remove_dir_all(&candidate.path));
        }
    }
}
