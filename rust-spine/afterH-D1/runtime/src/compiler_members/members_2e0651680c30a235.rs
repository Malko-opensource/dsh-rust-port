#![allow(unused_variables)]
use super::*;
#[doc = "Original TypeScript member titleProjectionDefinition.init"]
pub fn member_2e242efe4239558a() -> Result<Null, OutsideDomain> {
    let value: Slot = Some(literal(&D::Null));
    match value { Some(Value::Null) => Ok(Null), _ => Err(OutsideDomain) }
}

#[doc = "Original TypeScript member titleProjectionDefinition.wire.view"]
pub fn member_e2589e93823e8f25(arg0: &Nullable<Vec<u16>>) -> Result<Nullable<Vec<u16>>, OutsideDomain> {
    let value: Slot = arg0.as_slot();
    MemberValue::from_slot(value)
}
