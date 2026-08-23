use toml_edit::{DocumentMut, Item};

use super::toml_field::{parse, read, replace};

const PEP_621: &str = "project.version";
const POETRY: &str = "tool.poetry.version";

pub(super) fn extract(source: &str) -> Result<String, String> {
    version(&parse(source)?)
}

pub(super) fn splice(source: &str, next: &str) -> Result<String, String> {
    let mut doc = parse(source)?;
    // Validate first: a file whose two declarations disagree must not be half-written.
    version(&doc)?;
    if let Some(item) = pep621_mut(&mut doc) {
        replace(item, PEP_621, next)?;
    }
    if let Some(item) = poetry_mut(&mut doc) {
        replace(item, POETRY, next)?;
    }
    Ok(doc.to_string())
}

/// PEP-621 and Poetry may both declare a version. When both are present they
/// must agree, because the package has exactly one version.
fn version(doc: &DocumentMut) -> Result<String, String> {
    if is_dynamic(doc) {
        return Err("project.version is dynamic; the build backend owns it".into());
    }
    let pep621 = pep621(doc).map(|item| read(item, PEP_621)).transpose()?;
    let poetry = poetry(doc).map(|item| read(item, POETRY)).transpose()?;
    match (pep621, poetry) {
        (Some(from_pep621), Some(from_poetry)) if from_pep621 != from_poetry => Err(format!(
            "{PEP_621} is {from_pep621} but {POETRY} is {from_poetry}"
        )),
        (Some(found), _) | (None, Some(found)) => Ok(found),
        (None, None) => Err(format!("no {PEP_621} or {POETRY}")),
    }
}

fn is_dynamic(doc: &DocumentMut) -> bool {
    doc.get("project")
        .and_then(|project| project.as_table_like()?.get("dynamic"))
        .and_then(Item::as_array)
        .is_some_and(|fields| fields.iter().any(|field| field.as_str() == Some("version")))
}

fn pep621(doc: &DocumentMut) -> Option<&Item> {
    doc.get("project")?.as_table_like()?.get("version")
}

fn pep621_mut(doc: &mut DocumentMut) -> Option<&mut Item> {
    doc.get_mut("project")?
        .as_table_like_mut()?
        .get_mut("version")
}

fn poetry(doc: &DocumentMut) -> Option<&Item> {
    doc.get("tool")?
        .as_table_like()?
        .get("poetry")?
        .as_table_like()?
        .get("version")
}

fn poetry_mut(doc: &mut DocumentMut) -> Option<&mut Item> {
    doc.get_mut("tool")?
        .as_table_like_mut()?
        .get_mut("poetry")?
        .as_table_like_mut()?
        .get_mut("version")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extract_reads_pep_621_version() {
        let source = "[project]\nname = \"foo\"\nversion = \"1.4.2\"\n";
        assert_eq!(extract(source).unwrap(), "1.4.2");
    }

    #[test]
    fn extract_reads_poetry_version() {
        let source = "[tool.poetry]\nname = \"foo\"\nversion = \"0.3.1\"\n";
        assert_eq!(extract(source).unwrap(), "0.3.1");
    }

    #[test]
    fn extract_accepts_both_declarations_when_they_agree() {
        let source = "[project]\nversion = \"1.0.0\"\n\n[tool.poetry]\nversion = \"1.0.0\"\n";
        assert_eq!(extract(source).unwrap(), "1.0.0");
    }

    #[test]
    fn extract_rejects_disagreeing_declarations() {
        let source = "[project]\nversion = \"1.0.0\"\n\n[tool.poetry]\nversion = \"2.0.0\"\n";
        let err = extract(source).unwrap_err();
        assert!(err.contains("1.0.0"), "error should quote both, got: {err}");
        assert!(err.contains("2.0.0"), "error should quote both, got: {err}");
    }

    #[test]
    fn extract_rejects_a_dynamic_version() {
        let source = "[project]\nname = \"foo\"\ndynamic = [\"version\"]\n";
        let err = extract(source).unwrap_err();
        assert!(err.contains("dynamic"), "got: {err}");
    }

    #[test]
    fn extract_ignores_dynamic_fields_other_than_version() {
        let source = "[project]\nversion = \"1.0.0\"\ndynamic = [\"readme\"]\n";
        assert_eq!(extract(source).unwrap(), "1.0.0");
    }

    #[test]
    fn extract_without_any_version_names_both_fields() {
        let err = extract("[project]\nname = \"foo\"\n").unwrap_err();
        assert!(err.contains(PEP_621), "got: {err}");
        assert!(err.contains(POETRY), "got: {err}");
    }

    #[test]
    fn splice_preserves_comments_and_neighbouring_keys() {
        let source =
            "[project]\nname = \"foo\"\nversion = \"1.0.0\" # bumped by logcraft\nrequires-python = \">=3.9\"\n";
        let after = splice(source, "1.1.0").unwrap();
        assert!(
            after.contains("version = \"1.1.0\" # bumped by logcraft"),
            "got: {after}"
        );
        assert!(after.contains("requires-python = \">=3.9\""));
    }

    #[test]
    fn splice_updates_both_declarations() {
        let source = "[project]\nversion = \"1.0.0\"\n\n[tool.poetry]\nversion = \"1.0.0\"\n";
        let after = splice(source, "1.1.0").unwrap();
        assert_eq!(
            after.matches("1.1.0").count(),
            2,
            "both declarations must move together, got: {after}"
        );
    }

    #[test]
    fn splice_refuses_to_write_disagreeing_declarations() {
        let source = "[project]\nversion = \"1.0.0\"\n\n[tool.poetry]\nversion = \"2.0.0\"\n";
        assert!(splice(source, "3.0.0").is_err());
    }

    #[test]
    fn splice_leaves_dependency_versions_alone() {
        let source =
            "[project]\nversion = \"1.0.0\"\n\n[tool.poetry.dependencies]\nrequests = \"2.31.0\"\n";
        let after = splice(source, "1.1.0").unwrap();
        assert!(after.contains("requests = \"2.31.0\""), "got: {after}");
    }
}
