#![allow(dead_code,unused_imports,unused_parens)]
use super::{ErrnoValue,Kind};
pub fn at_14290<V:ErrnoValue>(value: &mut V) -> Result<bool,V::Thrown> {
    Ok(((((matches!(value.kind(), Kind::Null | Kind::Object)) && !(value.kind() == Kind::Null)) && value.has_code()?) && (value.code_equals("EEXIST")?)))
}
