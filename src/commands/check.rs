use std::path::Path;

use crate::check::{entry_problems, requirement, PathPolicy, Problem, Requirement};
use crate::commands::OutputFormat;
use crate::config::{load_config, CHANGELOGS_DIR};
use crate::entry::{
    prerelease_dir_is_not_real, scan_entries, Scanned, PRERELEASE_DIR, PRERELEASE_DIR_NOT_REAL,
};
use crate::error::ChangelogError;
use crate::format::{counted, to_json, CheckOutput};
use crate::git::{is_shallow, range_changes};

pub struct CheckArgs {
    pub base: Option<String>,
    pub allow_missing: bool,
    pub format: OutputFormat,
}

/// Exit 0 when release-ready, 1 when a rule fails (the report is on stdout), 2 when it could
/// not decide (nothing on stdout). A failed text report ends with its own `FAILED:` line; a
/// failed JSON report has no line for a person, so `main` prints one on stderr.
pub fn run(args: CheckArgs) -> Result<(), ChangelogError> {
    let output = compute(&args).map_err(cannot_check)?;

    let rendered = match args.format {
        OutputFormat::Json => to_json(&output).map_err(cannot_check)?,
        OutputFormat::Text => render_text(&output),
    };
    println!("{rendered}");

    if output.ok {
        Ok(())
    } else {
        Err(ChangelogError::CheckFailed {
            problems: output.problem_count(),
            summarized: matches!(args.format, OutputFormat::Text),
        })
    }
}

fn compute(args: &CheckArgs) -> Result<CheckOutput, ChangelogError> {
    let config = load_config()?;
    let paths = config
        .entry_required
        .as_ref()
        .map(|required| required.paths.as_slice())
        .unwrap_or_default();
    let policy = PathPolicy::new(paths).map_err(ChangelogError::CannotCheck)?;

    // Carried entries go into the final release, so they meet the same rules now.
    let mut scanned = scan_entries(Path::new(CHANGELOGS_DIR))?;
    // #137 R4: a `.changelogs/prerelease` that is not a real directory is a problem, not a
    // place to read carried entries from.
    let prerelease_not_real = prerelease_dir_is_not_real()?;
    if !prerelease_not_real {
        scanned.extend(scan_entries(Path::new(PRERELEASE_DIR))?);
    }
    let checked = scanned.len();
    let mut failing = vec![];
    for file in &scanned {
        let problems = match &file.scanned {
            Scanned::Entry(entry) => entry_problems(entry, &config),
            Scanned::Unparseable(message) => vec![Problem::Unparseable {
                message: message.clone(),
            }],
            Scanned::MisnamedConfig => vec![Problem::MisnamedConfig],
        };
        if !problems.is_empty() {
            failing.push((file.path.as_path(), problems));
        }
    }
    if prerelease_not_real {
        failing.push((
            Path::new(PRERELEASE_DIR),
            vec![Problem::Unparseable {
                message: PRERELEASE_DIR_NOT_REAL.into(),
            }],
        ));
    }

    let requirement = match &args.base {
        None => Requirement::NotEvaluated,
        Some(base) => {
            let changes = range_changes(base).map_err(with_shallow_hint)?;
            requirement(&policy, &changes, args.allow_missing)
        }
    };

    Ok(CheckOutput::new(
        checked,
        failing,
        args.base.as_deref(),
        &requirement,
        &config,
    ))
}

/// Every infrastructure failure means `check` could not decide.
fn cannot_check(error: ChangelogError) -> ChangelogError {
    match error {
        ChangelogError::CannotCheck(_) => error,
        ChangelogError::Git(message) => ChangelogError::CannotCheck(message),
        other => ChangelogError::CannotCheck(other.to_string()),
    }
}

fn with_shallow_hint(error: ChangelogError) -> ChangelogError {
    match error {
        ChangelogError::Git(message) if is_shallow() => ChangelogError::Git(format!(
            "{message}. This is a shallow clone: fetch the full history (in GitHub Actions, \
             actions/checkout with `fetch-depth: 0`)"
        )),
        other => other,
    }
}

fn render_text(output: &CheckOutput) -> String {
    let mut lines = vec![];
    for entry in &output.entries {
        for problem in &entry.problems {
            lines.push(format!("{}: {}", entry.file, problem.message));
        }
    }

    if let Some(required) = &output.entry_required {
        match required.status {
            "missing" => {
                lines.push("These changes need a changelog entry and none was added:".into());
                lines.extend(
                    required
                        .matched_paths
                        .iter()
                        .map(|path| format!("  {path}")),
                );
                if let Some(remedy) = &output.remedy {
                    lines.push(format!("Add one with: {remedy}"));
                }
                lines.push("Or add a `Changelog: skip` trailer to a commit in the range.".into());
            }
            "skipped" => lines.push(format!(
                "Entry requirement skipped ({}).",
                match required.skipped_by {
                    Some("trailer") => "Changelog: skip trailer",
                    _ => "--allow-missing",
                }
            )),
            "satisfied" => lines.push("Entry requirement satisfied.".into()),
            _ => lines.push("No entry required for these changes.".into()),
        }
    }

    lines.push(if output.ok {
        format!(
            "OK: {} checked",
            counted(output.checked, "entry", "entries")
        )
    } else {
        format!(
            "FAILED: {}",
            counted(output.problem_count(), "problem", "problems")
        )
    });
    lines.join("\n")
}
