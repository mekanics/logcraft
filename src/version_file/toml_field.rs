use toml_edit::{DocumentMut, Item, Value};

pub(super) fn parse(source: &str) -> Result<DocumentMut, String> {
    source
        .parse::<DocumentMut>()
        .map_err(|err| format!("invalid TOML: {err}"))
}

pub(super) fn read(item: &Item, field: &str) -> Result<String, String> {
    item.as_str()
        .map(str::to_owned)
        .ok_or_else(|| format!("{field} is not a version string"))
}

/// Replace a version field's value, keeping its surrounding whitespace and comments.
pub(super) fn replace(item: &mut Item, field: &str, next: &str) -> Result<(), String> {
    let Item::Value(existing) = item else {
        return Err(format!("{field} is not a version string"));
    };
    if !existing.is_str() {
        return Err(format!("{field} is not a version string"));
    }
    let decor = existing.decor().clone();
    *existing = Value::from(next);
    *existing.decor_mut() = decor;
    Ok(())
}
