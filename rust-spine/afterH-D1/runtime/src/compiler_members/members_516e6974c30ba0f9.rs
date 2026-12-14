#![allow(unused_variables)]
use super::*;
#[doc = "Original TypeScript member contextBreakdownProjectionDefinition.wire.view"]
pub fn member_560ad1e40c544fb8(arg0: &Value) -> Result<Value, OutsideDomain> {
    let value: Slot = read_field(Some(arg0.clone()), &[98, 114, 101, 97, 107, 100, 111, 119, 110])?;
    value.ok_or(OutsideDomain)
}
