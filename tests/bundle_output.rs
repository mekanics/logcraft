//! The lines `bundle` prints about entry files agree with their count. Issue #140.
//! The prerelease `Moved` lines are asserted beside the moves, in `prerelease_bundle.rs`.

use std::fs;
use std::process::{Command, Stdio};

use tempfile::TempDir;

/// stdout of a passing `logcraft <args>` in a new project with `count` pending entries.
fn bundle_output(count: usize, args: &[&str]) -> String {
    let dir = TempDir::new().unwrap();
    let changelogs = dir.path().join(".changelogs");
    fs::create_dir_all(&changelogs).unwrap();
    fs::write(
        changelogs.join("config.yml"),
        "current_version: \"0.1.0\"\n",
    )
    .unwrap();
    for n in 0..count {
        fs::write(
            changelogs.join(format!("2026010100000{n}-entry.yml")),
            format!("title: Change {n}\ntype: fix\nbump: patch\n"),
        )
        .unwrap();
    }

    let output = Command::new(env!("CARGO_BIN_EXE_logcraft"))
        .args(args)
        .current_dir(dir.path())
        .stdin(Stdio::null())
        .output()
        .expect("spawn logcraft");
    assert!(output.status.success(), "{output:?}");
    String::from_utf8(output.stdout).expect("stdout is utf-8")
}

#[track_caller]
fn assert_line(output: &str, line: &str) {
    assert!(
        output.lines().any(|l| l == line),
        "no {line:?} in:\n{output}"
    );
}

#[test]
fn dry_run_counts_the_entry_files_it_would_delete() {
    let args = ["bundle", "--dry-run"];
    assert_line(
        &bundle_output(1, &args),
        "[dry-run] Would delete 1 entry file:",
    );
    assert_line(
        &bundle_output(2, &args),
        "[dry-run] Would delete 2 entry files:",
    );
}

#[test]
fn bundle_counts_the_entry_files_it_deleted() {
    let args = ["bundle"];
    assert_line(
        &bundle_output(1, &args),
        "Deleted 1 entry file from .changelogs/",
    );
    assert_line(
        &bundle_output(2, &args),
        "Deleted 2 entry files from .changelogs/",
    );
}

#[test]
fn keep_counts_the_entry_files_it_kept() {
    let args = ["bundle", "--keep"];
    assert_line(
        &bundle_output(1, &args),
        "Kept 1 entry file (--keep flag set)",
    );
    assert_line(
        &bundle_output(2, &args),
        "Kept 2 entry files (--keep flag set)",
    );
}
