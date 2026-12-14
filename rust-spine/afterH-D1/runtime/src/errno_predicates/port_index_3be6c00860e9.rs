#![allow(dead_code,unused_imports,unused_parens)]
use super::{ErrnoValue,Kind};
pub fn at_16300<V:ErrnoValue>(value: &mut V) -> Result<bool,V::Thrown> {
    Ok((value.code_equals("ENOENT")?))
}
pub fn io_at_16300(error: &std::io::Error) -> bool {
    at_16300(&mut super::FileError::new(error)).unwrap_or_else(|never| match never {})
}
pub fn at_45014<V:ErrnoValue>(value: &mut V) -> Result<bool,V::Thrown> {
    Ok(!(value.code_equals("ENOENT")?))
}
pub fn io_at_45014(error: &std::io::Error) -> bool {
    at_45014(&mut super::FileError::new(error)).unwrap_or_else(|never| match never {})
}
