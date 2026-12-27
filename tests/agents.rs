//! `logcraft agents`: this project's changelog instructions for AGENTS.md, on stdout only.
//! Issue #102.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use tempfile::TempDir;

/// A temp project whose child processes see no inherited git identity.
struct Isolated {
    root: TempDir,
    path: String,
}

impl Isolated {
    fn new() -> Self {
        let root = TempDir::new().unwrap();
        fs::create_dir_all(root.path().join("home")).unwrap();
        fs::create_dir_all(root.path().join("repo")).unwrap();
        fs::write(root.path().join("global.gitconfig"), "").unwrap();
        Self {
            root,
            path: std::env::var("PATH").expect("PATH"),
        }
    }

    fn with_config(config: &str) -> Self {
        let sandbox = Self::new();
        sandbox.write(".changelogs/config.yml", config);
        sandbox
    }

    fn repo(&self) -> PathBuf {
        self.root.path().join("repo")
    }

    fn write(&self, relative: &str, content: &str) {
        let path = self.repo().join(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    }

    fn logcraft<S: AsRef<std::ffi::OsStr>>(&self, args: &[S]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_logcraft"))
            .args(args)
            .env_clear()
            .env("PATH", &self.path)
            .env("HOME", self.root.path().join("home"))
            .env(
                "GIT_CONFIG_GLOBAL",
                self.root.path().join("global.gitconfig"),
            )
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env(
                "GIT_CEILING_DIRECTORIES",
                self.root.path().parent().expect("tempdir parent"),
            )
            .current_dir(self.repo())
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output()
            .expect("spawn logcraft")
    }

    /// `agents` must succeed; returns its stdout.
    fn agents(&self, args: &[&str]) -> String {
        let mut full = vec!["agents"];
        full.extend_from_slice(args);
        let output = self.logcraft(&full);
        assert_eq!(
            output.status.code(),
            Some(0),
            "agents failed: {}",
            stderr(&output)
        );
        stdout(&output)
    }
}

fn stdout(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).expect("stdout is utf-8")
}

fn stderr(output: &Output) -> String {
    String::from_utf8(output.stderr.clone()).expect("stderr is utf-8")
}

/// Every file under `dir` with its bytes.
fn snapshot(dir: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut files = BTreeMap::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(current) = stack.pop() {
        for entry in fs::read_dir(&current).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                files.insert(path.clone(), Vec::new());
                stack.push(path);
            } else {
                files.insert(path.clone(), fs::read(&path).unwrap());
            }
        }
    }
    files
}

fn entry_files(dir: &Path) -> Vec<PathBuf> {
    let changelogs = dir.join(".changelogs");
    if !changelogs.exists() {
        return Vec::new();
    }
    fs::read_dir(&changelogs)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| {
            path.extension().and_then(|ext| ext.to_str()) == Some("yml")
                && path.file_name().and_then(|name| name.to_str()) != Some("config.yml")
        })
        .collect()
}

/// The table row for type `id`, split into trimmed cells.
fn row(markdown: &str, id: &str) -> Vec<String> {
    let start = format!("| `{id}` |");
    let line = markdown
        .lines()
        .find(|line| line.starts_with(&start))
        .unwrap_or_else(|| panic!("no table row for `{id}` in:\n{markdown}"));
    line.trim_matches('|')
        .split(" | ")
        .map(|cell| cell.trim().to_string())
        .collect()
}

/// Lines inside fenced code blocks.
fn fenced_lines(markdown: &str) -> Vec<&str> {
    let mut inside = false;
    let mut lines = vec![];
    for line in markdown.lines() {
        if line.starts_with("```") {
            inside = !inside;
        } else if inside {
            lines.push(line);
        }
    }
    lines
}

/// Splits a command line into words, honouring double quotes.
fn words(line: &str) -> Vec<String> {
    let mut words = vec![];
    let mut current = String::new();
    let mut quoted = false;
    let mut started = false;
    for c in line.chars() {
        match c {
            '"' => {
                quoted = !quoted;
                started = true;
            }
            ' ' if !quoted => {
                if started {
                    words.push(std::mem::take(&mut current));
                    started = false;
                }
            }
            _ => {
                current.push(c);
                started = true;
            }
        }
    }
    if started {
        words.push(current);
    }
    words
}

/// The printed `gen` command with its placeholders filled in, minus the `logcraft` prefix.
fn runnable_gen(markdown: &str) -> Vec<String> {
    let line = fenced_lines(markdown)
        .into_iter()
        .find(|line| line.starts_with("logcraft gen "))
        .unwrap_or_else(|| panic!("no gen command in:\n{markdown}"));
    let line = line.replace("\"<what changed for users>\"", "\"Add a thing\"");
    let line = line.replace("\"<NAME>\"", "\"Test Author\"");
    let open = line.find("--type <").expect("--type placeholder") + "--type ".len();
    let close = open + line[open..].find('>').expect("closing >");
    let first = line[open + 1..close].split('|').next().unwrap().to_string();
    let line = format!("{}{}{}", &line[..open], first, &line[close + 1..]);
    let mut args = words(&line);
    assert_eq!(args.remove(0), "logcraft");
    args
}

/// T-B1: with no config, `agents` prints the built-in types and their bumps, and writes nothing.
#[test]
fn without_a_config_prints_builtin_types_and_writes_nothing() {
    let sandbox = Isolated::new();
    let before = snapshot(&sandbox.repo());

    let markdown = sandbox.agents(&[]);

    assert!(markdown.starts_with("## Changelog entries\n"), "{markdown}");
    for (id, bump) in [
        ("feat", "minor"),
        ("fix", "patch"),
        ("breaking", "major"),
        ("chore", "patch"),
        ("docs", "patch"),
    ] {
        assert_eq!(row(&markdown, id)[1], bump, "bump of `{id}`");
    }
    assert_eq!(
        snapshot(&sandbox.repo()),
        before,
        "agents must not touch files"
    );
}

/// T-B2: custom types appear with their bump and heading; a type without a bump says so.
#[test]
fn custom_types_show_their_bump_and_heading() {
    let sandbox = Isolated::with_config(
        "type_definitions:\n  security:\n    heading: Security\n    bump: patch\n  perf: {}\n",
    );

    let markdown = sandbox.agents(&[]);

    assert_eq!(
        row(&markdown, "security"),
        ["`security`", "patch", "Security"]
    );
    assert_eq!(
        row(&markdown, "perf"),
        ["`perf`", "none, pass --bump", "perf"]
    );
    assert!(
        markdown.contains("A type with no default bump also needs `--bump patch|minor|major`."),
        "{markdown}"
    );
}

/// T-B2: when every type has a bump, the `--bump` note is left out.
#[test]
fn bump_note_is_absent_when_every_type_has_a_bump() {
    let markdown = Isolated::new().agents(&[]);
    assert!(
        !markdown.contains("A type with no default bump"),
        "{markdown}"
    );
}

/// T-B3: the printed `gen` command runs without a terminal, writes one entry, and passes `check`.
#[test]
fn printed_gen_command_runs_without_a_terminal() {
    for config in [None, Some("require_author: true\n")] {
        let sandbox = match config {
            Some(config) => Isolated::with_config(config),
            None => Isolated::new(),
        };
        let markdown = sandbox.agents(&[]);

        let gen = sandbox.logcraft(&runnable_gen(&markdown));
        assert_eq!(
            gen.status.code(),
            Some(0),
            "{config:?}: gen failed: {}",
            stderr(&gen)
        );
        assert_eq!(entry_files(&sandbox.repo()).len(), 1, "{config:?}");

        let check = sandbox.logcraft(&["check"]);
        assert_eq!(
            check.status.code(),
            Some(0),
            "{config:?}: check failed: {}{}",
            stdout(&check),
            stderr(&check)
        );
    }
}

/// T-B3: the author flag is printed only when `gen` would otherwise fail without a terminal.
#[test]
fn author_flag_is_printed_only_when_required_and_unset() {
    let required = Isolated::with_config("require_author: true\n").agents(&[]);
    assert!(required.contains("--author \"<NAME>\""), "{required}");
    assert!(required.contains("An author is required: pass `--author`."));

    let defaulted =
        Isolated::with_config("require_author: true\ndefault_author: Robin\n").agents(&[]);
    assert!(!defaulted.contains("<NAME>"), "{defaulted}");
    assert!(defaulted.contains(
        "Every entry's author is `Robin` (`default_author`) unless `--author` is passed."
    ));

    let optional = Isolated::new().agents(&[]);
    assert!(!optional.contains("<NAME>"), "{optional}");
    assert!(optional.contains(
        "The author defaults to `GIT_AUTHOR_NAME`, then `git config user.name`; with neither, the entry has no author."
    ));
}

/// T-B4: configured `entry_required.paths` are named, with the base and the skip trailer rule.
#[test]
fn entry_required_paths_name_the_check_and_the_skip_trailer() {
    let sandbox = Isolated::with_config("entry_required:\n  paths: [\"src/**\"]\n");

    let markdown = sandbox.agents(&["--base", "origin/dev"]);

    assert!(
        markdown.contains("A change to any of these paths needs a new entry: `src/**`."),
        "{markdown}"
    );
    assert!(markdown.contains("logcraft check --base origin/dev"));
    assert!(!markdown.contains("origin/main"), "{markdown}");
    assert!(markdown.contains("`Changelog: skip` trailer"));
    assert!(!markdown.contains("nothing enforces it"));
}

/// T-B4: without `entry_required`, or with no paths, nothing enforces an entry and no trailer is offered.
#[test]
fn without_entry_required_nothing_enforces_an_entry() {
    for config in [None, Some("entry_required: {}\n")] {
        let sandbox = match config {
            Some(config) => Isolated::with_config(config),
            None => Isolated::new(),
        };

        let markdown = sandbox.agents(&[]);

        assert!(
            markdown.contains(
                "This project does not configure `entry_required`, so nothing enforces it."
            ),
            "{config:?}: {markdown}"
        );
        assert!(!markdown.contains("Changelog: skip"), "{config:?}");
    }
}

/// T-B5: `--command` prefixes every printed command, and no bare `logcraft` is left.
#[test]
fn command_prefix_applies_to_every_printed_command() {
    let sandbox = Isolated::with_config(
        "require_author: true\nentry_required:\n  paths: [\"src/**\"]\nversion_files: [package.json]\n",
    );

    let markdown = sandbox.agents(&["--command", "pnpm exec logcraft"]);

    let commands = fenced_lines(&markdown);
    assert!(commands.len() >= 3, "{markdown}");
    for line in commands {
        assert!(line.starts_with("pnpm exec logcraft "), "{line}");
    }
    for line in markdown.lines() {
        assert!(!line.starts_with("logcraft "), "{line}");
        assert!(!line.contains("`logcraft "), "{line}");
    }
}

/// T-B5: a blank `--command` exits 2 and names the flag.
#[test]
fn blank_command_prefix_exits_2_and_names_the_flag() {
    let sandbox = Isolated::new();
    for blank in ["", "   "] {
        let output = sandbox.logcraft(&["agents", "--command", blank]);
        assert_eq!(output.status.code(), Some(2), "{blank:?}");
        assert!(stderr(&output).contains("--command"), "{}", stderr(&output));
        assert!(stdout(&output).is_empty());
    }
}

/// A blank `--base` exits 2 and names the flag, instead of printing `check --base ` with no ref.
#[test]
fn blank_base_exits_2_and_names_the_flag() {
    let sandbox = Isolated::with_config("entry_required:\n  paths: [\"src/**\"]\n");
    for blank in ["", "   "] {
        let output = sandbox.logcraft(&["agents", "--base", blank]);
        assert_eq!(output.status.code(), Some(2), "{blank:?}");
        assert!(stderr(&output).contains("--base"), "{}", stderr(&output));
        assert!(stdout(&output).is_empty());
    }
}

/// T-B6: the changelog path and version files come from the config.
#[test]
fn rules_name_the_configured_changelog_and_version_files() {
    let sandbox =
        Isolated::with_config("changelog_path: docs/HISTORY.md\nversion_files: [package.json]\n");

    let markdown = sandbox.agents(&[]);

    assert!(
        markdown.contains("- Never edit `docs/HISTORY.md` directly."),
        "{markdown}"
    );
    assert!(
        markdown.contains("- Never change the version in `package.json` by hand."),
        "{markdown}"
    );
    assert!(!markdown.contains("CHANGELOG.md"), "{markdown}");
    assert!(!markdown.contains("Cargo.toml"), "{markdown}");
}

/// T-B6: with no version files, the rule names `current_version`, or says bundle only writes the changelog.
#[test]
fn version_rule_without_version_files() {
    let with_current = Isolated::with_config("current_version: \"1.2.0\"\n").agents(&[]);
    assert!(
        with_current.contains(
            "- `logcraft bundle` computes the next version from `current_version` in \
             `.changelogs/config.yml` but does not write it. Change `current_version` only to the \
             version `logcraft bundle` prints after it runs."
        ),
        "{with_current}"
    );

    let neither = Isolated::new().agents(&[]);
    assert!(
        neither.contains(
            "- This project lists no version files and no `current_version`, so `logcraft bundle` \
             needs the version and only writes `CHANGELOG.md`."
        ),
        "{neither}"
    );
}

/// T-B7: a config `agents` cannot use fails with nothing on stdout and the problem on stderr.
#[test]
fn unusable_config_fails_with_empty_stdout() {
    for (config, problem) in [
        ("type_definitions: [\n", "YAML"),
        ("changelog_path: /etc/HISTORY.md\n", "changelog_path"),
    ] {
        let sandbox = Isolated::with_config(config);

        let output = sandbox.logcraft(&["agents"]);

        assert_ne!(output.status.code(), Some(0), "{config:?}");
        assert!(
            stdout(&output).is_empty(),
            "{config:?}: {}",
            stdout(&output)
        );
        assert!(
            stderr(&output).contains(problem),
            "{config:?}: {}",
            stderr(&output)
        );
    }
}

/// T-B7: the output ends with exactly one newline.
#[test]
fn output_ends_with_one_newline() {
    let markdown = Isolated::new().agents(&[]);
    assert!(markdown.ends_with("\n"), "{markdown:?}");
    assert!(!markdown.ends_with("\n\n"), "{markdown:?}");
}

/// T-B9: `init` points at `logcraft agents`.
#[test]
fn init_points_at_the_agents_command() {
    let sandbox = Isolated::new();

    let output = sandbox.logcraft(&["init"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(
        stdout(&output)
            .lines()
            .any(|line| line.contains("`logcraft agents`")),
        "{}",
        stdout(&output)
    );
}

/// #137 T137-18: every version rule tells an agent how to cut a release candidate and
/// how the final release follows, in terms that work with that project's version source.
#[test]
fn version_rule_names_the_release_candidate_command() {
    let final_release =
        "releases the final version with every entry since the last stable release.";
    for (config, release_candidate) in [
        (
            Some("version_files: [package.json]\n"),
            "For a release candidate, run `logcraft bundle --pre rc`; a plain `logcraft bundle` \
             then releases",
        ),
        (
            Some("current_version: \"1.0.0\"\n"),
            "For a release candidate, run `logcraft bundle --pre rc` and record that version; a \
             plain `logcraft bundle` then releases",
        ),
        (
            None,
            "For a release candidate, run `logcraft bundle 1.0.0-rc.1`; a later \
             `logcraft bundle <VERSION>` releases",
        ),
    ] {
        let sandbox = match config {
            Some(config) => Isolated::with_config(config),
            None => Isolated::new(),
        };

        let markdown = sandbox.agents(&[]);

        assert!(
            markdown.contains(release_candidate),
            "{config:?}: {markdown}"
        );
        assert!(markdown.contains(final_release), "{config:?}: {markdown}");
    }
}

/// A supported first file must not hide a later file that prevents prerelease bundling.
#[test]
fn version_rule_names_the_file_that_prevents_prerelease_bundling() {
    for file in ["pyproject.toml", "src/App.csproj"] {
        let sandbox = Isolated::with_config(&format!("version_files: [package.json, {file}]\n"));
        let markdown = sandbox.agents(&[]);

        assert!(
            markdown.contains(&format!("`{file}` does not support prerelease writes")),
            "{markdown}"
        );
        assert!(!markdown.contains("bundle --pre"), "{markdown}");
    }
}
