//! `logcraft agents`: this project's changelog instructions for AGENTS.md, as Markdown on stdout.
//!
//! The output depends only on the config and the flags: no git, no clock, no stdin.

use crate::check::gen_command;
use crate::config::{load_config, Config, CHANGELOGS_DIR};
use crate::entry::{configured_default_bump, known_types, non_blank, resolve_heading, EntryType};
use crate::error::ChangelogError;
use crate::version_file::supports_prerelease_writes;

pub struct AgentsArgs {
    /// How the printed commands invoke logcraft, e.g. `pnpm exec logcraft`.
    pub command: String,
    /// The base ref for the printed `check --base` command.
    pub base: String,
}

/// Prints the whole section, or nothing when the config cannot be used.
pub fn run(args: AgentsArgs) -> Result<(), ChangelogError> {
    let config = load_config()?;
    let markdown = render(&config, &args)?;
    print!("{markdown}");
    Ok(())
}

/// The `## Changelog entries` section for this config, ending with one newline.
pub fn render(config: &Config, args: &AgentsArgs) -> Result<String, ChangelogError> {
    let changelog_path = config.changelog_path()?;
    let cmd = args.command.trim();
    let base = args.base.as_str();
    let mut sections = vec![];

    sections.push(format!(
        "## Changelog entries\n\n\
         This project records each user-visible change as one YAML entry file in \
         `{CHANGELOGS_DIR}/`, managed with logcraft. At release time `{cmd} bundle` turns the \
         pending entries into `{changelog_path}`."
    ));

    let paths = config
        .entry_required
        .as_ref()
        .map(|required| required.paths.as_slice())
        .unwrap_or_default();
    let policy = if paths.is_empty() {
        "This project does not configure `entry_required`, so nothing enforces it. \
         Add an entry for every change a user would notice."
            .to_string()
    } else {
        let listed = paths
            .iter()
            .map(|path| format!("`{path}`"))
            .collect::<Vec<_>>()
            .join(", ");
        format!(
            "A change to any of these paths needs a new entry: {listed}. \
             `{cmd} check --base {base}` enforces it and fails when one is missing.\n\n\
             A change that needs no entry passes with a `Changelog: skip` trailer as the last \
             paragraph of a commit message. Never add the trailer to a change a user would notice."
        )
    };
    sections.push(format!("### When a change needs an entry\n\n{policy}"));

    let mut create = vec![
        "### Create an entry".to_string(),
        format!("```sh\n{}\n```", gen_command(cmd, config)),
        format!(
            "Without a terminal, `gen` never prompts: it exits 2 and names every missing flag. \
             `--issue` takes a reference such as `\"#93\"` or `PROJ-101`; when omitted, it is \
             detected from a branch named like `fix/93-...`. {}",
            author_sentence(config)
        ),
    ];
    let (table, some_without_bump) = type_table(config);
    create.push(table);
    if some_without_bump {
        create.push("A type with no default bump also needs `--bump patch|minor|major`.".into());
    }
    sections.push(create.join("\n\n"));

    sections.push(format!(
        "### Rules\n\n\
         - Never edit `{changelog_path}` directly. `{cmd} bundle` writes it at release time.\n\
         - {}\n\
         - Commit the new `{CHANGELOGS_DIR}/*.yml` file in the same pull request as the change.",
        version_rule(config, cmd, changelog_path)
    ));

    sections.push(format!(
        "### Confirm\n\n\
         ```sh\n{cmd} status --format json\n{cmd} check --base {base}\n```\n\n\
         `check` exits 0 when release-ready, 1 when an entry is invalid or a required entry is \
         missing (the output names the files and the `gen` command), and 2 when it could not \
         check, for example a missing base or a shallow clone."
    ));

    Ok(sections.join("\n\n") + "\n")
}

fn author_sentence(config: &Config) -> String {
    match config.default_author.as_deref().and_then(non_blank) {
        Some(name) => format!(
            "Every entry's author is `{name}` (`default_author`) unless `--author` is passed."
        ),
        None if config.require_author => "An author is required: pass `--author`.".into(),
        None => "The author defaults to `GIT_AUTHOR_NAME`, then `git config user.name`; \
                 with neither, the entry has no author."
            .into(),
    }
}

/// One row per known type, and whether any type has no default bump.
fn type_table(config: &Config) -> (String, bool) {
    let mut rows = vec![
        "| Type | Default bump | Heading |".to_string(),
        "| --- | --- | --- |".to_string(),
    ];
    let mut some_without_bump = false;
    for id in known_types(config) {
        let entry_type: EntryType = id.parse().unwrap_or_else(|never| match never {});
        let bump = match configured_default_bump(&entry_type, config) {
            Some(bump) => bump.to_string(),
            None => {
                some_without_bump = true;
                "none, pass --bump".to_string()
            }
        };
        let heading = resolve_heading(&entry_type, config);
        rows.push(format!(
            "| {} | {} | {} |",
            cell(&format!("`{id}`")),
            cell(&bump),
            cell(&heading)
        ));
    }
    (rows.join("\n"), some_without_bump)
}

/// A table cell: a `|` would end the cell, so it is escaped.
fn cell(text: &str) -> String {
    text.replace('|', "\\|")
}

fn version_rule(config: &Config, cmd: &str, changelog_path: &str) -> String {
    if !config.version_files.is_empty() {
        let files = config
            .version_files
            .iter()
            .map(|file| format!("`{file}`"))
            .collect::<Vec<_>>()
            .join(", ");
        let release_rule =
            format!("Never change the version in {files} by hand. `{cmd} bundle` writes it at release time.");
        if let Some(file) = config
            .version_files
            .iter()
            .find(|file| !supports_prerelease_writes(file))
        {
            format!(
                "{release_rule} `{file}` does not support prerelease writes with `{cmd} bundle`."
            )
        } else {
            format!(
                "{release_rule} For a release candidate, run `{cmd} bundle --pre rc`; a plain \
                 `{cmd} bundle` then releases the final version with every entry since the last stable release."
            )
        }
    } else if config.current_version.is_some() {
        // `bundle` never writes `current_version`: it prints the value to set.
        format!(
            "`{cmd} bundle` computes the next version from `current_version` in \
             `{CHANGELOGS_DIR}/config.yml` but does not write it. Change `current_version` only to \
             the version `{cmd} bundle` prints after it runs. For a release candidate, run \
             `{cmd} bundle --pre rc` and record that version; a plain `{cmd} bundle` then releases \
             the final version with every entry since the last stable release."
        )
    } else {
        // With no version source, neither `--pre` nor a plain bundle can infer a version.
        format!(
            "This project lists no version files and no `current_version`, so `{cmd} bundle` \
             needs the version and only writes `{changelog_path}`. For a release candidate, run \
             `{cmd} bundle 1.0.0-rc.1`; a later `{cmd} bundle <VERSION>` releases the final \
             version with every entry since the last stable release."
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::TypeDef;

    fn args() -> AgentsArgs {
        AgentsArgs {
            command: "logcraft".into(),
            base: "origin/main".into(),
        }
    }

    /// Cells of a Markdown table row, split on unescaped `|`.
    fn cells(row: &str) -> Vec<String> {
        let inner = row
            .strip_prefix('|')
            .and_then(|row| row.strip_suffix('|'))
            .unwrap_or_else(|| panic!("not a table row: {row}"));
        let mut cells = vec![String::new()];
        let mut escaped = false;
        for c in inner.chars() {
            if c == '|' && !escaped {
                cells.push(String::new());
            } else {
                cells.last_mut().unwrap().push(c);
            }
            escaped = c == '\\';
        }
        cells
            .into_iter()
            .map(|cell| cell.trim().to_string())
            .collect()
    }

    /// T-B8: a `|` in a heading is escaped, so the row keeps exactly three cells.
    #[test]
    fn pipe_in_a_heading_is_an_escaped_cell() {
        let mut config = Config::default();
        config.type_definitions.insert(
            "split".into(),
            TypeDef {
                heading: Some("A | B".into()),
                bump: None,
                order: None,
            },
        );

        let markdown = render(&config, &args()).unwrap();

        let row = markdown
            .lines()
            .find(|line| line.starts_with("| `split` |"))
            .unwrap_or_else(|| panic!("no row for `split` in:\n{markdown}"));
        assert_eq!(cells(row), ["`split`", "none, pass --bump", "A \\| B"]);
    }
}
