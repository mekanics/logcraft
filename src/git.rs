use regex::Regex;

use crate::error::ChangelogError;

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
