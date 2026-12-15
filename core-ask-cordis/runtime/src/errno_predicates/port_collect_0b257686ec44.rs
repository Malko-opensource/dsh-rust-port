#![allow(dead_code,unused_imports,unused_parens)]
use super::{ErrnoValue,Kind};
pub fn at_7632<V:ErrnoValue>(value: &mut V) -> Result<bool,V::Thrown> {
    Ok(!(value.code_equals("ENOENT")?))
}
pub fn io_at_7632(error: &std::io::Error) -> bool {
    at_7632(&mut super::FileError::new(error)).unwrap_or_else(|never| match never {})
}
pub fn at_7954<V:ErrnoValue>(value: &mut V) -> Result<bool,V::Thrown> {
    Ok(!(value.code_equals("ENOENT")?))
}
pub fn io_at_7954(error: &std::io::Error) -> bool {
    at_7954(&mut super::FileError::new(error)).unwrap_or_else(|never| match never {})
}
