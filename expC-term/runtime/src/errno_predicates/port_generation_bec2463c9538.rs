#![allow(dead_code,unused_imports,unused_parens)]
use super::{ErrnoValue,Kind};
pub fn at_9055<V:ErrnoValue>(value: &mut V) -> Result<bool,V::Thrown> {
    Ok(((!matches!(value.kind(), Kind::Null | Kind::Undefined) && value.code_equals("EEXIST")?)))
}
