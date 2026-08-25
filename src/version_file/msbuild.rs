use std::ops::Range;

use roxmltree::{Document, Node};

pub(super) fn extract(source: &str) -> Result<String, String> {
    let located = locate(source)?;
    for condition in &located.shadowed_by {
        eprintln!(
            "Warning: a conditional PropertyGroup (Condition=\"{condition}\") also sets a version; the unconditional value will be written"
        );
    }
    Ok(located.version)
}

pub(super) fn splice(source: &str, next: &str) -> Result<String, String> {
    let located = locate(source)?;
    let mut spans = located.spans;
    spans.sort_by_key(|span| std::cmp::Reverse(span.start));
    let mut out = source.to_owned();
    for span in spans {
        out.replace_range(span, next);
    }
    Ok(out)
}

#[derive(Debug, PartialEq)]
struct Located {
    version: String,
    /// Byte ranges of the text nodes to replace — one per authoritative element.
    spans: Vec<Range<usize>>,
    /// Conditions on PropertyGroups that also set a version. Reported, not acted on.
    shadowed_by: Vec<String>,
}

fn locate(source: &str) -> Result<Located, String> {
    let doc = Document::parse(source).map_err(|err| format!("invalid XML: {err}"))?;

    if doc
        .descendants()
        .any(|n| n.is_element() && local_name(n) == "VersionSuffix" && in_property_group(n))
    {
        return Err("VersionSuffix is present; prerelease versions are not supported".into());
    }

    let mut versions: Vec<Hit> = Vec::new();
    let mut prefixes: Vec<Hit> = Vec::new();
    let mut shadowed_by = Vec::new();
    let mut saw_conditional_version = false;
    let mut saw_package_version = false;

    for node in doc.descendants() {
        if !node.is_element() || !in_property_group(node) {
            continue;
        }
        match local_name(node) {
            "PackageVersion" => saw_package_version = true,
            "Version" | "VersionPrefix" => {
                let tag = local_name(node);
                if is_conditional(node) {
                    saw_conditional_version = true;
                    if let Some(condition) = condition_of(node) {
                        shadowed_by.push(condition);
                    }
                    continue;
                }
                let hit = hit(node, tag)?;
                if tag == "Version" {
                    versions.push(hit);
                } else {
                    prefixes.push(hit);
                }
            }
            _ => {}
        }
    }

    if versions.len() > 1 {
        return Err("multiple unconditional Version elements".into());
    }
    if prefixes.len() > 1 {
        return Err("multiple unconditional VersionPrefix elements".into());
    }

    match (versions.pop(), prefixes.pop()) {
        (Some(version), Some(prefix)) if version.value != prefix.value => Err(format!(
            "Version is {} but VersionPrefix is {}",
            version.value, prefix.value
        )),
        (Some(version), Some(prefix)) => Ok(Located {
            version: version.value,
            spans: vec![version.span, prefix.span],
            shadowed_by,
        }),
        (Some(hit), None) | (None, Some(hit)) => Ok(Located {
            version: hit.value,
            spans: vec![hit.span],
            shadowed_by,
        }),
        (None, None) if saw_package_version => {
            Err("PackageVersion is set; declare Version instead".into())
        }
        (None, None) if saw_conditional_version => {
            Err("Version is only declared in a conditional PropertyGroup".into())
        }
        (None, None) => Err("no Version or VersionPrefix".into()),
    }
}

#[derive(Debug)]
struct Hit {
    value: String,
    span: Range<usize>,
}

fn hit(elem: Node<'_, '_>, tag: &str) -> Result<Hit, String> {
    let text = elem
        .children()
        .find(|n| n.is_text())
        .ok_or_else(|| format!("{tag} is empty"))?;
    let raw = text.text().unwrap_or("");
    let value = raw.trim();
    if value.is_empty() {
        return Err(format!("{tag} is empty"));
    }
    Ok(Hit {
        value: value.to_owned(),
        span: text.range(),
    })
}

fn local_name<'a>(node: Node<'a, '_>) -> &'a str {
    node.tag_name().name()
}

fn in_property_group(node: Node<'_, '_>) -> bool {
    node.ancestors()
        .any(|n| n.is_element() && local_name(n) == "PropertyGroup")
}

fn is_conditional(node: Node<'_, '_>) -> bool {
    std::iter::once(node)
        .chain(node.ancestors())
        .any(|n| n.attribute("Condition").is_some())
}

fn condition_of(node: Node<'_, '_>) -> Option<String> {
    std::iter::once(node)
        .chain(node.ancestors())
        .find_map(|n| n.attribute("Condition").map(str::to_owned))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sdk(inner: &str) -> String {
        format!(
            "<Project Sdk=\"Microsoft.NET.Sdk\">\n  <PropertyGroup>\n    {inner}\n  </PropertyGroup>\n</Project>\n"
        )
    }

    #[test]
    fn extract_reads_version() {
        assert_eq!(extract(&sdk("<Version>1.4.2</Version>")).unwrap(), "1.4.2");
    }

    #[test]
    fn extract_reads_version_prefix() {
        assert_eq!(
            extract(&sdk("<VersionPrefix>1.4.2</VersionPrefix>")).unwrap(),
            "1.4.2"
        );
    }

    #[test]
    fn extract_accepts_both_when_they_agree() {
        let source = sdk("<Version>1.0.0</Version>\n    <VersionPrefix>1.0.0</VersionPrefix>");
        assert_eq!(extract(&source).unwrap(), "1.0.0");
    }

    #[test]
    fn extract_rejects_disagreeing_declarations() {
        let source = sdk("<Version>1.0.0</Version>\n    <VersionPrefix>2.0.0</VersionPrefix>");
        let err = extract(&source).unwrap_err();
        assert!(err.contains("1.0.0"), "got: {err}");
        assert!(err.contains("2.0.0"), "got: {err}");
    }

    #[test]
    fn splice_updates_both_spans() {
        let source = sdk("<Version>1.0.0</Version>\n    <VersionPrefix>1.0.0</VersionPrefix>");
        let after = splice(&source, "1.1.0").unwrap();
        assert_eq!(
            after.matches("1.1.0").count(),
            2,
            "both declarations must move together, got: {after}"
        );
        assert!(!after.contains("1.0.0"));
    }

    #[test]
    fn splice_writes_prefix_before_version_in_descending_span_order() {
        let source = sdk("<VersionPrefix>1.0.0</VersionPrefix>\n    <Version>1.0.0</Version>");
        let after = splice(&source, "2.0.0").unwrap();
        assert!(
            after.contains("<VersionPrefix>2.0.0</VersionPrefix>"),
            "got: {after}"
        );
        assert!(after.contains("<Version>2.0.0</Version>"), "got: {after}");
    }

    #[test]
    fn extract_rejects_version_suffix() {
        let source =
            sdk("<VersionPrefix>1.3.0</VersionPrefix>\n    <VersionSuffix>beta.1</VersionSuffix>");
        let err = extract(&source).unwrap_err();
        assert!(err.contains("VersionSuffix"), "got: {err}");
    }

    #[test]
    fn extract_package_version_only_is_a_teaching_error() {
        let err = extract(&sdk("<PackageVersion>1.0.0</PackageVersion>")).unwrap_err();
        assert!(err.contains("PackageVersion"), "got: {err}");
        assert!(err.contains("Version"), "got: {err}");
    }

    #[test]
    fn extract_without_any_version_names_both_fields() {
        let err = extract(&sdk("<TargetFramework>net8.0</TargetFramework>")).unwrap_err();
        assert!(err.contains("Version"), "got: {err}");
        assert!(err.contains("VersionPrefix"), "got: {err}");
    }

    #[test]
    fn extract_rejects_two_unconditional_versions() {
        let source = concat!(
            "<Project Sdk=\"Microsoft.NET.Sdk\">\n",
            "  <PropertyGroup>\n    <Version>1.0.0</Version>\n  </PropertyGroup>\n",
            "  <PropertyGroup>\n    <Version>1.0.0</Version>\n  </PropertyGroup>\n",
            "</Project>\n"
        );
        let err = extract(source).unwrap_err();
        assert!(err.contains("multiple"), "got: {err}");
    }

    #[test]
    fn extract_rejects_two_unconditional_version_prefixes() {
        let source = concat!(
            "<Project Sdk=\"Microsoft.NET.Sdk\">\n",
            "  <PropertyGroup>\n    <VersionPrefix>1.0.0</VersionPrefix>\n  </PropertyGroup>\n",
            "  <PropertyGroup>\n    <VersionPrefix>1.0.0</VersionPrefix>\n  </PropertyGroup>\n",
            "</Project>\n"
        );
        let err = extract(source).unwrap_err();
        assert!(err.contains("multiple"), "got: {err}");
        assert!(err.contains("VersionPrefix"), "got: {err}");
    }

    #[test]
    fn extract_ignores_a_package_reference_child_version() {
        let source = concat!(
            "<Project Sdk=\"Microsoft.NET.Sdk\">\n",
            "  <PropertyGroup>\n    <Version>1.0.0</Version>\n  </PropertyGroup>\n",
            "  <ItemGroup>\n",
            "    <PackageReference Include=\"Newtonsoft.Json\">\n",
            "      <Version>13.0.3</Version>\n",
            "      <PrivateAssets>all</PrivateAssets>\n",
            "    </PackageReference>\n",
            "  </ItemGroup>\n",
            "</Project>\n"
        );
        assert_eq!(extract(source).unwrap(), "1.0.0");
        let after = splice(source, "1.1.0").unwrap();
        assert!(
            after.contains("<Version>1.1.0</Version>"),
            "project version must move, got: {after}"
        );
        assert!(
            after.contains("<Version>13.0.3</Version>"),
            "a PackageReference pin must never be written as the project's, got: {after}"
        );
    }

    #[test]
    fn extract_does_not_read_a_package_reference_version_as_the_project() {
        let source = concat!(
            "<Project Sdk=\"Microsoft.NET.Sdk\">\n",
            "  <PropertyGroup>\n    <TargetFramework>net8.0</TargetFramework>\n  </PropertyGroup>\n",
            "  <ItemGroup>\n",
            "    <PackageReference Include=\"Newtonsoft.Json\">\n",
            "      <Version>13.0.3</Version>\n",
            "    </PackageReference>\n",
            "  </ItemGroup>\n",
            "</Project>\n"
        );
        let err = extract(source).unwrap_err();
        assert!(err.contains("Version"), "got: {err}");
        assert!(
            !err.contains("13.0.3"),
            "a dependency pin must not be reported as the project version, got: {err}"
        );
    }

    #[test]
    fn locate_treats_choose_when_as_conditional() {
        let source = concat!(
            "<Project Sdk=\"Microsoft.NET.Sdk\">\n",
            "  <PropertyGroup>\n    <Version>1.0.0</Version>\n  </PropertyGroup>\n",
            "  <Choose>\n",
            "    <When Condition=\"'$(Configuration)'=='Release'\">\n",
            "      <PropertyGroup>\n        <Version>9.9.9</Version>\n      </PropertyGroup>\n",
            "    </When>\n",
            "  </Choose>\n",
            "</Project>\n"
        );
        let located = locate(source).unwrap();
        assert_eq!(located.version, "1.0.0");
        assert_eq!(located.shadowed_by.len(), 1);
        assert!(
            located.shadowed_by[0].contains("Configuration"),
            "got: {:?}",
            located.shadowed_by
        );
    }

    #[test]
    fn locate_records_a_conditional_version_as_shadowed() {
        let source = concat!(
            "<Project Sdk=\"Microsoft.NET.Sdk\">\n",
            "  <PropertyGroup>\n    <Version>1.0.0</Version>\n  </PropertyGroup>\n",
            "  <PropertyGroup Condition=\"'$(Configuration)'=='Release'\">\n",
            "    <Version>9.9.9</Version>\n",
            "  </PropertyGroup>\n",
            "</Project>\n"
        );
        let located = locate(source).unwrap();
        assert_eq!(located.version, "1.0.0");
        assert_eq!(located.shadowed_by.len(), 1);
        assert!(
            located.shadowed_by[0].contains("Configuration"),
            "got: {:?}",
            located.shadowed_by
        );
    }

    #[test]
    fn locate_ignores_a_conditional_group_with_no_version() {
        let source = concat!(
            "<Project Sdk=\"Microsoft.NET.Sdk\">\n",
            "  <PropertyGroup>\n    <Version>1.0.0</Version>\n  </PropertyGroup>\n",
            "  <PropertyGroup Condition=\"'$(Configuration)'=='Release'\">\n",
            "    <Optimize>true</Optimize>\n",
            "  </PropertyGroup>\n",
            "</Project>\n"
        );
        let located = locate(source).unwrap();
        assert!(
            located.shadowed_by.is_empty(),
            "got: {:?}",
            located.shadowed_by
        );
        assert_eq!(located.version, "1.0.0");
    }

    #[test]
    fn extract_rejects_only_conditional_version() {
        let source = concat!(
            "<Project Sdk=\"Microsoft.NET.Sdk\">\n",
            "  <PropertyGroup Condition=\"'$(Configuration)'=='Release'\">\n",
            "    <Version>1.0.0</Version>\n",
            "  </PropertyGroup>\n",
            "</Project>\n"
        );
        let err = extract(source).unwrap_err();
        assert!(err.contains("conditional"), "got: {err}");
    }

    #[test]
    fn extract_rejects_empty_and_self_closing_version() {
        assert!(extract(&sdk("<Version></Version>"))
            .unwrap_err()
            .contains("empty"));
        assert!(extract(&sdk("<Version/>")).unwrap_err().contains("empty"));
    }

    #[test]
    fn extract_rejects_invalid_xml() {
        let err = extract("<Project><PropertyGroup>").unwrap_err();
        assert!(err.contains("invalid XML"), "got: {err}");
    }

    #[test]
    fn extract_reads_legacy_xmlns() {
        let source = concat!(
            "<Project xmlns=\"http://schemas.microsoft.com/developer/msbuild/2003\">\n",
            "  <PropertyGroup>\n    <Version>1.2.3</Version>\n  </PropertyGroup>\n",
            "</Project>\n"
        );
        assert_eq!(extract(source).unwrap(), "1.2.3");
        let after = splice(source, "1.2.4").unwrap();
        assert!(after.contains("<Version>1.2.4</Version>"), "got: {after}");
        assert!(
            after.contains("http://schemas.microsoft.com/developer/msbuild/2003"),
            "xmlns must survive, got: {after}"
        );
    }

    #[test]
    fn splice_preserves_comments_and_attributes() {
        let source = concat!(
            "<Project Sdk=\"Microsoft.NET.Sdk\">\n",
            "  <PropertyGroup Label=\"Main\">\n",
            "    <Version>1.0.0</Version> <!-- keep me -->\n",
            "    <TargetFramework>net8.0</TargetFramework>\n",
            "  </PropertyGroup>\n",
            "</Project>\n"
        );
        let after = splice(source, "1.1.0").unwrap();
        assert!(after.contains("<!-- keep me -->"), "got: {after}");
        assert!(after.contains("Label=\"Main\""), "got: {after}");
        assert!(after.contains("net8.0"), "got: {after}");
        assert!(after.contains("<Version>1.1.0</Version>"), "got: {after}");
    }

    #[test]
    fn splice_preserves_crlf() {
        let source =
            "<Project>\r\n  <PropertyGroup>\r\n    <Version>1.0.0</Version>\r\n  </PropertyGroup>\r\n</Project>\r\n";
        let after = splice(source, "1.1.0").unwrap();
        assert_eq!(
            after.matches("\r\n").count(),
            source.matches("\r\n").count(),
            "CRLF count must be unchanged, got: {after:?}"
        );
        assert!(after.contains("<Version>1.1.0</Version>"));
    }

    #[test]
    fn splice_preserves_bom() {
        let source =
            "\u{feff}<Project>\n  <PropertyGroup>\n    <Version>1.0.0</Version>\n  </PropertyGroup>\n</Project>\n";
        let after = splice(source, "1.1.0").unwrap();
        assert!(
            after.starts_with('\u{feff}'),
            "BOM must survive, got: {after:?}"
        );
        assert!(after.contains("<Version>1.1.0</Version>"));
    }

    #[test]
    fn extract_reads_a_four_part_version() {
        assert_eq!(
            extract(&sdk("<Version>1.0.0.0</Version>")).unwrap(),
            "1.0.0.0"
        );
    }

    #[test]
    fn splice_replaces_padded_text() {
        let source = sdk("<Version> 1.0.0 </Version>");
        assert_eq!(extract(&source).unwrap(), "1.0.0");
        let after = splice(&source, "1.1.0").unwrap();
        assert!(after.contains("<Version>1.1.0</Version>"), "got: {after}");
    }
}
