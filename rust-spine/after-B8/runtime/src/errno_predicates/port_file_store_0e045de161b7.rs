#![allow(dead_code,unused_imports,unused_parens)]
use super::{ErrnoValue,Kind};
pub fn at_6450<V:ErrnoValue>(value: &mut V) -> Result<bool,V::Thrown> {
    Ok(((value.instance_of_error()? && value.has_code()?) && (value.code_equals("ENOENT")?)))
}
pub fn io_at_6450(error: &std::io::Error) -> bool {
    at_6450(&mut super::FileError::new(error)).unwrap_or_else(|never| match never {})
}
