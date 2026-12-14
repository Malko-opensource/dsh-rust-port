#![allow(dead_code,unused_imports,unused_parens)]
use super::{ErrnoValue,Kind};
pub fn at_3348<V:ErrnoValue>(value: &mut V) -> Result<bool,V::Thrown> {
    Ok(!(value.code_equals("ENOENT")?))
}
pub fn io_at_3348(error: &std::io::Error) -> bool {
    at_3348(&mut super::FileError::new(error)).unwrap_or_else(|never| match never {})
}
pub fn at_3898<V:ErrnoValue>(value: &mut V) -> Result<bool,V::Thrown> {
    Ok(!(value.code_equals("ENOENT")?))
}
pub fn io_at_3898(error: &std::io::Error) -> bool {
    at_3898(&mut super::FileError::new(error)).unwrap_or_else(|never| match never {})
}
