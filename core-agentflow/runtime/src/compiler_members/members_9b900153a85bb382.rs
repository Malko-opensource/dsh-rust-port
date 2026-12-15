#![allow(unused_variables)]
use super::*;
#[doc = "Original TypeScript member tokenUsageProjectionDefinition.wire.view"]
pub fn member_3b7d85e2b752573e(arg0: &Value) -> Result<Value, OutsideDomain> {
    let value: Slot = read_field(Some(arg0.clone()), &[116, 111, 116, 97, 108, 115])?;
    value.ok_or(OutsideDomain)
}

#[doc = "Original TypeScript member contextPressureProjectionDefinition.init"]
pub fn member_c4a6f77162b00442() -> Result<Value, OutsideDomain> {
    let value: Slot = Some(fresh_object([
        (&[115, 117, 114, 102, 97, 99, 101, 84, 111, 107, 101, 110, 115], (Some(literal(&D::Number(f64::from_bits(0x0000000000000000))))).ok_or(OutsideDomain)?)
    ]));
    value.ok_or(OutsideDomain)
}
