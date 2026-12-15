#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_VERDICTS() -> Value {
    const LITERAL: D = D::Object(&[("APPROVED", D::Text("approved")),
("CHANGES_REQUESTED", D::Text("changes-requested")),
("COMMENTED", D::Text("commented")),
("DISMISSED", D::Text("dismissed"))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_MERGE_METHOD_NAMES() -> Value {
    const LITERAL: D = D::Object(&[("squash", D::Text("SQUASH")),
("merge", D::Text("MERGE")),
("rebase", D::Text("REBASE"))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_METHODS() -> Value {
    const LITERAL: D = D::Array(&[D::Object(&[("method", D::Text("squash")),
("allowed", D::Text("squashMergeAllowed"))]),
D::Object(&[("method", D::Text("merge")),
("allowed", D::Text("mergeCommitAllowed"))]),
D::Object(&[("method", D::Text("rebase")),
("allowed", D::Text("rebaseMergeAllowed"))])]);
    crate::data_values::instantiate_literal(&LITERAL)
}
