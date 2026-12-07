use toml_edit::{DocumentMut, Item};

use super::toml_field::{parse, read, replace};

/// Which field of a Cargo manifest carries the version being published.
#[derive(Clone, Copy)]
enum Field {
    Package,
    WorkspacePackage,
}

impl Field {
    fn name(self) -> &'static str {
        match self {
            Self::Package => "package.version",
            Self::WorkspacePackage => "workspace.package.version",
        }
    }
}

pub(super) fn extract(source: &str) -> Result<String, String> {
    locate(&parse(source)?).map(|(_, version)| version)
}

pub(super) fn splice(source: &str, next: &str) -> Result<String, String> {
    let mut doc = parse(source)?;
    let (field, _) = locate(&doc)?;
    let item = field_mut(&mut doc, field).ok_or_else(|| format!("{} vanished", field.name()))?;
    replace(item, field.name(), next)?;
    Ok(doc.to_string())
}

/// A crate's own `package.version` wins; a workspace root that carries only
/// `workspace.package.version` publishes that instead.
fn locate(doc: &DocumentMut) -> Result<(Field, String), String> {
    for field in [Field::Package, Field::WorkspacePackage] {
        if let Some(item) = field_ref(doc, field) {
            return read(item, field.name())
                .map_err(|err| format!("{err}; workspace inheritance is not supported"))
                .map(|version| (field, version));
        }
    }
    Err("no package.version or workspace.package.version".into())
}

fn field_ref(doc: &DocumentMut, field: Field) -> Option<&Item> {
    match field {
        Field::Package => doc.get("package")?.as_table_like()?.get("version"),
        Field::WorkspacePackage => doc
            .get("workspace")?
            .as_table_like()?
            .get("package")?
            .as_table_like()?
            .get("version"),
    }
}

fn field_mut(doc: &mut DocumentMut, field: Field) -> Option<&mut Item> {
    match field {
        Field::Package => doc
            .get_mut("package")?
            .as_table_like_mut()?
            .get_mut("version"),
        Field::WorkspacePackage => doc
            .get_mut("workspace")?
            .as_table_like_mut()?
            .get_mut("package")?
            .as_table_like_mut()?
            .get_mut("version"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extract_reads_package_version() {
        let source = "[package]\nname = \"foo\"\nversion = \"1.4.2\"\n";
        assert_eq!(extract(source).unwrap(), "1.4.2");
    }

    #[test]
    fn extract_reads_workspace_package_version() {
        let source = "[workspace]\nmembers = [\"a\"]\n\n[workspace.package]\nversion = \"2.1.0\"\n";
        assert_eq!(extract(source).unwrap(), "2.1.0");
    }

    /// L9: two disagreeing literals must not let `package.version` win silently.
    #[test]
    fn extract_rejects_package_and_workspace_package_that_disagree() {
        let source = "[workspace.package]\nversion = \"2.0.0\"\n\n[package]\nversion = \"1.0.0\"\n";
        assert_eq!(
            extract(source).unwrap_err(),
            "package.version is 1.0.0 but workspace.package.version is 2.0.0; set [package] version.workspace = true to release the workspace version, or remove [workspace.package] version if no member inherits it"
        );
    }

    /// L9: a disagreeing file is never half-written.
    #[test]
    fn splice_rejects_package_and_workspace_package_that_disagree() {
        let source = "[workspace.package]\nversion = \"2.0.0\"\n\n[package]\nversion = \"1.0.0\"\n";
        let err = splice(source, "1.1.0").unwrap_err();
        assert!(err.contains("package.version is 1.0.0"), "got: {err}");
        assert!(
            err.contains("workspace.package.version is 2.0.0"),
            "got: {err}"
        );
    }

    /// L8: equal literals release that version.
    #[test]
    fn extract_reads_package_and_workspace_package_that_agree() {
        let source = "[workspace.package]\nversion = \"1.0.0\"\n\n[package]\nversion = \"1.0.0\"\n";
        assert_eq!(extract(source).unwrap(), "1.0.0");
    }

    /// L8: equal literals are both written, so no member is left behind.
    #[test]
    fn splice_writes_package_and_workspace_package_that_agree() {
        let source = "[workspace]\nmembers = [\"a\"]\n\n[workspace.package]\nversion = \"1.0.0\" # members inherit\n\n[package]\nname = \"root\"\nversion = \"1.0.0\" # the root crate\n";
        let after = splice(source, "1.1.0").unwrap();
        assert!(
            after.contains("version = \"1.1.0\" # members inherit"),
            "got: {after}"
        );
        assert!(
            after.contains("version = \"1.1.0\" # the root crate"),
            "got: {after}"
        );
        assert!(!after.contains("1.0.0"), "got: {after}");
        assert_eq!(extract(&after).unwrap(), "1.1.0");
    }

    /// A root crate that inherits its own version releases the workspace version.
    #[test]
    fn extract_reads_workspace_version_for_a_root_that_inherits_it() {
        let source = "[workspace.package]\nversion = \"2.1.0\"\n\n[package]\nname = \"root\"\nversion.workspace = true\n";
        assert_eq!(extract(source).unwrap(), "2.1.0");
    }

    #[test]
    fn splice_writes_only_workspace_version_for_a_root_that_inherits_it() {
        let source = "[workspace.package]\nversion = \"2.1.0\"\n\n[package]\nname = \"root\"\nversion.workspace = true\n";
        let after = splice(source, "2.2.0").unwrap();
        assert_eq!(
            after,
            "[workspace.package]\nversion = \"2.2.0\"\n\n[package]\nname = \"root\"\nversion.workspace = true\n"
        );
    }

    #[test]
    fn extract_ignores_a_dependency_version_declared_first() {
        let source = "[dependencies.regex]\nversion = \"1.10\"\n\n[package]\nname = \"foo\"\nversion = \"3.0.0\"\n";
        assert_eq!(
            extract(source).unwrap(),
            "3.0.0",
            "a dependency's version must never be read as the package's"
        );
    }

    /// L10: a member manifest must point at the file to list instead.
    #[test]
    fn extract_rejects_a_member_that_inherits_its_version() {
        let source = "[package]\nname = \"foo\"\nversion.workspace = true\n";
        assert_eq!(
            extract(source).unwrap_err(),
            "package.version is inherited from the workspace (version.workspace = true); list the workspace root's Cargo.toml instead"
        );
    }

    #[test]
    fn splice_rejects_a_member_that_inherits_its_version() {
        let source = "[package]\nname = \"foo\"\nversion = { workspace = true }\n";
        let err = splice(source, "1.1.0").unwrap_err();
        assert!(
            err.contains("list the workspace root's Cargo.toml instead"),
            "got: {err}"
        );
    }

    #[test]
    fn extract_without_any_version_names_both_fields() {
        let err = extract("[package]\nname = \"foo\"\n").unwrap_err();
        assert!(err.contains("package.version"), "got: {err}");
        assert!(err.contains("workspace.package.version"), "got: {err}");
    }

    #[test]
    fn extract_rejects_invalid_toml() {
        let err = extract("[package\nname =").unwrap_err();
        assert!(err.contains("invalid TOML"), "got: {err}");
    }

    #[test]
    fn splice_preserves_comments_and_neighbouring_keys() {
        let source =
            "[package]\nname = \"foo\"\nversion = \"1.0.0\" # keep me\nedition = \"2021\"\n";
        let after = splice(source, "1.1.0").unwrap();
        assert!(
            after.contains("version = \"1.1.0\" # keep me"),
            "got: {after}"
        );
        assert!(after.contains("name = \"foo\""));
        assert!(after.contains("edition = \"2021\""));
    }

    #[test]
    fn splice_updates_a_dependency_free_workspace_root() {
        let source = "[workspace.package]\nversion = \"2.1.0\"\n";
        let after = splice(source, "2.2.0").unwrap();
        assert!(after.contains("version = \"2.2.0\""), "got: {after}");
    }

    #[test]
    fn splice_leaves_dependency_versions_alone() {
        let source = "[package]\nversion = \"1.0.0\"\n\n[dependencies.regex]\nversion = \"1.10\"\n";
        let after = splice(source, "1.1.0").unwrap();
        assert!(after.contains("version = \"1.1.0\""), "got: {after}");
        assert!(
            after.contains("version = \"1.10\""),
            "the dependency requirement must be untouched, got: {after}"
        );
    }
}
