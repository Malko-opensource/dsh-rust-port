// Generated from the settings and module publication contracts.
fn no_live_fields(field: &str) -> String { format!("Plugin entry \"{}\" has no volatile fields", field) }
fn field_error(field: &str) -> String { format!("Config field \"{}\" is not volatile", field) }
const SECRET_ROLE: &str = "secret";
pub(super) const ROOT_ERROR: &str = "Config root must be a plain object";
pub(super) fn index_error(key: &str) -> String { format!("Config array index \"{}\" is out of range",key) }
fn form_shape(kind: &str) -> Shape {
    match kind {
        "object" => Shape::Object,
        "dict" => Shape::Dict,
        "array" => Shape::Array,
        "union" | "intersect" => Shape::Sequence,
        "transform" => Shape::Inner,
        _ => Shape::Leaf,
    }
}

fn module_shape(kind: &str) -> Shape {
    match kind {
        "object" => Shape::Object,
        "dict" => Shape::Dict,
        "array" => Shape::Array,
        "union" | "intersect" => Shape::Sequence,
        "transform" => Shape::Inner,
        _ => Shape::Leaf,
    }
}
