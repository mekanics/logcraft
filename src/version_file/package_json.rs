use std::ops::Range;

pub(super) fn extract(source: &str) -> Result<String, String> {
    let json: serde_json::Value =
        serde_json::from_str(source).map_err(|err| format!("invalid JSON: {err}"))?;
    let version = json
        .get("version")
        .ok_or_else(|| "no top-level version field".to_string())?
        .as_str()
        .ok_or_else(|| "version is not a string".to_string())?
        .to_owned();
    // The write path edits bytes rather than re-serializing, so refuse now if it
    // could not find the field this read just accepted.
    version_span(source).ok_or_else(|| "version field could not be located".to_string())?;
    Ok(version)
}

pub(super) fn splice(source: &str, next: &str) -> Result<String, String> {
    extract(source)?;
    let span =
        version_span(source).ok_or_else(|| "version field could not be located".to_string())?;
    let mut out = source.to_owned();
    out.replace_range(span, next);
    Ok(out)
}

/// Byte range of the top-level `"version"` value. Depth-aware so a nested
/// `version` — a dependency's, say — is never mistaken for the manifest's own.
fn version_span(source: &str) -> Option<Range<usize>> {
    let bytes = source.as_bytes();
    let mut depth = 0usize;
    let mut i = 0usize;

    while i < bytes.len() {
        match bytes[i] {
            b'{' | b'[' => {
                depth += 1;
                i += 1;
            }
            b'}' | b']' => {
                depth = depth.checked_sub(1)?;
                i += 1;
            }
            b'"' => {
                let (text, after_key) = string_at(bytes, i)?;
                i = after_key;
                if depth != 1 || text != "version" {
                    continue;
                }
                let colon = skip_whitespace(bytes, i);
                // A string followed by anything else is a value, not a key.
                if bytes.get(colon) != Some(&b':') {
                    continue;
                }
                let open = skip_whitespace(bytes, colon + 1);
                if bytes.get(open) != Some(&b'"') {
                    return None;
                }
                let (_, after_value) = string_at(bytes, open)?;
                return Some(open + 1..after_value - 1);
            }
            _ => i += 1,
        }
    }
    None
}

/// Raw contents of the string opening at `open`, plus the index just past its
/// closing quote.
fn string_at(bytes: &[u8], open: usize) -> Option<(&str, usize)> {
    let mut i = open + 1;
    while i < bytes.len() {
        match bytes[i] {
            b'\\' => i += 2,
            b'"' => return Some((std::str::from_utf8(&bytes[open + 1..i]).ok()?, i + 1)),
            _ => i += 1,
        }
    }
    None
}

fn skip_whitespace(bytes: &[u8], from: usize) -> usize {
    let mut i = from;
    while i < bytes.len() && bytes[i].is_ascii_whitespace() {
        i += 1;
    }
    i
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extract_reads_the_top_level_version() {
        assert_eq!(
            extract(r#"{"name":"foo","version":"2.0.0"}"#).unwrap(),
            "2.0.0"
        );
    }

    #[test]
    fn extract_ignores_a_nested_version_declared_first() {
        let source = r#"{"dependencies":{"foo":{"version":"9.9.9"}},"version":"1.0.0"}"#;
        assert_eq!(
            extract(source).unwrap(),
            "1.0.0",
            "a dependency's version must never be read as the package's"
        );
    }

    #[test]
    fn extract_ignores_a_value_that_happens_to_be_version() {
        let source = r#"{"main":"version","version":"1.0.0"}"#;
        assert_eq!(extract(source).unwrap(), "1.0.0");
    }

    #[test]
    fn extract_rejects_invalid_json() {
        let err = extract("{\"version\":").unwrap_err();
        assert!(err.contains("invalid JSON"), "got: {err}");
    }

    #[test]
    fn extract_without_a_version_says_so() {
        let err = extract(r#"{"name":"foo"}"#).unwrap_err();
        assert!(err.contains("no top-level version"), "got: {err}");
    }

    #[test]
    fn extract_rejects_a_non_string_version() {
        let err = extract(r#"{"version":1}"#).unwrap_err();
        assert!(err.contains("not a string"), "got: {err}");
    }

    #[test]
    fn splice_preserves_tabs_and_neighbouring_keys() {
        let source =
            "{\n\t\"name\": \"foo\",\n\t\"version\": \"1.0.0\",\n\t\"license\": \"MIT\"\n}\n";
        let after = splice(source, "2.0.0").unwrap();
        assert!(after.contains('\t'), "tabs must survive, got: {after}");
        assert!(after.contains("\"version\": \"2.0.0\""), "got: {after}");
        assert!(after.contains("\"license\": \"MIT\""));
    }

    #[test]
    fn splice_leaves_a_nested_version_alone() {
        let source = r#"{"dependencies":{"foo":{"version":"9.9.9"}},"version":"1.0.0"}"#;
        let after = splice(source, "1.1.0").unwrap();
        assert!(after.contains(r#""version":"9.9.9""#), "got: {after}");
        assert!(after.contains(r#""version":"1.1.0""#), "got: {after}");
    }
}
