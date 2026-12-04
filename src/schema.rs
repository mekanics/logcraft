//! JSON Schemas for entry files and `config.yml`, and the modeline that links a file to one.
//!
//! The schemas are generated from the Rust types in tests only and checked in under
//! `schemas/`. Regenerate them with `make schemas`.

/// Schema for one entry file, at the tag of the binary that wrote the file.
pub const ENTRY_SCHEMA_URL: &str = concat!(
    "https://raw.githubusercontent.com/mekanics/logcraft/v",
    env!("CARGO_PKG_VERSION"),
    "/schemas/entry.schema.json"
);

/// Schema for `.changelogs/config.yml`, at the tag of the binary that wrote the file.
pub const CONFIG_SCHEMA_URL: &str = concat!(
    "https://raw.githubusercontent.com/mekanics/logcraft/v",
    env!("CARGO_PKG_VERSION"),
    "/schemas/config.schema.json"
);

/// The `yaml-language-server` modeline for `url`, newline included. YAML reads it as a comment.
pub fn header_line(url: &str) -> String {
    format!("# yaml-language-server: $schema={url}\n")
}

#[cfg(test)]
pub(crate) fn entry_schema() -> serde_json::Value {
    let mut schema = serde_json::to_value(schemars::schema_for!(crate::entry::Entry))
        .expect("schema serializes");
    unwrap_descriptions(&mut schema);
    schema
}

#[cfg(test)]
pub(crate) fn config_schema() -> serde_json::Value {
    let mut schema = serde_json::to_value(schemars::schema_for!(crate::config::Config))
        .expect("schema serializes");
    unwrap_descriptions(&mut schema);
    let removed = |json_type: &str, description: &str| {
        serde_json::json!({
            "type": json_type,
            "deprecated": true,
            "description": description,
        })
    };
    schema["properties"]["unreleased_dir"] = removed(
        "string",
        "Removed: entries always live in `.changelogs/`. logcraft ignores this key; delete it.",
    );
    schema["$defs"]["TypeDef"]["properties"]["omit"] = removed(
        "boolean",
        "Removed: every pending entry is rendered. logcraft ignores this key; delete it.",
    );
    schema
}

/// Join the wrapped lines of each doc-comment `description` so editors show one paragraph,
/// keeping blank-line paragraph breaks.
#[cfg(test)]
fn unwrap_descriptions(value: &mut serde_json::Value) {
    match value {
        serde_json::Value::Object(map) => {
            for (key, child) in map.iter_mut() {
                match child {
                    serde_json::Value::String(text) if key == "description" => {
                        *text = text
                            .split("\n\n")
                            .map(|paragraph| paragraph.replace('\n', " "))
                            .collect::<Vec<_>>()
                            .join("\n\n");
                    }
                    _ => unwrap_descriptions(child),
                }
            }
        }
        serde_json::Value::Array(items) => items.iter_mut().for_each(unwrap_descriptions),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use jsonschema::error::ValidationErrorKind;
    use serde_json::Value;
    use std::path::{Path, PathBuf};

    const BLESS_VAR: &str = "LOGCRAFT_BLESS_SCHEMAS";

    fn schemas_dir() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("schemas")
    }

    fn render(schema: &Value) -> String {
        let mut text = serde_json::to_string_pretty(schema).expect("schema serializes");
        text.push('\n');
        text
    }

    /// With `LOGCRAFT_BLESS_SCHEMAS=1`, write the schema; otherwise require the file to match.
    fn bless_or_compare(file: &str, schema: &Value) {
        let path = schemas_dir().join(file);
        let generated = render(schema);
        if std::env::var(BLESS_VAR).as_deref() == Ok("1") {
            std::fs::create_dir_all(schemas_dir()).expect("create schemas/");
            std::fs::write(&path, &generated).expect("write schema");
            return;
        }
        let checked_in = std::fs::read_to_string(&path).unwrap_or_default();
        assert!(
            checked_in == generated,
            "schemas/{file} does not match the Rust types. Run `make schemas` and commit the result."
        );
    }

    fn instance(yaml: &str) -> Value {
        let value: serde_yaml::Value = serde_yaml::from_str(yaml).expect("test YAML parses");
        serde_json::to_value(value).expect("YAML converts to JSON")
    }

    /// Every validation error for `yaml`, as `<instance path>: <message>`.
    fn errors(schema: &Value, yaml: &str) -> Vec<String> {
        let validator = jsonschema::validator_for(schema).expect("schema compiles");
        let instance = instance(yaml);
        validator
            .iter_errors(&instance)
            .map(|e| format!("{}: {}", e.instance_path(), e))
            .collect()
    }

    /// The unexpected keys of each `additionalProperties` violation, as `(parent path, key)`,
    /// including those under an `anyOf` such as an optional nested object.
    fn unexpected_keys(schema: &Value, yaml: &str) -> Vec<(String, String)> {
        let validator = jsonschema::validator_for(schema).expect("schema compiles");
        let instance = instance(yaml);
        let mut keys = vec![];
        for error in validator.iter_errors(&instance) {
            collect_unexpected(&error, &mut keys);
        }
        keys
    }

    fn collect_unexpected(
        error: &jsonschema::ValidationError<'_>,
        keys: &mut Vec<(String, String)>,
    ) {
        match error.kind() {
            ValidationErrorKind::AdditionalProperties { unexpected } => {
                for key in unexpected {
                    keys.push((error.instance_path().to_string(), key.clone()));
                }
            }
            ValidationErrorKind::AnyOf { context }
            | ValidationErrorKind::OneOfNotValid { context } => {
                for branch in context {
                    for nested in branch {
                        collect_unexpected(nested, keys);
                    }
                }
            }
            _ => {}
        }
    }

    fn assert_valid(schema: &Value, yaml: &str) {
        let errors = errors(schema, yaml);
        assert!(
            errors.is_empty(),
            "expected valid:\n{yaml}\ngot: {errors:#?}"
        );
    }

    fn assert_invalid(schema: &Value, yaml: &str) {
        assert!(
            !errors(schema, yaml).is_empty(),
            "expected invalid:\n{yaml}"
        );
    }

    const ENTRY: &str = "title: Fix it\ntype: fix\nbump: patch\n";

    /// T-A1: the checked-in entry schema equals the one generated from `Entry`.
    #[test]
    fn checked_in_entry_schema_matches_the_rust_types() {
        bless_or_compare("entry.schema.json", &entry_schema());
    }

    /// T-A1: the checked-in config schema equals the one generated from `Config`.
    #[test]
    fn checked_in_config_schema_matches_the_rust_types() {
        bless_or_compare("config.schema.json", &config_schema());
    }

    /// T-A2: this repo's own `config.yml` and every pending entry validate.
    #[test]
    fn this_repos_changelog_files_validate() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(".changelogs");
        let config = std::fs::read_to_string(dir.join("config.yml")).unwrap();
        assert_valid(&config_schema(), &config);

        let mut checked = 0;
        for file in std::fs::read_dir(&dir).unwrap() {
            let path = file.unwrap().path();
            let name = path.file_name().unwrap().to_str().unwrap();
            if name == "config.yml" || path.extension().and_then(|e| e.to_str()) != Some("yml") {
                continue;
            }
            let content = std::fs::read_to_string(&path).unwrap();
            let errors = errors(&entry_schema(), &content);
            assert!(errors.is_empty(), "{name}: {errors:#?}");
            checked += 1;
        }
        assert!(checked > 0, "expected entries in .changelogs/");
    }

    /// T-A3: a misspelled entry key fails, and the error names it.
    #[test]
    fn entry_with_an_unknown_key_fails_naming_the_key() {
        let schema = entry_schema();
        assert_valid(&schema, ENTRY);
        let yaml = format!("{ENTRY}issue: \"#1\"\n");
        assert_eq!(
            unexpected_keys(&schema, &yaml),
            vec![(String::new(), "issue".to_string())]
        );
    }

    /// T-A3: a misspelled config key fails at the top level and inside nested objects.
    #[test]
    fn config_with_an_unknown_key_fails_naming_the_key() {
        let schema = config_schema();
        assert_valid(&schema, "entry_required:\n  paths: [\"src/**\"]\n");
        assert_eq!(
            unexpected_keys(&schema, "entry_requried:\n  paths: [\"src/**\"]\n"),
            vec![(String::new(), "entry_requried".to_string())]
        );
        assert_eq!(
            unexpected_keys(&schema, "entry_required:\n  path: [\"src/**\"]\n"),
            vec![("/entry_required".to_string(), "path".to_string())]
        );
        assert_eq!(
            unexpected_keys(&schema, "type_definitions:\n  feat:\n    headng: New\n"),
            vec![("/type_definitions/feat".to_string(), "headng".to_string())]
        );
    }

    /// T-A4: the removed keys `unreleased_dir` and `type_definitions.*.omit` still validate.
    #[test]
    fn legacy_config_keys_validate_and_are_deprecated() {
        let schema = config_schema();
        assert_valid(
            &schema,
            "unreleased_dir: x\ntype_definitions:\n  feat:\n    omit: true\n",
        );
        assert_eq!(schema["properties"]["unreleased_dir"]["deprecated"], true);
        assert_eq!(
            schema["$defs"]["TypeDef"]["properties"]["omit"]["deprecated"],
            true
        );
    }

    /// T-A5: what `logcraft check` rejects, the entry schema rejects too.
    #[test]
    fn entry_schema_rejects_a_bad_bump_a_missing_type_and_a_blank_title() {
        let schema = entry_schema();
        assert_valid(&schema, ENTRY);
        assert_invalid(&schema, "title: Fix it\ntype: fix\nbump: huge\n");
        assert_invalid(&schema, "title: Fix it\nbump: patch\n");
        assert_invalid(&schema, "title: \"  \"\ntype: fix\nbump: patch\n");
    }

    /// T-A6: `type` is open: a project-defined custom type validates.
    #[test]
    fn entry_schema_accepts_a_custom_type() {
        assert_valid(
            &entry_schema(),
            "title: Rotate keys\ntype: security\nbump: patch\nauthor: null\nissue_ref: PROJ-1\n",
        );
    }

    /// T-A10: the schemas carry no version, so `bundle` bumping `Cargo.toml` cannot stale them.
    #[test]
    fn generated_schemas_contain_no_crate_version() {
        for schema in [entry_schema(), config_schema()] {
            assert!(
                !render(&schema).contains(env!("CARGO_PKG_VERSION")),
                "a schema must not contain the crate version"
            );
        }
    }
}
