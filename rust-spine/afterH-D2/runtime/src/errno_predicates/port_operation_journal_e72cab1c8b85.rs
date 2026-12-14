#![allow(dead_code,unused_imports,unused_parens)]
use super::{ErrnoValue,Kind};
pub fn at_5031<V:ErrnoValue>(value: &mut V) -> Result<bool,V::Thrown> {
    Ok(!(value.code_equals("ENOENT")?))
}
pub fn io_at_5031(error: &std::io::Error) -> bool {
    at_5031(&mut super::FileError::new(error)).unwrap_or_else(|never| match never {})
}
pub fn at_6328<V:ErrnoValue>(value: &mut V) -> Result<bool,V::Thrown> {
    Ok(!(value.code_equals("ENOENT")?))
}
pub fn io_at_6328(error: &std::io::Error) -> bool {
    at_6328(&mut super::FileError::new(error)).unwrap_or_else(|never| match never {})
}
pub fn at_6536<V:ErrnoValue>(value: &mut V) -> Result<bool,V::Thrown> {
    Ok(!(value.code_equals("ENOENT")?))
}
pub fn io_at_6536(error: &std::io::Error) -> bool {
    at_6536(&mut super::FileError::new(error)).unwrap_or_else(|never| match never {})
}
