#![allow(dead_code,unused_imports,unused_parens)]
use super::{ErrnoValue,Kind};
pub fn at_7046<V:ErrnoValue>(value: &mut V) -> Result<bool,V::Thrown> {
    Ok((((!(value.kind() == Kind::Null) && (matches!(value.kind(), Kind::Null | Kind::Object))) && value.has_code()?) && (value.code_equals("ENOENT")?)))
}
pub fn io_at_7046(error: &std::io::Error) -> bool {
    at_7046(&mut super::FileError::new(error)).unwrap_or_else(|never| match never {})
}
pub fn at_22959<V:ErrnoValue>(value: &mut V) -> Result<bool,V::Thrown> {
    Ok(((((value.kind() == Kind::Null) || !(matches!(value.kind(), Kind::Null | Kind::Object))) || !(value.has_code()?)) || !(value.code_equals("EEXIST")?)))
}
