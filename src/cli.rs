use std::path::PathBuf;

use clap::Parser;

use fclean::Target;

const EXAMPLES: &str = "\
Examples:
  List every node_modules under the current directory, largest first:
    fclean node_modules

  Delete them:
    fclean node_modules --apply

  Several kinds under one tree, keeping one project:
    fclean -r ~/programs -e legacy .terraform node_modules .venv

  Only build output, a target directory beside a Cargo or Maven manifest:
    fclean -r ~/programs target:Cargo.toml,pom.xml

Files:
  $XDG_CONFIG_HOME/fclean/exclude (default ~/.config/fclean/exclude)
    Exclude patterns applied to every run, one per line. Lines starting
    with # are comments.

Exit status:
  0  completed, including a dry run and a run that found nothing
  1  a directory could not be read or deleted
  2  usage error";

/// Find directories by name and delete them to reclaim disk space.
///
/// Dry run by default: nothing is deleted without --apply.
#[derive(Debug, Parser)]
#[command(version, after_help = EXAMPLES, after_long_help = EXAMPLES)]
pub struct Cli {
    /// Directory name to remove, as NAME or NAME:MARKER[,MARKER...]
    ///
    /// With markers, a directory matches only if a file with one of the
    /// marker names is beside it. Names are exact and case-sensitive.
    #[arg(required = true, value_name = "TARGET")]
    pub targets: Vec<Target>,

    /// Tree to search; repeatable [default: .]
    #[arg(short, long = "root", value_name = "DIR")]
    pub roots: Vec<PathBuf>,

    /// Leave matching directories untouched; repeatable
    ///
    /// Gitignore syntax, matched without regard to case. A pattern without a
    /// slash matches a directory name at any depth; one with a slash is
    /// anchored to the root.
    #[arg(short, long = "exclude", value_name = "PATTERN")]
    pub excludes: Vec<String>,

    /// Ignore the standing exclude file
    #[arg(long)]
    pub no_exclude_file: bool,

    /// Delete the directories listed
    #[arg(long)]
    pub apply: bool,

    /// Do not measure the directories
    #[arg(long)]
    pub no_size: bool,

    /// Descend into other filesystems mounted under a root
    #[arg(long)]
    pub cross_filesystems: bool,

    /// Allow / or the home directory as a root
    #[arg(long)]
    pub force: bool,
}
