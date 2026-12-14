#![allow(dead_code,unused_imports,unused_parens)]
use super::{ErrnoValue,Kind};
pub fn at_1890<V:ErrnoValue>(value: &mut V) -> Result<bool,V::Thrown> {
    Ok(!(value.code_equals("ENOENT")?))
}
pub fn io_at_1890(error: &std::io::Error) -> bool {
    at_1890(&mut super::FileError::new(error)).unwrap_or_else(|never| match never {})
}
pub fn at_3244<V:ErrnoValue>(value: &mut V) -> Result<bool,V::Thrown> {
    Ok(!(value.code_equals("ENOENT")?))
}
pub fn io_at_3244(error: &std::io::Error) -> bool {
    at_3244(&mut super::FileError::new(error)).unwrap_or_else(|never| match never {})
}
