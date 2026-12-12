#![allow(unused_variables)]
use super::*;
#[doc = "Original TypeScript member worktreeProjection.wire.view"]
pub fn member_5202a718fa6f0717(arg0: &Value) -> Result<Value, OutsideDomain> {
    let value: Slot = read_field(Some(arg0.clone()), &[99, 114, 101, 97, 116, 101, 100])?;
    value.ok_or(OutsideDomain)
}
