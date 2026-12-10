use std::fmt;
use std::path::PathBuf;

/// A request that cannot be carried out as given.
#[derive(Debug)]
pub enum Error {
    InvalidTarget {
        reason: String,
    },
    /// The same name was given both bare and with markers.
    ConflictingTarget {
        name: String,
    },
    UnusableRoot {
        root: PathBuf,
        reason: String,
    },
    /// A root so broad that it needs explicit permission.
    RefusedRoot {
        root: PathBuf,
        kind: BroadRoot,
    },
    InvalidExclude {
        pattern: String,
        reason: String,
    },
    /// `line` is absent when the file itself could not be read.
    ExcludeFile {
        file: PathBuf,
        line: Option<usize>,
        reason: String,
    },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BroadRoot {
    Filesystem,
    Home,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::InvalidTarget { reason } => {
                write!(f, "{reason}; expected NAME or NAME:MARKER[,MARKER...]")
            }
            Error::ConflictingTarget { name } => {
                write!(f, "target '{name}' is given both with and without markers")
            }
            Error::UnusableRoot { root, reason } => {
                write!(f, "cannot use root {}: {reason}", root.display())
            }
            Error::RefusedRoot { kind, .. } => {
                let what = match kind {
                    BroadRoot::Filesystem => "the filesystem root",
                    BroadRoot::Home => "the home directory",
                };
                write!(f, "refusing to use {what} as a root")
            }
            Error::InvalidExclude { pattern, reason } => {
                write!(f, "invalid exclude '{pattern}': {reason}")
            }
            Error::ExcludeFile {
                file,
                line: Some(line),
                reason,
            } => write!(f, "{}:{line}: {reason}", file.display()),
            Error::ExcludeFile {
                file,
                line: None,
                reason,
            } => write!(f, "cannot read exclude file {}: {reason}", file.display()),
        }
    }
}

impl std::error::Error for Error {}
