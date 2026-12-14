//! Preset composition validation (`packages/preset/agent-preset-registry/src/definition.ts`)
//! over a parsed YAML value.

use serde_json::Value;

/// `entryListProblem`: the first invalid row of a Cordis entry list, nested groups included,
/// as the diagnostic sentence the original returns; `None` when every row is valid.
/// `at` is the diagnostic prefix of a nested group (empty at the top level).
pub fn entry_list_problem(rows: &Value, at: &str) -> Option<String> {
    let Value::Array(rows) = rows else {
        return Some(if at.is_empty() {
            "the composition must be a top-level list of plugin rows".into()
        } else {
            format!("group {at} must hold a list of plugin rows")
        });
    };
    for (index, row) in rows.iter().enumerate() {
        let label = if at.is_empty() {
            format!("row {}", index + 1)
        } else {
            format!("{at} row {}", index + 1)
        };
        let Value::Object(row) = row else {
            return Some(format!(
                "{label} is not a plugin row (expected a map with a \"name\")"
            ));
        };
        if !row
            .get("name")
            .and_then(Value::as_str)
            .is_some_and(|name| !name.is_empty())
        {
            return Some(format!(
                "{label} names no plugin (a \"name\" string is required)"
            ));
        }
        if row.get("group") == Some(&Value::Bool(true)) {
            let config = row.get("config").unwrap_or(&Value::Null);
            if let Some(nested) = entry_list_problem(config, &label) {
                return Some(nested);
            }
        }
    }
    None
}
