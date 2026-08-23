use std::collections::HashSet;
use std::path::{Path, PathBuf};

use regex::Regex;

use crate::error::ChangelogError;

fn git_output(args: &[&str]) -> Result<std::process::Output, ChangelogError> {
    std::process::Command::new("git")
        .args(args)
        .output()
        .map_err(|e| ChangelogError::Git(format!("Failed to run git: {e}")))
}

fn git_ok(args: &[&str]) -> Result<String, ChangelogError> {
    let output = git_output(args)?;
    if !output.status.success() {
        return Err(ChangelogError::Git(format!(
            "git {} failed: {}",
            args.join(" "),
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

pub fn git_author() -> Result<String, ChangelogError> {
    // Prefer GIT_AUTHOR_NAME env var
    if let Ok(name) = std::env::var("GIT_AUTHOR_NAME") {
        if !name.trim().is_empty() {
            return Ok(name.trim().to_string());
        }
    }

    // Fall back to git config --global user.name
    let output = std::process::Command::new("git")
        .args(["config", "--global", "user.name"])
        .output()
        .map_err(|e| ChangelogError::Git(format!("Failed to run git config: {}", e)))?;

    if output.status.success() {
        let name = String::from_utf8_lossy(&output.stdout).trim().to_string();
        if !name.is_empty() {
            return Ok(name);
        }
    }

    Err(ChangelogError::Git(
        "Could not detect author name. Set GIT_AUTHOR_NAME or configure git config --global user.name".into(),
    ))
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

    let porcelain = git_ok(&["status", "--porcelain"])?;
    let touch_set: HashSet<PathBuf> = touch.iter().cloned().collect();
    let mut dirty = Vec::new();
    for line in porcelain.lines() {
        if line.len() < 4 {
            continue;
        }
        let path_part = &line[3..];
        let path = if let Some((_, dst)) = path_part.split_once(" -> ") {
            PathBuf::from(dst)
        } else {
            PathBuf::from(path_part)
        };
        if !touch_set.contains(&path) {
            dirty.push(path);
        }
    }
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

/// Stage `touch` paths that exist or are tracked, then create one commit.
pub fn commit_paths(touch: &[PathBuf], message: &str) -> Result<(), ChangelogError> {
    let mut to_add: Vec<String> = Vec::new();
    for path in touch {
        let displayed = path.display().to_string();
        let exists = path.exists();
        let tracked = git_output(&["ls-files", "--error-unmatch", &displayed])?
            .status
            .success();
        if exists || tracked {
            to_add.push(displayed);
        }
    }
    if to_add.is_empty() {
        return Ok(());
    }
    let mut args: Vec<&str> = vec!["add", "--"];
    for p in &to_add {
        args.push(p);
    }
    git_ok(&args)?;
    git_ok(&["commit", "-m", message])?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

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
