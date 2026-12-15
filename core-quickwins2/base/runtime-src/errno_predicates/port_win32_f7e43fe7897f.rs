#![allow(dead_code,unused_imports,unused_parens)]
use super::{ErrnoValue,Kind};
pub fn at_3807<V:ErrnoValue>(value: &mut V) -> Result<bool,V::Thrown> {
    Ok(((!matches!(value.kind(), Kind::Null | Kind::Undefined) && value.code_equals("ENOENT")?)))
}
pub fn io_at_3807(error: &std::io::Error) -> bool {
    at_3807(&mut super::FileError::new(error)).unwrap_or_else(|never| match never {})
}
pub fn at_3923<V:ErrnoValue>(value: &mut V) -> Result<bool,V::Thrown> {
    Ok(((!matches!(value.kind(), Kind::Null | Kind::Undefined) && value.code_equals("EEXIST")?)))
}
