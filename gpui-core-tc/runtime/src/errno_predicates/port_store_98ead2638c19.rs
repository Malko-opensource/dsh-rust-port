#![allow(dead_code,unused_imports,unused_parens)]
use super::{ErrnoValue,Kind};
pub fn at_11705<V:ErrnoValue>(value: &mut V) -> Result<bool,V::Thrown> {
    Ok(!(((value.instance_of_error()? && value.has_code()?) && (value.code_equals("EEXIST")?))))
}
pub fn at_14704<V:ErrnoValue>(value: &mut V) -> Result<bool,V::Thrown> {
    Ok(!(((value.instance_of_error()? && value.has_code()?) && (value.code_equals("EEXIST")?))))
}
pub fn at_16715<V:ErrnoValue>(value: &mut V) -> Result<bool,V::Thrown> {
    Ok(!(((value.instance_of_error()? && value.has_code()?) && (value.code_equals("ENOENT")?))))
}
pub fn io_at_16715(error: &std::io::Error) -> bool {
    at_16715(&mut super::FileError::new(error)).unwrap_or_else(|never| match never {})
}
pub fn at_18272<V:ErrnoValue>(value: &mut V) -> Result<bool,V::Thrown> {
    Ok(((value.instance_of_error()? && value.has_code()?) && (value.code_equals("ENOENT")?)))
}
pub fn io_at_18272(error: &std::io::Error) -> bool {
    at_18272(&mut super::FileError::new(error)).unwrap_or_else(|never| match never {})
}
