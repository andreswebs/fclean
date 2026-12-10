use std::fs;
use std::path::{Path, PathBuf};

use assert_cmd::Command;
use assert_cmd::cargo::cargo_bin_cmd;
use predicates::prelude::*;
use tempfile::TempDir;

/// An isolated home, config directory and working tree, so a run never sees
/// the real user's exclude file or home directory.
struct Sandbox {
    _tmp: TempDir,
    base: PathBuf,
}

impl Sandbox {
    fn new() -> Self {
        let tmp = TempDir::new().unwrap();
        let base = tmp.path().canonicalize().unwrap();
        for dir in ["home", "config", "work"] {
            fs::create_dir(base.join(dir)).unwrap();
        }
        Sandbox { _tmp: tmp, base }
    }

    fn home(&self) -> PathBuf {
        self.base.join("home")
    }

    fn config(&self) -> PathBuf {
        self.base.join("config")
    }

    fn work(&self) -> PathBuf {
        self.base.join("work")
    }

    fn dir(&self, relative: &str) -> PathBuf {
        let dir = self.work().join(relative);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn file(&self, relative: &str, contents: &[u8]) -> PathBuf {
        let file = self.work().join(relative);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(&file, contents).unwrap();
        file
    }

    fn fclean(&self) -> Command {
        let mut cmd = cargo_bin_cmd!("fclean");
        cmd.current_dir(self.work())
            .env("HOME", self.home())
            .env("XDG_CONFIG_HOME", self.config())
            .env_remove("NO_COLOR");
        cmd
    }
}

fn lines(paths: &[&Path]) -> String {
    paths
        .iter()
        .map(|path| format!("{}\n", path.display()))
        .collect()
}

#[test]
fn dry_run_lists_a_matching_directory_and_leaves_it_in_place() {
    let sandbox = Sandbox::new();
    let node_modules = sandbox.dir("app/node_modules");
    sandbox.dir("app/src");

    sandbox
        .fclean()
        .args(["--no-size", "node_modules"])
        .assert()
        .success()
        .stdout(lines(&[&node_modules]));

    assert!(node_modules.is_dir());
}

#[test]
fn apply_deletes_the_directory_and_prints_it() {
    let sandbox = Sandbox::new();
    let node_modules = sandbox.dir("app/node_modules");
    sandbox.file("app/node_modules/pkg/index.js", b"x");
    let src = sandbox.dir("app/src");

    sandbox
        .fclean()
        .args(["--no-size", "--apply", "node_modules"])
        .assert()
        .success()
        .stdout(lines(&[&node_modules]));

    assert!(!node_modules.exists());
    assert!(src.is_dir());
}

#[test]
fn a_match_nested_inside_another_is_covered_by_the_outermost() {
    let sandbox = Sandbox::new();
    let outer = sandbox.dir("app/node_modules");
    sandbox.dir("app/node_modules/dep/node_modules");

    sandbox
        .fclean()
        .args(["--no-size", "node_modules"])
        .assert()
        .success()
        .stdout(lines(&[&outer]));
}

#[test]
fn several_targets_are_listed_in_path_order() {
    let sandbox = Sandbox::new();
    let venv = sandbox.dir("b/.venv");
    let node_modules = sandbox.dir("a/node_modules");
    let terraform = sandbox.dir("c/.terraform");

    sandbox
        .fclean()
        .args(["--no-size", ".venv", ".terraform", "node_modules"])
        .assert()
        .success()
        .stdout(lines(&[&node_modules, &venv, &terraform]));
}

#[test]
fn a_guarded_target_matches_only_beside_one_of_its_marker_files() {
    let sandbox = Sandbox::new();
    let cargo = sandbox.dir("rust/target");
    sandbox.file("rust/Cargo.toml", b"");
    let maven = sandbox.dir("java/target");
    sandbox.file("java/pom.xml", b"");
    sandbox.dir("docs/target");
    sandbox.dir("odd/target");
    sandbox.dir("odd/Cargo.toml");

    sandbox
        .fclean()
        .args(["--no-size", "target:Cargo.toml,pom.xml"])
        .assert()
        .success()
        .stdout(lines(&[&maven, &cargo]));
}

#[test]
fn names_and_markers_are_case_sensitive() {
    let sandbox = Sandbox::new();
    sandbox.dir("rust/target");
    sandbox.file("rust/Cargo.toml", b"");

    for target in ["Target", "target:cargo.toml"] {
        sandbox
            .fclean()
            .args(["--no-size", target])
            .assert()
            .success()
            .stdout("");
    }
}

#[test]
fn the_same_guarded_name_twice_merges_the_markers() {
    let sandbox = Sandbox::new();
    let cargo = sandbox.dir("rust/target");
    sandbox.file("rust/Cargo.toml", b"");
    let maven = sandbox.dir("java/target");
    sandbox.file("java/pom.xml", b"");

    sandbox
        .fclean()
        .args(["--no-size", "target:Cargo.toml", "target:pom.xml"])
        .assert()
        .success()
        .stdout(lines(&[&maven, &cargo]));
}

#[test]
fn malformed_targets_are_usage_errors() {
    let sandbox = Sandbox::new();
    let cases: [&[&str]; 8] = [
        &[],
        &[""],
        &["target:"],
        &["target:a,,b"],
        &["a/b"],
        &[".."],
        &["target:../Cargo.toml"],
        &["target", "target:Cargo.toml"],
    ];
    for targets in cases {
        sandbox
            .fclean()
            .args(targets)
            .assert()
            .code(2)
            .stdout("")
            .stderr(predicate::str::contains("error:"));
    }
}

#[test]
fn a_malformed_target_error_says_what_is_accepted() {
    Sandbox::new()
        .fclean()
        .arg("target:")
        .assert()
        .code(2)
        .stderr(predicate::str::contains("a marker name is missing"))
        .stderr(predicate::str::contains("NAME:MARKER[,MARKER...]"));
}

#[test]
fn roots_replace_the_current_directory_and_can_repeat() {
    let sandbox = Sandbox::new();
    sandbox.dir("elsewhere/node_modules");
    let one = sandbox.dir("one/node_modules");
    let two = sandbox.dir("two/node_modules");

    sandbox
        .fclean()
        .args(["--no-size", "--root", "one", "-r", "two", "node_modules"])
        .assert()
        .success()
        .stdout(lines(&[&one, &two]));
}

#[test]
fn a_root_inside_another_root_is_not_searched_twice() {
    let sandbox = Sandbox::new();
    let node_modules = sandbox.dir("one/app/node_modules");

    sandbox
        .fclean()
        .args(["--no-size", "-r", "one/app", "-r", "one", "node_modules"])
        .assert()
        .success()
        .stdout(lines(&[&node_modules]));
}

#[test]
fn a_root_that_is_not_a_directory_is_a_usage_error() {
    let sandbox = Sandbox::new();
    sandbox.file("plain", b"");

    for root in ["missing", "plain"] {
        sandbox
            .fclean()
            .args(["--root", root, "node_modules"])
            .assert()
            .code(2)
            .stdout("")
            .stderr(predicate::str::contains(root));
    }
}

#[test]
fn the_home_directory_is_refused_as_a_root_without_force() {
    let sandbox = Sandbox::new();
    let node_modules = sandbox.home().join("node_modules");
    fs::create_dir(&node_modules).unwrap();

    sandbox
        .fclean()
        .current_dir(sandbox.home())
        .args(["--no-size", "node_modules"])
        .assert()
        .code(2)
        .stdout("")
        .stderr(predicate::str::contains("home directory"))
        .stderr(predicate::str::contains("--force"));

    sandbox
        .fclean()
        .args(["--no-size", "--force", "--root"])
        .arg(sandbox.home())
        .arg("node_modules")
        .assert()
        .success()
        .stdout(lines(&[&node_modules]));
}

#[test]
fn the_filesystem_root_is_refused_as_a_root_without_force() {
    Sandbox::new()
        .fclean()
        .args(["--root", "/", "node_modules"])
        .assert()
        .code(2)
        .stdout("")
        .stderr(predicate::str::contains("--force"));
}

#[test]
fn a_bare_exclude_protects_a_directory_name_at_any_depth_ignoring_case() {
    let sandbox = Sandbox::new();
    let kept = sandbox.dir("clients/Nordic/app/node_modules");
    let also_kept = sandbox.dir("nordic/node_modules");
    let removed = sandbox.dir("other/node_modules");

    sandbox
        .fclean()
        .args([
            "--no-size",
            "--apply",
            "--exclude",
            "nordic",
            "node_modules",
        ])
        .assert()
        .success()
        .stdout(lines(&[&removed]));

    assert!(kept.is_dir());
    assert!(also_kept.is_dir());
}

#[test]
fn an_exclude_with_a_slash_is_anchored_to_the_root() {
    let sandbox = Sandbox::new();
    sandbox.dir("work/legacy/node_modules");
    let unanchored = sandbox.dir("deep/work/legacy/node_modules");

    sandbox
        .fclean()
        .args(["--no-size", "-e", "work/legacy", "node_modules"])
        .assert()
        .success()
        .stdout(lines(&[&unanchored]));
}

#[test]
fn excludes_accept_globs_and_repeat() {
    let sandbox = Sandbox::new();
    sandbox.dir("client-a/node_modules");
    sandbox.dir("client-b/node_modules");
    sandbox.dir("vendor/node_modules");
    let removed = sandbox.dir("mine/node_modules");

    sandbox
        .fclean()
        .args([
            "--no-size",
            "-e",
            "client-*",
            "-e",
            "vendor",
            "node_modules",
        ])
        .assert()
        .success()
        .stdout(lines(&[&removed]));
}

#[test]
fn a_directory_matching_both_a_target_and_an_exclude_is_kept() {
    let sandbox = Sandbox::new();
    sandbox.dir("app/node_modules");

    sandbox
        .fclean()
        .args(["--no-size", "-e", "node_modules", "node_modules"])
        .assert()
        .success()
        .stdout("");
}

#[test]
fn a_negated_exclude_is_a_usage_error() {
    Sandbox::new()
        .fclean()
        .args(["--exclude", "!keep", "node_modules"])
        .assert()
        .code(2)
        .stdout("")
        .stderr(predicate::str::contains("!keep"))
        .stderr(predicate::str::contains("can only protect"));
}

#[test]
fn the_standing_exclude_file_applies_to_every_run_and_is_announced() {
    let sandbox = Sandbox::new();
    let file = sandbox.config().join("fclean/exclude");
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(&file, "# projects to keep\n\nnordic\nwork/legacy\n").unwrap();
    sandbox.dir("nordic/node_modules");
    sandbox.dir("work/legacy/node_modules");
    let removed = sandbox.dir("other/node_modules");

    sandbox
        .fclean()
        .args(["--no-size", "node_modules"])
        .assert()
        .success()
        .stdout(lines(&[&removed]))
        .stderr(predicate::str::contains(format!(
            "2 exclude patterns from {}",
            file.display()
        )));
}

#[test]
fn the_standing_exclude_file_defaults_to_dot_config_under_home() {
    let sandbox = Sandbox::new();
    let file = sandbox.home().join(".config/fclean/exclude");
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(&file, "nordic\n").unwrap();
    sandbox.dir("nordic/node_modules");

    sandbox
        .fclean()
        .env_remove("XDG_CONFIG_HOME")
        .args(["--no-size", "node_modules"])
        .assert()
        .success()
        .stdout("");
}

#[test]
fn no_exclude_file_ignores_the_standing_exclude_file() {
    let sandbox = Sandbox::new();
    let file = sandbox.config().join("fclean/exclude");
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(&file, "nordic\n").unwrap();
    let listed = sandbox.dir("nordic/node_modules");

    sandbox
        .fclean()
        .args(["--no-size", "--no-exclude-file", "node_modules"])
        .assert()
        .success()
        .stdout(lines(&[&listed]))
        .stderr(predicate::str::contains("exclude patterns from").not());
}

#[test]
fn a_negated_line_in_the_exclude_file_is_a_usage_error_naming_the_line() {
    let sandbox = Sandbox::new();
    let file = sandbox.config().join("fclean/exclude");
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(&file, "nordic\n!nordic/tmp\n").unwrap();

    sandbox
        .fclean()
        .arg("node_modules")
        .assert()
        .code(2)
        .stdout("")
        .stderr(predicate::str::contains(format!("{}:2", file.display())));
}

#[cfg(unix)]
mod unix {
    use std::os::unix::fs::{PermissionsExt, symlink};

    use super::*;

    fn chmod(path: &Path, mode: u32) {
        fs::set_permissions(path, fs::Permissions::from_mode(mode)).unwrap();
    }

    #[test]
    fn a_symlink_is_never_a_candidate_and_is_never_followed() {
        let sandbox = Sandbox::new();
        let outside = sandbox.base.join("outside");
        fs::create_dir_all(outside.join("store/node_modules")).unwrap();
        sandbox.dir("app");
        let named_like_a_target = sandbox.work().join("app/node_modules");
        symlink(outside.join("store"), &named_like_a_target).unwrap();
        symlink(&outside, sandbox.work().join("link")).unwrap();

        sandbox
            .fclean()
            .args(["--no-size", "--apply", "node_modules"])
            .assert()
            .success()
            .stdout("");

        assert!(named_like_a_target.is_symlink());
        assert!(outside.join("store/node_modules").is_dir());
    }

    #[test]
    fn an_unreadable_directory_is_reported_and_the_run_continues_with_exit_1() {
        let sandbox = Sandbox::new();
        let private = sandbox.dir("a-private");
        let listed = sandbox.dir("b/node_modules");
        chmod(&private, 0o000);

        let assert = sandbox
            .fclean()
            .args(["--no-size", "node_modules"])
            .assert();
        chmod(&private, 0o755);

        assert
            .code(1)
            .stdout(lines(&[&listed]))
            .stderr(predicate::str::contains(format!(
                "fclean: cannot read {}: ",
                private.display()
            )))
            .stderr(predicate::str::contains("1 unreadable"));
    }

    #[test]
    fn a_failed_deletion_is_reported_and_the_rest_are_still_deleted() {
        let sandbox = Sandbox::new();
        let stuck = sandbox.dir("a/node_modules");
        sandbox.file("a/node_modules/locked/file", b"x");
        let removed = sandbox.dir("b/node_modules");
        chmod(&stuck.join("locked"), 0o555);

        let assert = sandbox
            .fclean()
            .args(["--no-size", "--apply", "node_modules"])
            .assert();
        chmod(&stuck.join("locked"), 0o755);

        assert
            .code(1)
            .stdout(lines(&[&removed]))
            .stderr(predicate::str::contains(format!(
                "fclean: cannot delete {}: ",
                stuck.display()
            )))
            .stderr(predicate::str::contains("1 directory deleted, 1 failed"));
        assert!(stuck.is_dir());
        assert!(!removed.exists());
    }
}

#[test]
fn candidates_are_listed_with_their_size_largest_first() {
    let sandbox = Sandbox::new();
    let small = sandbox.dir("a/node_modules");
    sandbox.file("a/node_modules/blob", &vec![1; 1024 * 1024]);
    let large = sandbox.dir("b/node_modules");
    sandbox.file("b/node_modules/blob", &vec![1; 3 * 1024 * 1024]);

    let output = sandbox.fclean().arg("node_modules").output().unwrap();
    let stdout = String::from_utf8(output.stdout).unwrap();
    let rows: Vec<(&str, &str)> = stdout
        .lines()
        .map(|line| line.split_once('\t').unwrap())
        .collect();

    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0], ("3.0M", large.to_str().unwrap()));
    assert_eq!(rows[1], ("1.0M", small.to_str().unwrap()));
}

#[test]
fn a_dry_run_summarises_what_would_be_freed_and_how_to_apply() {
    let sandbox = Sandbox::new();
    sandbox.file("a/node_modules/blob", &vec![1; 1024 * 1024]);
    sandbox.file("b/node_modules/blob", &vec![1; 1024 * 1024]);

    sandbox
        .fclean()
        .arg("node_modules")
        .assert()
        .success()
        .stderr("fclean: 2 directories, 2.0M would be freed\nfclean: dry run, re-run with --apply to delete\n");
}

#[test]
fn an_applied_run_summarises_what_was_freed() {
    let sandbox = Sandbox::new();
    sandbox.file("a/node_modules/blob", &vec![1; 1024 * 1024]);

    sandbox
        .fclean()
        .args(["--apply", "node_modules"])
        .assert()
        .success()
        .stderr("fclean: 1 directory deleted, 1.0M freed\n");
}

#[test]
fn without_sizes_the_summary_counts_directories_only() {
    let sandbox = Sandbox::new();
    sandbox.dir("a/node_modules");
    sandbox.dir("b/node_modules");

    sandbox
        .fclean()
        .args(["--no-size", "node_modules"])
        .assert()
        .success()
        .stderr("fclean: 2 directories would be deleted\nfclean: dry run, re-run with --apply to delete\n");
    sandbox
        .fclean()
        .args(["--no-size", "--apply", "node_modules"])
        .assert()
        .success()
        .stderr("fclean: 2 directories deleted\n");
}

#[test]
fn a_run_that_finds_nothing_says_so_and_succeeds() {
    let sandbox = Sandbox::new();
    sandbox.dir("app/src");

    for mode in [&["node_modules"][..], &["--apply", "node_modules"][..]] {
        sandbox
            .fclean()
            .args(mode)
            .assert()
            .success()
            .stdout("")
            .stderr("fclean: nothing to delete\n");
    }
}

#[test]
fn help_shows_examples_the_exclude_file_and_exit_statuses() {
    Sandbox::new()
        .fclean()
        .arg("--help")
        .assert()
        .success()
        .stdout(predicate::str::contains("Dry run by default"))
        .stdout(predicate::str::contains("Examples:"))
        .stdout(predicate::str::contains(
            "fclean -r ~/programs target:Cargo.toml,pom.xml",
        ))
        .stdout(predicate::str::contains("fclean/exclude"))
        .stdout(predicate::str::contains("Exit status:"));
}
