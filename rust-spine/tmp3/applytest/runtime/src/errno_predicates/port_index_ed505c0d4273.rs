#![allow(dead_code,unused_imports,unused_parens)]
use super::{ErrnoValue,Kind};
pub fn at_5958<V:ErrnoValue>(value: &mut V) -> Result<bool,V::Thrown> {
    Ok(!((!matches!(value.kind(), Kind::Null | Kind::Undefined) && value.code_equals("ENOENT")?)))
}
pub fn io_at_5958(error: &std::io::Error) -> bool {
    at_5958(&mut super::FileError::new(error)).unwrap_or_else(|never| match never {})
}
pub fn at_10324<V:ErrnoValue>(value: &mut V) -> Result<bool,V::Thrown> {
    Ok(!((!matches!(value.kind(), Kind::Null | Kind::Undefined) && value.code_equals("ENOENT")?)))
}
pub fn io_at_10324(error: &std::io::Error) -> bool {
    at_10324(&mut super::FileError::new(error)).unwrap_or_else(|never| match never {})
}
pub fn at_27467<V:ErrnoValue>(value: &mut V) -> Result<bool,V::Thrown> {
    Ok(((!matches!(value.kind(), Kind::Null | Kind::Undefined) && value.code_equals("ENOENT")?)))
}
pub fn io_at_27467(error: &std::io::Error) -> bool {
    at_27467(&mut super::FileError::new(error)).unwrap_or_else(|never| match never {})
}
