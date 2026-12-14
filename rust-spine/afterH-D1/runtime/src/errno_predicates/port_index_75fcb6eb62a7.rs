#![allow(dead_code,unused_imports,unused_parens)]
use super::{ErrnoValue,Kind};
pub fn at_2095<V:ErrnoValue>(value: &mut V) -> Result<bool,V::Thrown> {
    Ok(!(value.code_equals("ENOENT")?))
}
pub fn io_at_2095(error: &std::io::Error) -> bool {
    at_2095(&mut super::FileError::new(error)).unwrap_or_else(|never| match never {})
}
pub fn at_17084<V:ErrnoValue>(value: &mut V) -> Result<bool,V::Thrown> {
    Ok((value.code_equals("ENOENT")?))
}
pub fn io_at_17084(error: &std::io::Error) -> bool {
    at_17084(&mut super::FileError::new(error)).unwrap_or_else(|never| match never {})
}
