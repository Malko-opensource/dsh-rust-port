#![allow(unused_variables)]
use super::*;
#[doc = "Original TypeScript member planProjectionDefinition.init"]
pub fn member_cf3e21d004dff37c() -> Result<Value, OutsideDomain> {
    let value: Slot = Some(fresh_object([
        (&[97, 99, 116, 105, 118, 101], (Some(literal(&D::Bool(false)))).ok_or(OutsideDomain)?),
        (&[119, 97, 110, 116, 101, 100], (Some(literal(&D::Null))).ok_or(OutsideDomain)?),
        (&[114, 117, 110, 110, 105, 110, 103], (Some(literal(&D::Null))).ok_or(OutsideDomain)?),
        (&[101, 110, 116, 101, 114, 101, 100], (Some(literal(&D::Bool(false)))).ok_or(OutsideDomain)?)
    ]));
    value.ok_or(OutsideDomain)
}
