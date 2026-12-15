#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_SAFE_SESSION_QUERY_FAILURES() -> Value {
    const LITERAL: D = D::Object(&[("SESSION_QUERY_ABORTED", D::Object(&[("code", D::Text("SESSION_QUERY_ABORTED")),
("message", D::Text("session query was cancelled"))])),
("SESSION_QUERY_CORRUPT_SESSION", D::Object(&[("code", D::Text("SESSION_QUERY_CORRUPT_SESSION")),
("message", D::Text("session event history is corrupt"))])),
("SESSION_QUERY_EVENT_NOT_FOUND", D::Object(&[("code", D::Text("SESSION_QUERY_EVENT_NOT_FOUND")),
("message", D::Text("session event was not found"))])),
("SESSION_QUERY_INDEX_FAILED", D::Object(&[("code", D::Text("SESSION_QUERY_INDEX_FAILED")),
("message", D::Text("session search index is unavailable"))])),
("SESSION_QUERY_INVALID_CONFIG", D::Object(&[("code", D::Text("SESSION_QUERY_TOOL_FAILED")),
("message", D::Text("session query operation failed"))])),
("SESSION_QUERY_INVALID_CURSOR", D::Object(&[("code", D::Text("SESSION_QUERY_INVALID_CURSOR")),
("message", D::Text("session search continuation is invalid"))])),
("SESSION_QUERY_INVALID_FILTER", D::Object(&[("code", D::Text("SESSION_QUERY_INVALID_FILTER")),
("message", D::Text("session query filters were rejected"))])),
("SESSION_QUERY_INVALID_LIMIT", D::Object(&[("code", D::Text("SESSION_QUERY_INVALID_LIMIT")),
("message", D::Text("session query result limit was rejected"))])),
("SESSION_QUERY_INVALID_QUERY", D::Object(&[("code", D::Text("SESSION_QUERY_INVALID_QUERY")),
("message", D::Text("session query was rejected"))])),
("SESSION_QUERY_INVALID_LINEAGE", D::Object(&[("code", D::Text("SESSION_QUERY_INVALID_LINEAGE")),
("message", D::Text("session lineage is invalid"))])),
("SESSION_QUERY_INVALID_SURFACE", D::Object(&[("code", D::Text("SESSION_QUERY_INVALID_SURFACE")),
("message", D::Text("session event history is invalid"))])),
("SESSION_QUERY_INVALID_WINDOW", D::Object(&[("code", D::Text("SESSION_QUERY_INVALID_WINDOW")),
("message", D::Text("session event window is invalid"))])),
("SESSION_QUERY_PERSISTENCE_FAILED", D::Object(&[("code", D::Text("SESSION_QUERY_PERSISTENCE_FAILED")),
("message", D::Text("session history storage is unavailable"))])),
("SESSION_QUERY_SEARCH_DISABLED", D::Object(&[("code", D::Text("SESSION_QUERY_SEARCH_DISABLED")),
("message", D::Text("session search is disabled in this deployment"))])),
("SESSION_QUERY_SESSION_NOT_FOUND", D::Object(&[("code", D::Text("SESSION_QUERY_SESSION_NOT_FOUND")),
("message", D::Text("session was not found"))])),
("SESSION_QUERY_STALE_CURSOR", D::Object(&[("code", D::Text("SESSION_QUERY_STALE_CURSOR")),
("message", D::Text("session history changed while paging; retry the complete search call"))])),
("SESSION_QUERY_SOURCE_CONFLICT", D::Object(&[("code", D::Text("SESSION_QUERY_TOOL_FAILED")),
("message", D::Text("session query operation failed"))]))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
