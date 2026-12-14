#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_CLOSER_TEXT() -> Value {
    const LITERAL: D = D::Object(&[("interrupted", D::Object(&[("started", D::Text("The tool call was interrupted after it was recorded, but no result was durably recorded. Its outcome is unknown. Decide whether to retry from the tool semantics: retry only if the operation is read-only or idempotent; if it may have side effects, first verify external state or ask the user. Do not retry blindly.")),
("notStarted", D::Text("The tool call was interrupted before the Harness recorded it as started. Retry it if it is still needed."))])),
("forked", D::Object(&[("started", D::Text("The history inherited by this branch records this tool call starting but does not include its result. The parent session may have completed it after the fork point. Decide whether to retry from the tool semantics: retry only if the operation is read-only or idempotent; if it may have side effects, first verify external state or ask the user. Do not retry blindly.")),
("notStarted", D::Text("The history inherited by this branch has no record of this tool call starting. The parent session may have executed it after the fork point. Decide whether to retry from the tool semantics: retry only if the operation is read-only or idempotent; if it may have side effects, first verify external state or ask the user. Do not retry blindly."))]))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
