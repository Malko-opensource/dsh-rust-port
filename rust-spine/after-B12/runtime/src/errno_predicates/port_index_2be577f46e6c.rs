#![allow(dead_code,unused_imports,unused_parens)]
use super::{ErrnoValue,Kind};
pub fn at_6791<V:ErrnoValue>(value: &mut V) -> Result<bool,V::Thrown> {
    Ok(!(value.code_equals("ENOENT")?))
}
pub fn io_at_6791(error: &std::io::Error) -> bool {
    at_6791(&mut super::FileError::new(error)).unwrap_or_else(|never| match never {})
}
pub fn at_8171<V:ErrnoValue>(value: &mut V) -> Result<bool,V::Thrown> {
    Ok((value.code_equals("ENOENT")?))
}
pub fn io_at_8171(error: &std::io::Error) -> bool {
    at_8171(&mut super::FileError::new(error)).unwrap_or_else(|never| match never {})
}
pub fn at_11018<V:ErrnoValue>(value: &mut V) -> Result<bool,V::Thrown> {
    Ok(!(value.code_equals("ENOENT")?))
}
pub fn io_at_11018(error: &std::io::Error) -> bool {
    at_11018(&mut super::FileError::new(error)).unwrap_or_else(|never| match never {})
}
pub fn at_11565<V:ErrnoValue>(value: &mut V) -> Result<bool,V::Thrown> {
    Ok((value.code_equals("ENOENT")?))
}
pub fn io_at_11565(error: &std::io::Error) -> bool {
    at_11565(&mut super::FileError::new(error)).unwrap_or_else(|never| match never {})
}
