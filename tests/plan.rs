use std::fs;
use std::path::{Path, PathBuf};

use fclean::{BroadRoot, Error, Excludes, Options, Plan};
use tempfile::TempDir;

fn tree(dirs: &[&str]) -> (TempDir, PathBuf) {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    for dir in dirs {
        fs::create_dir_all(root.join(dir)).unwrap();
    }
    (tmp, root)
}

fn options(root: &Path, targets: &[&str]) -> Options {
    Options {
        roots: vec![root.to_path_buf()],
        targets: targets.iter().map(|text| text.parse().unwrap()).collect(),
        ..Options::default()
    }
}

#[test]
fn building_a_plan_deletes_nothing_and_applying_it_deletes_each_candidate() {
    let (_tmp, root) = tree(&["a/node_modules", "b/node_modules", "b/src"]);
    let mut excludes = Excludes::default();
    excludes.add("a").unwrap();
    let options = Options {
        excludes,
        ..options(&root, &["node_modules"])
    };

    let plan = Plan::new(&options, |_| {}).unwrap();
    let planned: Vec<_> = plan.candidates.iter().map(|c| c.path.clone()).collect();
    assert_eq!(planned, [root.join("b/node_modules")]);
    assert!(plan.candidates[0].size.is_none());
    assert!(root.join("b/node_modules").is_dir());

    let mut deleted = Vec::new();
    plan.apply(|candidate, result| {
        result.unwrap();
        deleted.push(candidate.path.clone());
    });
    assert_eq!(deleted, planned);
    assert!(!root.join("b/node_modules").exists());
    assert!(root.join("a/node_modules").is_dir());
    assert!(root.join("b/src").is_dir());
}

#[test]
fn a_measured_plan_carries_sizes_largest_first() {
    let (_tmp, root) = tree(&["a/node_modules", "b/node_modules"]);
    fs::write(root.join("b/node_modules/blob"), vec![1; 1024 * 1024]).unwrap();
    let options = Options {
        measure: true,
        ..options(&root, &["node_modules"])
    };

    let plan = Plan::new(&options, |_| {}).unwrap();

    assert_eq!(plan.candidates[0].path, root.join("b/node_modules"));
    assert!(plan.candidates[0].size.unwrap() >= 1024 * 1024);
    assert!(plan.candidates[0].size > plan.candidates[1].size);
}

#[test]
fn the_home_directory_is_refused_as_a_typed_error_unless_broad_roots_are_allowed() {
    let (_tmp, root) = tree(&["node_modules"]);
    let mut options = Options {
        home: Some(root.clone()),
        ..options(&root, &["node_modules"])
    };

    let refused = Plan::new(&options, |_| {}).unwrap_err();
    assert!(matches!(
        refused,
        Error::RefusedRoot {
            kind: BroadRoot::Home,
            ..
        }
    ));

    options.allow_broad_roots = true;
    assert_eq!(Plan::new(&options, |_| {}).unwrap().candidates.len(), 1);
}
