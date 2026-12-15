#![allow(non_snake_case,unused_parens,unused_variables)]
use super::*;

pub fn f_workerNodeModeEnv(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    let slot_0 = required_field(value, "ELECTRON_RUN_AS_NODE", &[69, 76, 69, 67, 84, 82, 79, 78, 95, 82, 85, 78, 95, 65, 83, 95, 78, 79, 68, 69])?;
    Ok(if kind_in(slot_0, 1) { Projection::Object(vec![]) } else { Projection::Object(vec![("ELECTRON_RUN_AS_NODE", borrowed(slot_0))]) })
}
