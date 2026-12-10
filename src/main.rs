mod cli;
mod report;
mod size;

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::error::ErrorKind;
use clap::{CommandFactory, Parser};

use fclean::{Error, Excludes, Options, Plan, Progress};
use report::Report;
use size::human;

const EXIT_FAILURE: u8 = 1;
const EXIT_USAGE: u8 = 2;
const SCAN_PROGRESS_INTERVAL: usize = 512;

fn plural(count: usize, noun: &str) -> String {
    match (count, noun.strip_suffix('y')) {
        (1, _) => format!("1 {noun}"),
        (_, Some(stem)) => format!("{count} {stem}ies"),
        (_, None) => format!("{count} {noun}s"),
    }
}

/// Where the standing exclude file lives, following the XDG base directory
/// convention.
fn standing_exclude_file(home: Option<&Path>) -> Option<PathBuf> {
    let config = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|dir| dir.is_absolute())
        .or_else(|| home.map(|home| home.join(".config")))?;
    Some(config.join("fclean").join("exclude"))
}

fn excludes(cli: &cli::Cli, home: Option<&Path>, report: &Report) -> Result<Excludes, Error> {
    let mut excludes = Excludes::default();
    for pattern in &cli.excludes {
        excludes.add(pattern)?;
    }
    if !cli.no_exclude_file
        && let Some(file) = standing_exclude_file(home)
    {
        let count = excludes.add_file(&file)?;
        if count > 0 {
            report.note(&format!(
                "{} from {}",
                plural(count, "exclude pattern"),
                file.display()
            ));
        }
    }
    Ok(excludes)
}

fn show_progress(report: &Report, progress: Progress) {
    match progress {
        Progress::Scanning { directories } if directories % SCAN_PROGRESS_INTERVAL == 0 => {
            report.progress(&format!("scanning, {directories} directories"));
        }
        Progress::Scanning { .. } => {}
        Progress::Measuring { done, total } => {
            report.progress(&format!("measuring {done}/{total}"));
        }
    }
}

fn run(cli: cli::Cli, report: &Report) -> Result<ExitCode, Error> {
    let home = std::env::home_dir();
    let options = Options {
        roots: if cli.roots.is_empty() {
            vec![PathBuf::from(".")]
        } else {
            cli.roots.clone()
        },
        targets: cli.targets.clone(),
        excludes: excludes(&cli, home.as_deref(), report)?,
        home,
        allow_broad_roots: cli.force,
        cross_filesystems: cli.cross_filesystems,
        measure: !cli.no_size,
    };
    let plan = Plan::new(&options, |progress| show_progress(report, progress))?;
    report.clear_progress();
    for unreadable in &plan.unreadable {
        report.error(&format!(
            "cannot read {}: {}",
            unreadable.path.display(),
            unreadable.reason
        ));
    }

    let mut stdout = std::io::stdout().lock();
    let mut listed = 0;
    let mut failed = 0;
    let mut bytes = 0;
    let mut list = |candidate: &fclean::Candidate| {
        listed += 1;
        bytes += candidate.size.unwrap_or(0);
        // A closed pipe must not stop deletions already asked for.
        let _ = match candidate.size {
            Some(size) => writeln!(stdout, "{}\t{}", human(size), candidate.path.display()),
            None => writeln!(stdout, "{}", candidate.path.display()),
        };
    };
    if cli.apply {
        plan.apply(|candidate, result| match result {
            Ok(()) => list(candidate),
            Err(err) => {
                failed += 1;
                report.error(&format!(
                    "cannot delete {}: {err}",
                    candidate.path.display()
                ));
            }
        });
    } else {
        plan.candidates.iter().for_each(&mut list);
    }
    let _ = stdout.flush();

    let directories = plural(listed, "directory");
    let mut summary = match (plan.candidates.is_empty(), cli.apply, cli.no_size) {
        (true, _, _) => "nothing to delete".to_owned(),
        (_, false, false) => format!("{directories}, {} would be freed", human(bytes)),
        (_, false, true) => format!("{directories} would be deleted"),
        (_, true, false) => format!("{directories} deleted, {} freed", human(bytes)),
        (_, true, true) => format!("{directories} deleted"),
    };
    if failed > 0 {
        summary.push_str(&format!(", {failed} failed"));
    }
    if !plan.unreadable.is_empty() {
        summary.push_str(&format!(", {} unreadable", plan.unreadable.len()));
    }
    report.summary(&summary);
    if !cli.apply && !plan.candidates.is_empty() {
        report.note("dry run, re-run with --apply to delete");
    }

    Ok(if failed > 0 || !plan.unreadable.is_empty() {
        ExitCode::from(EXIT_FAILURE)
    } else {
        ExitCode::SUCCESS
    })
}

fn main() -> ExitCode {
    let cli = cli::Cli::parse();
    let report = Report::new();
    match run(cli, &report) {
        Ok(code) => code,
        // Reported the way clap reports a bad argument, since that is what it is.
        Err(error @ Error::ConflictingTarget { .. }) => cli::Cli::command()
            .error(ErrorKind::ValueValidation, error)
            .exit(),
        Err(error) => {
            report.error(&error.to_string());
            if let Error::RefusedRoot { .. } = error {
                report.hint("pass a narrower --root, or --force to proceed");
            }
            ExitCode::from(EXIT_USAGE)
        }
    }
}
