use std::fs;
use std::io;
use std::path::Path;

use ignore::gitignore::{Gitignore, GitignoreBuilder};

use crate::Error;

/// Patterns for directories to leave untouched, in gitignore syntax and
/// matched without regard to case.
#[derive(Clone, Debug, Default)]
pub struct Excludes {
    patterns: Vec<String>,
}

impl Excludes {
    pub fn add(&mut self, pattern: &str) -> Result<(), Error> {
        let invalid = |reason: String| Error::InvalidExclude {
            pattern: pattern.to_owned(),
            reason,
        };
        if pattern.starts_with('!') {
            return Err(invalid(
                "negation is not supported, an exclude can only protect".to_owned(),
            ));
        }
        builder(Path::new("/"))
            .add_line(None, pattern)
            .map_err(|err| invalid(err.to_string()))?;
        self.patterns.push(pattern.to_owned());
        Ok(())
    }

    /// Adds the patterns of an exclude file, one per line, and returns how
    /// many it held. Blank lines and lines starting with `#` are skipped. A
    /// missing file holds none.
    pub fn add_file(&mut self, file: &Path) -> Result<usize, Error> {
        let failure = |line: Option<usize>, reason: String| Error::ExcludeFile {
            file: file.to_path_buf(),
            line,
            reason,
        };
        let text = match fs::read_to_string(file) {
            Ok(text) => text,
            Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(0),
            Err(err) => return Err(failure(None, err.to_string())),
        };
        let mut added = 0;
        for (index, line) in text.lines().enumerate() {
            if line.trim().is_empty() || line.starts_with('#') {
                continue;
            }
            self.add(line)
                .map_err(|err| failure(Some(index + 1), err.to_string()))?;
            added += 1;
        }
        Ok(added)
    }

    /// Patterns containing a slash are anchored to `root`.
    pub(crate) fn matcher(&self, root: &Path) -> Matcher {
        let mut builder = builder(root);
        for pattern in &self.patterns {
            builder
                .add_line(None, pattern)
                .expect("patterns are validated when added");
        }
        Matcher(builder.build().expect("patterns are validated when added"))
    }
}

fn builder(root: &Path) -> GitignoreBuilder {
    let mut builder = GitignoreBuilder::new(root);
    builder
        .case_insensitive(true)
        .expect("case folding is always available");
    builder
}

pub(crate) struct Matcher(Gitignore);

impl Matcher {
    pub(crate) fn excludes(&self, dir: &Path) -> bool {
        self.0.matched(dir, true).is_ignore()
    }
}
