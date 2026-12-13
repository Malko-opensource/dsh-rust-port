use serde_json::{Map, Value};
pub(super) const PROFILE_DEPENDENCY_FIELDS: &[&str] = &["dependencies", "peerDependencies", "optionalDependencies"];
static LANGUAGE_ID: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| regex::Regex::new("^[A-Za-z]{2,8}(?:-[A-Za-z0-9]{1,8})*$").expect("generated language pattern"));
pub(super) fn is_language_id(value: &str) -> bool { LANGUAGE_ID.is_match(value) }
pub(super) fn fields(specifier: &str) -> [(&'static str, &'static str, &str); 2] {
    [("title", "name", specifier), ("description", "description", "")]
}
pub(super) fn localized_text(field: &str, dictionaries: &[(String, Map<String, Value>)], fallback: Option<&str>, final_fallback: &str) -> Option<Value> {
    let mut entries = dictionaries.iter().filter_map(|(language, fields)| fields.get(field).map(|value| (language.clone(), value.clone()))).peekable();
    if entries.peek().is_none() { return fallback.map(Value::from); }
    let mut result = Map::new();
    result.insert("en".into(), fallback.unwrap_or(final_fallback).into());
    result.extend(entries);
    Some(Value::Object(result))
}
