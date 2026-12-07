//! The website's docs pages hold the binary's own output in generated regions, so the
//! reference cannot drift from the code. ADR-020 D4.
//!
//! A region is fenced in a page under `website/src/content/docs/docs/`:
//!
//! ```text
//! <!-- generated:start cli-help:gen -->
//! …
//! <!-- generated:end -->
//! ```
//!
//! Kinds:
//!
//! - `cli-help:<command>`: verbatim `logcraft <command> --help`; `cli-help:logcraft` is
//!   `logcraft --help`. Every command in `logcraft --help` needs a page with this region.
//! - `cli-options:<command>`: the arguments and options of that help as a table.
//! - `cli-commands`: the `Commands:` list of `logcraft --help` as a table linking to each
//!   command's page. Links are relative to `/docs/reference/cli/`.
//! - `agents:<config>`: a config from [`agents_config`] and what `logcraft agents` prints for it.
//! - `schema:entry`, `schema:config`: the key table of `schemas/<name>.schema.json`.
//!
//! `LOGCRAFT_BLESS_DOCS=1 cargo test --test website_reference` (`make docs-reference`)
//! rewrites every region. Nothing in a region depends on the crate version, so `bundle`
//! bumping `Cargo.toml` does not stale the pages.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde_json::Value;
use serial_test::serial;
use tempfile::TempDir;

const BLESS_VAR: &str = "LOGCRAFT_BLESS_DOCS";
const DOCS_DIR: &str = "website/src/content/docs/docs";
const START: &str = "<!-- generated:start ";
const START_CLOSE: &str = " -->";
const END: &str = "<!-- generated:end -->";
const BLESS_HINT: &str = "Run `make docs-reference` (LOGCRAFT_BLESS_DOCS=1 cargo test --test \
                          website_reference) and commit the result.";

/// The configs `agents:<config>` regions render, as `.changelogs/config.yml` content.
/// `None` means the file `logcraft init` writes.
fn agents_config(name: &str) -> Option<Option<&'static str>> {
    match name {
        "init" => Some(None),
        "demo" => Some(Some(
            "version_files: [package.json]\nentry_required:\n  paths: ['src/**', 'package.json']\n",
        )),
        _ => None,
    }
}

const AGENTS_CONFIGS: &str = "init, demo";

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn blessing() -> bool {
    std::env::var(BLESS_VAR).as_deref() == Ok("1")
}

/// Runs logcraft in `dir` with no inherited environment besides `PATH`; must exit 0.
fn logcraft(args: &[&str], dir: &Path) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_logcraft"))
        .args(args)
        .env_clear()
        .env("PATH", std::env::var("PATH").unwrap_or_default())
        .current_dir(dir)
        .stdin(Stdio::null())
        .output()
        .expect("spawn logcraft");
    assert!(
        output.status.success(),
        "`logcraft {}` failed: {}",
        args.join(" "),
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).expect("stdout is UTF-8")
}

fn help(command: &str) -> String {
    if command == "logcraft" {
        logcraft(&["--help"], root())
    } else {
        logcraft(&[command, "--help"], root())
    }
}

/// The lines of `section` (such as `Options:`) in clap help, up to the next blank line.
fn help_section<'a>(help: &'a str, section: &str) -> Vec<&'a str> {
    help.lines()
        .skip_while(|line| *line != section)
        .skip(1)
        .take_while(|line| !line.trim().is_empty())
        .collect()
}

/// `(spec, description)` of an indented clap help row such as `  --keep  Keep entry files`.
fn help_row(line: &str) -> Result<(&str, &str), String> {
    let trimmed = line.trim_start();
    if line.len() == trimmed.len() {
        return Err(format!("unexpected help line, not indented: {line:?}"));
    }
    match trimmed.split_once("  ") {
        Some((spec, description)) => Ok((spec.trim(), description.trim())),
        None => Err(format!("unexpected help line, no description: {line:?}")),
    }
}

/// Every command `logcraft --help` lists, with its description. Clap's own `help` is not one.
fn commands() -> Vec<(String, String)> {
    help_section(&help("logcraft"), "Commands:")
        .into_iter()
        .map(|line| help_row(line).expect("parse `logcraft --help` Commands:"))
        .filter(|(name, _)| *name != "help")
        .map(|(name, about)| (name.to_string(), about.to_string()))
        .collect()
}

/// A fenced code block whose fence is longer than any backtick run inside `body`.
fn fenced(lang: &str, body: &str) -> String {
    let longest = body.split(|c| c != '`').map(str::len).max().unwrap_or(0);
    let fence = "`".repeat(longest.max(2) + 1);
    let body = body.trim_end_matches('\n');
    format!("{fence}{lang}\n{body}\n{fence}\n")
}

fn cell(text: &str) -> String {
    text.replace('|', "\\|").replace('\n', " ")
}

fn table(header: &[&str], rows: &[Vec<String>]) -> String {
    let mut lines = vec![
        format!("| {} |", header.join(" | ")),
        format!("|{}", " --- |".repeat(header.len())),
    ];
    for row in rows {
        let cells: Vec<String> = row.iter().map(|text| cell(text)).collect();
        lines.push(format!("| {} |", cells.join(" | ")));
    }
    lines.join("\n") + "\n"
}

/// `a`, `a or b`, `a, b, or c`.
fn or_list(items: &[String]) -> String {
    match items {
        [] => String::new(),
        [one] => one.clone(),
        [a, b] => format!("{a} or {b}"),
        [rest @ .., last] => format!("{}, or {last}", rest.join(", ")),
    }
}

fn cli_commands() -> String {
    let rows: Vec<Vec<String>> = commands()
        .into_iter()
        .map(|(name, about)| vec![format!("[`logcraft {name}`]({name}/)"), about])
        .collect();
    table(&["Command", "What it does"], &rows)
}

fn cli_help(command: &str) -> String {
    fenced("text", &help(command))
}

/// Strips a trailing `[label: value]` from a clap description.
fn take_bracket(description: &mut String, label: &str) -> Option<String> {
    let open = format!("[{label}: ");
    let start = description.rfind(&open)?;
    if !description.ends_with(']') {
        return None;
    }
    let value = description[start + open.len()..description.len() - 1].to_string();
    description.truncate(start);
    *description = description.trim_end().to_string();
    Some(value)
}

/// One table row per argument and option of `logcraft <command> --help`.
fn cli_options(command: &str) -> Result<String, String> {
    let help = help(command);
    let mut rows = vec![];
    for (section, positional) in [("Arguments:", true), ("Options:", false)] {
        for line in help_section(&help, section) {
            let (spec, description) = help_row(line)?;
            let mut description = description.to_string();
            let possible = take_bracket(&mut description, "possible values");
            let default = take_bracket(&mut description, "default");
            let (name, value) = if positional {
                (format!("`{spec}`"), "—".to_string())
            } else {
                let (flags, placeholder) = match spec.split_once(' ') {
                    Some((flags, placeholder)) if placeholder.starts_with('<') => {
                        (flags, Some(placeholder))
                    }
                    _ => (spec, None),
                };
                let names: Vec<String> = flags.split(", ").map(|f| format!("`{f}`")).collect();
                let value = match (possible, placeholder) {
                    (Some(values), _) => {
                        let values: Vec<String> =
                            values.split(", ").map(|v| format!("`{v}`")).collect();
                        or_list(&values)
                    }
                    (None, Some(placeholder)) => format!("`{placeholder}`"),
                    (None, None) => "—".to_string(),
                };
                (names.join(", "), value)
            };
            let default = default.map_or("—".to_string(), |d| format!("`{d}`"));
            rows.push(vec![name, value, default, description]);
        }
    }
    if rows.is_empty() {
        return Err(format!(
            "`logcraft {command} --help` has no Options: section"
        ));
    }
    Ok(table(&["Name", "Value", "Default", "Description"], &rows))
}

fn agents(config_name: &str) -> Result<String, String> {
    let Some(config) = agents_config(config_name) else {
        return Err(format!(
            "no agents config named `{config_name}`; known: {AGENTS_CONFIGS}"
        ));
    };
    let project = TempDir::new().expect("tempdir");
    logcraft(&["init"], project.path());
    let config_path = project.path().join(".changelogs/config.yml");
    if let Some(config) = config {
        fs::write(&config_path, config).expect("write config.yml");
    }
    let written = fs::read_to_string(&config_path).expect("read config.yml");
    // The modeline names the crate version; leave it out so a release does not stale the page.
    let shown: String = written
        .lines()
        .filter(|line| !line.starts_with("# yaml-language-server:"))
        .map(|line| format!("{line}\n"))
        .collect();
    let printed = logcraft(&["agents"], project.path());
    Ok(format!(
        "{}\n{}",
        fenced("yaml", &format!("# .changelogs/config.yml\n{shown}")),
        fenced("markdown", &printed)
    ))
}

/// Follows `$ref` into `$defs`.
fn resolve<'a>(node: &'a Value, schema: &'a Value) -> &'a Value {
    match node.get("$ref").and_then(Value::as_str) {
        Some(reference) => {
            let name = reference
                .strip_prefix("#/$defs/")
                .unwrap_or_else(|| panic!("unsupported $ref {reference}"));
            &schema["$defs"][name]
        }
        None => node,
    }
}

/// The alternatives a node accepts: JSON types, or `` `value` `` for an enum.
fn alternatives(node: &Value, schema: &Value) -> Vec<String> {
    let node = resolve(node, schema);
    if let Some(any_of) = node.get("anyOf").and_then(Value::as_array) {
        return any_of
            .iter()
            .flat_map(|branch| alternatives(branch, schema))
            .collect();
    }
    if let Some(values) = node.get("enum").and_then(Value::as_array) {
        return values
            .iter()
            .map(|value| format!("`{}`", value.as_str().unwrap_or_default()))
            .collect();
    }
    let names: Vec<&str> = match node.get("type") {
        Some(Value::String(name)) => vec![name.as_str()],
        Some(Value::Array(names)) => names.iter().filter_map(Value::as_str).collect(),
        _ => vec![],
    };
    names
        .into_iter()
        .map(|name| match name {
            "array" => {
                let items = or_list(&alternatives(&node["items"], schema));
                format!("array of {items}")
            }
            other => other.to_string(),
        })
        .collect()
}

/// The object a property holds, through `$ref` and `anyOf`, when it has its own keys.
fn object_with_properties<'a>(node: &'a Value, schema: &'a Value) -> Option<&'a Value> {
    let node = resolve(node, schema);
    if node.get("properties").is_some() {
        return Some(node);
    }
    node.get("anyOf")?
        .as_array()?
        .iter()
        .find_map(|branch| object_with_properties(branch, schema))
}

struct KeyRow {
    key: String,
    types: String,
    required: bool,
    default: Option<String>,
    deprecated: bool,
    description: String,
}

/// Rows for `object`'s properties, nested objects after their parent as `parent.child`
/// and map values as `parent.*.child`. Required keys first, in schema order; then the rest.
fn key_rows(object: &Value, schema: &Value, prefix: &str, rows: &mut Vec<KeyRow>) {
    let required: Vec<&str> = object
        .get("required")
        .and_then(Value::as_array)
        .map(|keys| keys.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default();
    let Some(properties) = object.get("properties").and_then(Value::as_object) else {
        return;
    };
    let mut names: Vec<&String> = properties.keys().collect();
    names.sort_by_key(|name| {
        let position = required.iter().position(|r| r == name);
        (position.is_none(), position, (*name).clone())
    });
    for name in names {
        let node = &properties[name.as_str()];
        let key = format!("{prefix}{name}");
        let description = node
            .get("description")
            .or_else(|| resolve(node, schema).get("description"))
            .and_then(Value::as_str)
            .unwrap_or_default()
            .replace("\n\n", " ");
        rows.push(KeyRow {
            key: key.clone(),
            types: or_list(&alternatives(node, schema)),
            required: required.contains(&name.as_str()),
            default: node.get("default").map(|value| value.to_string()),
            deprecated: node.get("deprecated") == Some(&Value::Bool(true)),
            description,
        });
        if let Some(nested) = object_with_properties(node, schema) {
            key_rows(nested, schema, &format!("{key}."), rows);
        }
        if let Some(values) = node.get("additionalProperties").filter(|v| v.is_object()) {
            if let Some(nested) = object_with_properties(values, schema) {
                key_rows(nested, schema, &format!("{key}.*."), rows);
            }
        }
    }
}

fn schema_table(name: &str) -> Result<String, String> {
    let path = root().join("schemas").join(format!("{name}.schema.json"));
    let text =
        fs::read_to_string(&path).map_err(|err| format!("read {}: {err}", path.display()))?;
    let schema: Value = serde_json::from_str(&text).map_err(|err| format!("parse: {err}"))?;
    let mut rows = vec![];
    key_rows(&schema, &schema, "", &mut rows);
    // Deprecated keys last, each group keeping its order.
    rows.sort_by_key(|row| row.deprecated);
    let with_required = schema.get("required").is_some();
    let with_default = rows.iter().any(|row| row.default.is_some());
    let mut header = vec!["Key", "Type"];
    if with_required {
        header.push("Required");
    }
    if with_default {
        header.push("Default");
    }
    header.push("Description");
    let rows: Vec<Vec<String>> = rows
        .into_iter()
        .map(|row| {
            let mut cells = vec![format!("`{}`", row.key), row.types];
            if with_required {
                cells.push(if row.required { "yes" } else { "no" }.to_string());
            }
            if with_default {
                cells.push(row.default.map_or("—".to_string(), |d| format!("`{d}`")));
            }
            let deprecated = if row.deprecated {
                "**Deprecated.** "
            } else {
                ""
            };
            cells.push(format!("{deprecated}{}", row.description));
            cells
        })
        .collect();
    Ok(table(&header, &rows))
}

/// Where a region's content comes from, for failure messages.
fn source_of(kind: &str) -> String {
    match kind.split_once(':') {
        Some(("cli-help", "logcraft")) => "`logcraft --help`".into(),
        Some(("cli-help" | "cli-options", command)) => format!("`logcraft {command} --help`"),
        Some(("agents", config)) => format!("`logcraft agents` for the `{config}` config"),
        Some(("schema", name)) => format!("schemas/{name}.schema.json"),
        _ if kind == "cli-commands" => "the Commands: list of `logcraft --help`".into(),
        _ => format!("`{kind}`"),
    }
}

/// The region body for `kind`, blank lines around it so Markdown sees separate blocks.
fn render(kind: &str, commands: &BTreeSet<String>) -> Result<String, String> {
    let known_command = |command: &str| {
        if command == "logcraft" || commands.contains(command) {
            Ok(())
        } else {
            Err(format!("`logcraft --help` lists no command `{command}`"))
        }
    };
    let body = match kind.split_once(':') {
        None if kind == "cli-commands" => cli_commands(),
        Some(("cli-help", command)) => {
            known_command(command)?;
            cli_help(command)
        }
        Some(("cli-options", command)) => {
            known_command(command)?;
            cli_options(command)?
        }
        Some(("agents", config)) => agents(config)?,
        Some(("schema", name @ ("entry" | "config"))) => schema_table(name)?,
        _ => {
            return Err(format!(
                "unknown region kind `{kind}`; known: cli-help:<command>, \
                 cli-options:<command>, cli-commands, agents:<config>, schema:entry, schema:config"
            ))
        }
    };
    Ok(format!("\n{body}\n"))
}

struct Region {
    kind: String,
    /// 1-based line of the start marker.
    line: usize,
    /// Byte range of the text between the marker lines.
    body: std::ops::Range<usize>,
}

/// Every generated region in `text`. Err names the line of a malformed marker.
fn regions(text: &str) -> Result<Vec<Region>, String> {
    let mut found = vec![];
    let mut open: Option<(String, usize, usize)> = None;
    let mut offset = 0;
    for (index, line) in text.split_inclusive('\n').enumerate() {
        let number = index + 1;
        let content = line.trim_end();
        if let Some(rest) = content.strip_prefix(START) {
            let Some(kind) = rest.strip_suffix(START_CLOSE) else {
                return Err(format!(
                    "line {number}: start marker does not end with `-->`"
                ));
            };
            if let Some((kind, start_line, _)) = &open {
                return Err(format!(
                    "line {number}: region `{kind}` from line {start_line} has no `{END}` \
                     before the next start marker"
                ));
            }
            open = Some((kind.trim().to_string(), number, offset + line.len()));
        } else if content == END {
            let Some((kind, start_line, body_start)) = open.take() else {
                return Err(format!("line {number}: `{END}` without a start marker"));
            };
            found.push(Region {
                kind,
                line: start_line,
                body: body_start..offset,
            });
        }
        offset += line.len();
    }
    match open {
        Some((kind, line, _)) => Err(format!("line {line}: region `{kind}` has no `{END}`")),
        None => Ok(found),
    }
}

/// Every Markdown page under the docs collection, sorted.
fn pages() -> Vec<PathBuf> {
    fn walk(dir: &Path, found: &mut Vec<PathBuf>) {
        for entry in fs::read_dir(dir).unwrap_or_else(|err| panic!("read {}: {err}", dir.display()))
        {
            let path = entry.expect("dir entry").path();
            if path.is_dir() {
                walk(&path, found);
            } else if path.extension().and_then(|e| e.to_str()) == Some("md") {
                found.push(path);
            }
        }
    }
    let mut found = vec![];
    walk(&root().join(DOCS_DIR), &mut found);
    found.sort();
    assert!(!found.is_empty(), "no docs pages under {DOCS_DIR}");
    found
}

fn relative(path: &Path) -> String {
    path.strip_prefix(root())
        .unwrap_or(path)
        .display()
        .to_string()
}

/// The first line where `page` and `generated` differ, for the failure message.
fn first_difference(page: &str, generated: &str) -> String {
    let mut page_lines = page.lines();
    let mut generated_lines = generated.lines();
    for number in 1.. {
        match (page_lines.next(), generated_lines.next()) {
            (None, None) => break,
            (a, b) if a == b => continue,
            (a, b) => {
                return format!(
                    "first difference at line {number} of the region:\n    page:      {}\n    generated: {}",
                    a.map_or("<end of region>".to_string(), |l| format!("{l:?}")),
                    b.map_or("<end of region>".to_string(), |l| format!("{l:?}")),
                )
            }
        }
    }
    "the regions differ only in line endings".into()
}

/// T-W1: each generated region equals what the binary prints or the schema says today.
/// With `LOGCRAFT_BLESS_DOCS=1`, rewrite the regions instead.
#[test]
#[serial]
fn generated_regions_match_the_binary_and_the_schemas() {
    let bless = blessing();
    let commands: BTreeSet<String> = commands().into_iter().map(|(name, _)| name).collect();
    let mut rendered: BTreeMap<String, Result<String, String>> = BTreeMap::new();
    let mut failures = vec![];
    let mut regions_seen = 0;

    for page in pages() {
        let name = relative(&page);
        let text = fs::read_to_string(&page).expect("read page");
        let found = match regions(&text) {
            Ok(found) => found,
            Err(message) => {
                failures.push(format!("{name}: {message}"));
                continue;
            }
        };
        regions_seen += found.len();
        let mut updated = text.clone();
        // Back to front, so earlier byte ranges stay valid while rewriting.
        for region in found.iter().rev() {
            let generated = rendered
                .entry(region.kind.clone())
                .or_insert_with(|| render(&region.kind, &commands));
            let generated: &str = match generated {
                Ok(generated) => generated.as_str(),
                Err(message) => {
                    failures.push(format!(
                        "{name}:{}: region `{}`: {message}",
                        region.line, region.kind
                    ));
                    continue;
                }
            };
            let current = &text[region.body.clone()];
            if current == generated {
                continue;
            }
            if bless {
                updated.replace_range(region.body.clone(), generated);
            } else {
                failures.push(format!(
                    "{name}:{}: region `{}` does not match {}.\n  {}\n  {BLESS_HINT}",
                    region.line,
                    region.kind,
                    source_of(&region.kind),
                    first_difference(current, generated),
                ));
            }
        }
        if bless && updated != text {
            fs::write(&page, updated).expect("write page");
        }
    }

    assert!(regions_seen > 0, "no generated regions under {DOCS_DIR}");
    assert!(
        failures.is_empty(),
        "{} generated docs region(s) are wrong:\n\n{}",
        failures.len(),
        failures.join("\n\n")
    );
}

/// T-W2: a command `logcraft --help` lists cannot ship without a reference page.
#[test]
#[serial]
fn every_command_in_help_has_a_reference_page() {
    let mut documented = BTreeSet::new();
    for page in pages() {
        let text = fs::read_to_string(&page).expect("read page");
        for region in regions(&text).unwrap_or_default() {
            if let Some(command) = region.kind.strip_prefix("cli-help:") {
                documented.insert(command.to_string());
            }
        }
    }
    let missing: Vec<String> = commands()
        .into_iter()
        .map(|(name, _)| name)
        .filter(|name| !documented.contains(name))
        .collect();
    assert!(
        missing.is_empty(),
        "these commands have no docs page: {}. For each, add a page \
         {DOCS_DIR}/reference/cli/<command>.md containing\n\
         <!-- generated:start cli-help:<command> -->\n<!-- generated:end -->\n\
         then fill it: {BLESS_HINT}",
        missing
            .iter()
            .map(|name| format!("`logcraft {name}`"))
            .collect::<Vec<_>>()
            .join(", ")
    );
}
