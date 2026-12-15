#![allow(dead_code,unused_imports,unused_parens)]
use super::{ErrnoValue,Kind};
pub fn at_8662<V:ErrnoValue>(value: &mut V) -> Result<bool,V::Thrown> {
    Ok((((!(value.kind() == Kind::Null) && (matches!(value.kind(), Kind::Null | Kind::Object))) && value.has_code()?) && (value.code_equals("EEXIST")?)))
}
