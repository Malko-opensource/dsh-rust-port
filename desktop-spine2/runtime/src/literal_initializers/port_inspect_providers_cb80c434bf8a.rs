#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_EMPTY_INPUT() -> Value {
    const LITERAL: D = D::Object(&[("type", D::Text("object")),
("properties", D::Object(&[])),
("additionalProperties", D::Bool(false))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_ANY_OUTPUT() -> Value {
    const LITERAL: D = D::Object(&[("description", D::Text("JSON data owned by this inspect provider."))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_SERVICE_OUTPUT() -> Value {
    const LITERAL: D = D::Object(&[("description", D::Text("Compact Service directory, or one exact Service contract with only its referenced type declarations."))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_EVENT_OUTPUT() -> Value {
    const LITERAL: D = D::Object(&[("description", D::Text("Compact Event directory, or one exact Event contract with only its referenced type declarations."))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_CONFIG_INPUT() -> Value {
    const LITERAL: D = D::Object(&[("type", D::Text("object")),
("properties", D::Object(&[("entry", D::Object(&[("type", D::Text("string")),
("description", D::Text("Exact Loader entry id from the directory; returns that entry's projected Config schema."))])),
("name", D::Object(&[("type", D::Text("string")),
("description", D::Text("Exact plugin package name; limits the directory to its entries."))])),
("offset", D::Object(&[("type", D::Text("number")),
("description", D::Text("Zero-based directory offset; defaults to 0."))])),
("limit", D::Object(&[("type", D::Text("number")),
("description", D::Text("Directory page size, from 1 to 100; defaults to 25."))]))])),
("additionalProperties", D::Bool(false))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_CONFIG_OUTPUT() -> Value {
    const LITERAL: D = D::Object(&[("description", D::Text("One directory page of live entries with patch ids, Config status, total, and nextOffset, or one entry's projected JSON Schema with shared definitions, omission acceptance, and projection limitations."))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_RUNTIME_OUTPUT() -> Value {
    const LITERAL: D = D::Object(&[("description", D::Text("Object whose version field is the exact running DSH version."))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
