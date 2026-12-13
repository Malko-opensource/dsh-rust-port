#![allow(dead_code,unused_imports,unused_parens)]
use super::{ErrnoValue,Kind};
pub fn at_4085<V:ErrnoValue>(value: &mut V) -> Result<bool,V::Thrown> {
    Ok(!(value.code_equals("ENOENT")?))
}
pub fn io_at_4085(error: &std::io::Error) -> bool {
    at_4085(&mut super::FileError::new(error)).unwrap_or_else(|never| match never {})
}
pub fn at_6368<V:ErrnoValue>(value: &mut V) -> Result<bool,V::Thrown> {
    Ok(!(value.code_equals("ENOENT")?))
}
pub fn io_at_6368(error: &std::io::Error) -> bool {
    at_6368(&mut super::FileError::new(error)).unwrap_or_else(|never| match never {})
}
pub fn at_12102<V:ErrnoValue>(value: &mut V) -> Result<bool,V::Thrown> {
    Ok((value.code_equals("ENOENT")?))
}
pub fn io_at_12102(error: &std::io::Error) -> bool {
    at_12102(&mut super::FileError::new(error)).unwrap_or_else(|never| match never {})
}
