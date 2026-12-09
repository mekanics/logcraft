use std::collections::HashSet;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use regex::Regex;

use crate::error::ChangelogError;

fn git_output<S: AsRef<OsStr>>(args: &[S]) -> Result<std::process::Output, ChangelogError> {
    std::process::Command::new("git")
        .args(args)
        .output()
        .map_err(|e| ChangelogError::Git(format!("Failed to run git: {e}")))
}

fn git_ok<S: AsRef<OsStr>>(args: &[S]) -> Result<String, ChangelogError> {
    let output = git_output(args)?;
    if !output.status.success() {
        let args = args
            .iter()
            .map(|arg| arg.as_ref().to_string_lossy())
            .collect::<Vec<_>>()
            .join(" ");
        return Err(ChangelogError::Git(format!(
            "git {args} failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        )));
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

pub fn current_branch() -> Result<String, ChangelogError> {
    let output = std::process::Command::new("git")
        .args(["rev-parse", "--abbrev-ref", "HEAD"])
        .output()
        .map_err(|e| ChangelogError::Git(format!("Failed to run git: {}", e)))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(ChangelogError::Git(format!(
            "git rev-parse failed: {}",
            stderr.trim()
        )));
    }

    let branch = String::from_utf8_lossy(&output.stdout).trim().to_string();
    Ok(branch)
}

pub fn detect_issue_ref(branch: &str) -> Option<String> {
    // Pattern: feat/123-desc or fix/123-desc → #N
    let re_plain = Regex::new(r"^[^/]+/(\d+)-").unwrap();
    if let Some(caps) = re_plain.captures(branch) {
        return Some(format!("#{}", &caps[1]));
    }

    // Pattern: feat/GH-123-desc → #N
    let re_gh = Regex::new(r"^[^/]+/GH-(\d+)").unwrap();
    if let Some(caps) = re_gh.captures(branch) {
        return Some(format!("#{}", &caps[1]));
    }

    // Pattern: feat/GL-123-desc → #N
    let re_gl = Regex::new(r"^[^/]+/GL-(\d+)").unwrap();
    if let Some(caps) = re_gl.captures(branch) {
        return Some(format!("#{}", &caps[1]));
    }

    // Pattern: feat/PROJ-123-desc → PROJ-123 (Jira: uppercase letters + digits)
    let re_jira = Regex::new(r"^[^/]+/([A-Z]+-\d+)").unwrap();
    if let Some(caps) = re_jira.captures(branch) {
        return Some(caps[1].to_string());
    }

    None
}

/// `GIT_AUTHOR_NAME` when it is non-blank, otherwise the effective
/// `git config user.name` in the current directory. `None` when git cannot
/// be spawned, the command fails, or the value is blank.
pub fn git_author() -> Option<String> {
    if let Ok(name) = std::env::var("GIT_AUTHOR_NAME") {
        if let Some(name) = crate::entry::non_blank(&name) {
            return Some(name);
        }
    }

    let output = std::process::Command::new("git")
        .args(["config", "--get", "user.name"])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    crate::entry::non_blank(&String::from_utf8_lossy(&output.stdout))
}

/// Fail if git is missing, CWD is not the work tree root, or unrelated paths are dirty.
pub fn ensure_ready_to_commit(touch: &[PathBuf]) -> Result<(), ChangelogError> {
    let toplevel = git_ok(&["rev-parse", "--show-toplevel"])?;
    let top = Path::new(&toplevel)
        .canonicalize()
        .map_err(|e| ChangelogError::Git(format!("Failed to resolve git root: {e}")))?;
    let cwd = std::env::current_dir()?
        .canonicalize()
        .map_err(|e| ChangelogError::Git(format!("Failed to resolve CWD: {e}")))?;
    if top != cwd {
        return Err(ChangelogError::Git(
            "commit: true requires running logcraft from the repository root".into(),
        ));
    }

    // `-z`, not the trimmed text form: the leading status column may be a space.
    let status = git_output(&["status", "--porcelain", "-z"])?;
    if !status.status.success() {
        return Err(ChangelogError::Git(format!(
            "git status --porcelain -z failed: {}",
            String::from_utf8_lossy(&status.stderr).trim()
        )));
    }
    let touch_set: HashSet<PathBuf> = touch.iter().cloned().collect();
    let dirty: Vec<PathBuf> = porcelain_changed_paths(&status.stdout)
        .into_iter()
        .filter(|path| !touch_set.contains(path))
        .collect();
    if !dirty.is_empty() {
        let list = dirty
            .iter()
            .map(|p| p.display().to_string())
            .collect::<Vec<_>>()
            .join(", ");
        return Err(ChangelogError::Git(format!(
            "unrelated dirty files: {list}"
        )));
    }
    Ok(())
}

/// #137 R4: the first of `paths` that git ignores, which `git add` would refuse after the
/// bundle already wrote. Tracked paths are never ignored, as for `git add`.
pub fn first_ignored(paths: &[PathBuf]) -> Result<Option<PathBuf>, ChangelogError> {
    for path in paths {
        // `check-ignore` takes path names, not globs, and rejects `--literal-pathspecs`.
        let output = git_output(&[
            OsStr::new("check-ignore"),
            OsStr::new("-q"),
            OsStr::new("--"),
            path.as_os_str(),
        ])?;
        match output.status.code() {
            Some(0) => return Ok(Some(path.clone())),
            Some(1) => {}
            _ => {
                return Err(ChangelogError::Git(format!(
                    "git check-ignore failed: {}",
                    String::from_utf8_lossy(&output.stderr).trim()
                )))
            }
        }
    }
    Ok(None)
}

/// Stage `touch` paths that exist or are tracked, then create one commit.
pub fn commit_paths(touch: &[PathBuf], message: &str) -> Result<(), ChangelogError> {
    // Keep path bytes intact from preflight through staging. These are filenames, not globs.
    let mut args = Vec::from(["--literal-pathspecs", "add", "--"].map(OsStr::new));
    let prefix_len = args.len();
    for path in touch {
        let name = path.as_os_str();
        if path.exists()
            || git_output(&[
                OsStr::new("--literal-pathspecs"),
                OsStr::new("ls-files"),
                OsStr::new("--error-unmatch"),
                OsStr::new("--"),
                name,
            ])?
            .status
            .success()
        {
            args.push(name);
        }
    }
    if args.len() == prefix_len {
        return Ok(());
    }
    git_ok(&args)?;
    git_ok(&["commit", "-m", message])?;
    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChangeStatus {
    Added,
    Modified,
    Deleted,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangedPath {
    /// CWD-relative with forward slashes.
    pub path: String,
    pub status: ChangeStatus,
}

/// What `base...HEAD` changed under the current directory, and whether the range opts out.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RangeChanges {
    pub paths: Vec<ChangedPath>,
    /// Some commit in `base..HEAD` carries a `Changelog: skip` trailer.
    pub skip_trailer: bool,
}

/// Changes since the merge base of `base` and HEAD, restricted to the current directory.
///
/// A rename is reported as a delete plus an add. Errors when `base` is not a commit or
/// shares no history with HEAD, never an empty result.
pub fn range_changes(base: &str) -> Result<RangeChanges, ChangelogError> {
    if base.starts_with('-') {
        return Err(ChangelogError::Git(format!("unknown base ref {base}")));
    }
    let verify = git_output(&["rev-parse", "--verify", &format!("{base}^{{commit}}")])?;
    if !verify.status.success() {
        let stderr = String::from_utf8_lossy(&verify.stderr);
        return Err(ChangelogError::Git(
            if stderr.contains("not a git repository") {
                "not a git repository".to_string()
            } else {
                format!("unknown base ref {base}")
            },
        ));
    }

    let diff = git_output(&[
        "diff",
        "--name-status",
        "--no-renames",
        "-z",
        "--relative",
        &format!("{base}...HEAD"),
    ])?;
    if !diff.status.success() {
        return Err(ChangelogError::Git(format!(
            "cannot compare {base} with HEAD: {}",
            String::from_utf8_lossy(&diff.stderr).trim()
        )));
    }

    let log = git_output(&[
        "log",
        "--format=%(trailers:key=Changelog,valueonly)%x00",
        &format!("{base}..HEAD"),
    ])?;
    if !log.status.success() {
        return Err(ChangelogError::Git(format!(
            "cannot read commits in {base}..HEAD: {}",
            String::from_utf8_lossy(&log.stderr).trim()
        )));
    }

    Ok(RangeChanges {
        paths: parse_name_status(&diff.stdout),
        skip_trailer: has_skip_trailer(&String::from_utf8_lossy(&log.stdout)),
    })
}

/// `git rev-parse --is-shallow-repository`; false when git cannot say.
pub fn is_shallow() -> bool {
    git_ok(&["rev-parse", "--is-shallow-repository"]).is_ok_and(|out| out == "true")
}

/// Parse `--name-status -z`: NUL-separated `<status>`, `<path>` pairs.
fn parse_name_status(raw: &[u8]) -> Vec<ChangedPath> {
    let mut fields = raw
        .split(|byte| *byte == 0)
        .filter(|field| !field.is_empty())
        .map(|field| String::from_utf8_lossy(field).into_owned());
    let mut paths = vec![];
    while let (Some(status), Some(path)) = (fields.next(), fields.next()) {
        let status = match status.chars().next() {
            Some('A') => ChangeStatus::Added,
            Some('D') => ChangeStatus::Deleted,
            _ => ChangeStatus::Modified,
        };
        paths.push(ChangedPath { path, status });
    }
    paths
}

/// The path of each `git status --porcelain -z` record: `XY PATH`, NUL-terminated. A rename
/// or copy is followed by its origin as a separate field, which is skipped.
fn parse_porcelain_z(raw: &[u8]) -> Vec<PathBuf> {
    let mut fields = raw
        .split(|byte| *byte == 0)
        .filter(|field| !field.is_empty());
    let mut paths = vec![];
    while let Some(record) = fields.next() {
        let Some(path) = record.get(3..) else {
            continue;
        };
        paths.push(path_from_bytes(path));
        if record[..2]
            .iter()
            .any(|status| matches!(status, b'R' | b'C'))
        {
            fields.next();
        }
    }
    paths
}

/// #137 R4: every path a `git status --porcelain -z` output changes. That is each record's
/// path and a rename's source, which the rename deletes. A copy leaves its source as it
/// was, and git lists a changed source as a record of its own, so a copy source is not one.
fn porcelain_changed_paths(raw: &[u8]) -> Vec<PathBuf> {
    let mut paths = parse_porcelain_z(raw);
    paths.extend(porcelain_rename_sources(raw));
    paths
}

/// The source of each rename (`R` in either status column) in `--porcelain -z` output: the
/// field after the record. A copy (`C`) has one too, which is skipped.
fn porcelain_rename_sources(raw: &[u8]) -> Vec<PathBuf> {
    let mut fields = raw
        .split(|byte| *byte == 0)
        .filter(|field| !field.is_empty());
    let mut sources = vec![];
    while let Some(record) = fields.next() {
        // Skipped like `parse_porcelain_z` skips it: a record with no path.
        if record.len() < 3 {
            continue;
        }
        let status = &record[..2];
        if !status.iter().any(|s| matches!(s, b'R' | b'C')) {
            continue;
        }
        let source = fields.next();
        if let (true, Some(source)) = (status.contains(&b'R'), source) {
            sources.push(path_from_bytes(source));
        }
    }
    sources
}

/// #137 R4: a path field of `git ... -z` output. On Unix a path is bytes, so it is kept
/// as git printed it: decoding lossily would make two distinct names compare equal. Git
/// elsewhere prints UTF-8.
#[cfg(unix)]
fn path_from_bytes(raw: &[u8]) -> PathBuf {
    use std::os::unix::ffi::OsStrExt;
    PathBuf::from(std::ffi::OsStr::from_bytes(raw))
}

#[cfg(not(unix))]
fn path_from_bytes(raw: &[u8]) -> PathBuf {
    PathBuf::from(String::from_utf8_lossy(raw).into_owned())
}

/// `log` output is the `Changelog` trailer values of each commit, NUL-terminated.
fn has_skip_trailer(log: &str) -> bool {
    log.split('\0')
        .flat_map(str::lines)
        .any(|value| value.trim().eq_ignore_ascii_case("skip"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_porcelain_z_keeps_the_status_column_and_skips_rename_origins() {
        let raw = b" M .CHANGELOG.md\0R  new name.yml\0old.yml\0?? notes.txt\0";
        assert_eq!(
            parse_porcelain_z(raw),
            vec![
                PathBuf::from(".CHANGELOG.md"),
                PathBuf::from("new name.yml"),
                PathBuf::from("notes.txt"),
            ]
        );
    }

    /// #137 R4: a rename deletes its source, so a commit that stages the destination
    /// also records the deletion. A copy leaves its source as it was.
    #[test]
    fn test_porcelain_changed_paths_reports_a_rename_source_but_not_a_copy_source() {
        let raw = b"R  CHANGE LOG.md\0old with spaces.txt\0C  copy.yml\0kept.yml\0";
        assert_eq!(
            porcelain_changed_paths(raw),
            vec![
                PathBuf::from("CHANGE LOG.md"),
                PathBuf::from("copy.yml"),
                PathBuf::from("old with spaces.txt"),
            ]
        );
    }

    /// #137 R4: git paths are bytes; decoding them lossily would make raw `\xff.txt`
    /// compare equal to a configured `\u{FFFD}.txt`.
    #[cfg(unix)]
    #[test]
    fn test_porcelain_changed_paths_keeps_raw_bytes_distinct_from_replacement_chars() {
        use std::ffi::OsStr;
        use std::os::unix::ffi::OsStrExt;

        let raw = b"R  package.json\0\xff.txt\0?? \xfe.md\0";
        let paths = porcelain_changed_paths(raw);
        assert_eq!(
            paths,
            vec![
                PathBuf::from("package.json"),
                PathBuf::from(OsStr::from_bytes(b"\xfe.md")),
                PathBuf::from(OsStr::from_bytes(b"\xff.txt")),
            ]
        );
        assert!(!paths.contains(&PathBuf::from("\u{FFFD}.txt")));
    }

    #[test]
    fn test_parse_name_status_keeps_spaces_and_non_ascii() {
        let raw = b"A\0src/a b.rs\0M\0src/\xc3\xa9.rs\0D\0Cargo.toml\0T\0x\0";
        let paths = parse_name_status(raw);
        assert_eq!(
            paths,
            vec![
                ChangedPath {
                    path: "src/a b.rs".into(),
                    status: ChangeStatus::Added
                },
                ChangedPath {
                    path: "src/é.rs".into(),
                    status: ChangeStatus::Modified
                },
                ChangedPath {
                    path: "Cargo.toml".into(),
                    status: ChangeStatus::Deleted
                },
                ChangedPath {
                    path: "x".into(),
                    status: ChangeStatus::Modified
                },
            ]
        );
    }

    #[test]
    fn test_has_skip_trailer_reads_values_case_insensitively() {
        assert!(has_skip_trailer("\0\0 Skip \n\0"));
        assert!(has_skip_trailer("skip\n\0"));
        assert!(!has_skip_trailer("\0\0"));
        assert!(!has_skip_trailer("skipping\n\0"));
    }

    #[test]
    fn test_detect_issue_ref_plain_number() {
        assert_eq!(
            detect_issue_ref("feat/123-add-dark-mode"),
            Some("#123".into())
        );
    }

    #[test]
    fn test_detect_issue_ref_gh_prefix() {
        assert_eq!(
            detect_issue_ref("fix/GH-456-login-bug"),
            Some("#456".into())
        );
    }

    #[test]
    fn test_detect_issue_ref_gl_prefix() {
        assert_eq!(
            detect_issue_ref("feat/GL-789-api-change"),
            Some("#789".into())
        );
    }

    #[test]
    fn test_detect_issue_ref_jira() {
        assert_eq!(
            detect_issue_ref("feat/PROJ-101-refactor"),
            Some("PROJ-101".into())
        );
    }

    #[test]
    fn test_detect_issue_ref_none() {
        assert_eq!(detect_issue_ref("main"), None);
    }
}
