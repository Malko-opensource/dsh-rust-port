#![allow(dead_code,unused_imports,unused_parens)]
use super::{ErrnoValue,Kind};
pub fn at_13595<V:ErrnoValue>(value: &mut V) -> Result<bool,V::Thrown> {
    Ok(!(value.code_equals("ENOENT")?))
}
pub fn io_at_13595(error: &std::io::Error) -> bool {
    at_13595(&mut super::FileError::new(error)).unwrap_or_else(|never| match never {})
}
pub fn at_14027<V:ErrnoValue>(value: &mut V) -> Result<bool,V::Thrown> {
    Ok(!(value.code_equals("ENOENT")?))
}
pub fn io_at_14027(error: &std::io::Error) -> bool {
    at_14027(&mut super::FileError::new(error)).unwrap_or_else(|never| match never {})
}
pub fn at_15016<V:ErrnoValue>(value: &mut V) -> Result<bool,V::Thrown> {
    Ok((value.code_equals("ENOENT")?))
}
pub fn io_at_15016(error: &std::io::Error) -> bool {
    at_15016(&mut super::FileError::new(error)).unwrap_or_else(|never| match never {})
}
pub fn at_27600<V:ErrnoValue>(value: &mut V) -> Result<bool,V::Thrown> {
    Ok((value.code_equals("ENOENT")?))
}
pub fn io_at_27600(error: &std::io::Error) -> bool {
    at_27600(&mut super::FileError::new(error)).unwrap_or_else(|never| match never {})
}
