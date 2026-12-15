#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_sessionSearchParameters() -> Value {
    const LITERAL: D = D::Object(&[("query", D::Object(&[("type", D::Text("string")),
("required", D::Bool(true)),
("description", D::Text("Literal full-text query over prior session history."))])),
("session_ids", D::Object(&[("type", D::Text("array")),
("items", D::Object(&[("type", D::Text("string"))])),
("description", D::Text("Optional session ids to include."))])),
("created_at_from", D::Object(&[("type", D::Text("string")),
("description", D::Text("Inclusive timezone-qualified ISO 8601 creation-time lower bound."))])),
("created_at_to", D::Object(&[("type", D::Text("string")),
("description", D::Text("Inclusive timezone-qualified ISO 8601 creation-time upper bound."))])),
("parent_session_ids", D::Object(&[("type", D::Text("array")),
("items", D::Object(&[("type", D::Text("string"))])),
("description", D::Text("Optional direct parent session ids."))])),
("include_root_sessions", D::Object(&[("type", D::Text("boolean")),
("description", D::Text("Include sessions with no parent in the parent filter."))])),
("availability", D::Object(&[("type", D::Text("array")),
("items", D::Object(&[("type", D::Text("string")),
("enum", D::Array(&[D::Text("live"),
D::Text("persisted")]))])),
("description", D::Text("Require at least one selected source availability."))])),
("event_seq_from", D::Object(&[("type", D::Text("integer")),
("description", D::Text("Inclusive event sequence lower bound."))])),
("event_seq_to", D::Object(&[("type", D::Text("integer")),
("description", D::Text("Inclusive event sequence upper bound."))])),
("event_time_from", D::Object(&[("type", D::Text("string")),
("description", D::Text("Inclusive timezone-qualified ISO 8601 event-time lower bound."))])),
("event_time_to", D::Object(&[("type", D::Text("string")),
("description", D::Text("Inclusive timezone-qualified ISO 8601 event-time upper bound."))])),
("event_types", D::Object(&[("type", D::Text("array")),
("items", D::Object(&[("type", D::Text("string"))])),
("description", D::Text("Event types to include."))])),
("event_surfaces", D::Object(&[("type", D::Text("array")),
("items", D::Object(&[("type", D::Text("string")),
("enum", D::Array(&[D::Text("current"),
D::Text("shadowed"),
D::Text("log-only")]))])),
("description", D::Text("Event surfaces to include."))]))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_eventSearchParameters() -> Value {
    const LITERAL: D = D::Object(&[("session_id", D::Object(&[("type", D::Text("string")),
("description", D::Text("Target session id. Omit for the current session."))])),
("query", D::Object(&[("type", D::Text("string")),
("required", D::Bool(true)),
("description", D::Text("Literal full-text query over the target session."))])),
("seq_from", D::Object(&[("type", D::Text("integer")),
("description", D::Text("Inclusive event sequence lower bound."))])),
("seq_to", D::Object(&[("type", D::Text("integer")),
("description", D::Text("Inclusive event sequence upper bound."))])),
("time_from", D::Object(&[("type", D::Text("string")),
("description", D::Text("Inclusive timezone-qualified ISO 8601 event-time lower bound."))])),
("time_to", D::Object(&[("type", D::Text("string")),
("description", D::Text("Inclusive timezone-qualified ISO 8601 event-time upper bound."))])),
("event_types", D::Object(&[("type", D::Text("array")),
("items", D::Object(&[("type", D::Text("string"))])),
("description", D::Text("Event types to include."))])),
("surfaces", D::Object(&[("type", D::Text("array")),
("items", D::Object(&[("type", D::Text("string")),
("enum", D::Array(&[D::Text("current"),
D::Text("shadowed"),
D::Text("log-only")]))])),
("description", D::Text("Event surfaces to include."))]))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_targetSessionParameter() -> Value {
    const LITERAL: D = D::Object(&[("session_id", D::Object(&[("type", D::Text("string")),
("description", D::Text("Target session id. Omit for the current session."))]))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
