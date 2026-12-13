#![allow(dead_code,unused_imports,unused_parens)]
use super::{ErrnoValue,Kind};
pub fn at_2239<V:ErrnoValue>(value: &mut V) -> Result<bool,V::Thrown> {
    Ok(!(((value.instance_of_error()? && value.has_code()?) && (value.code_equals("ENOENT")?))))
}
pub fn io_at_2239(error: &std::io::Error) -> bool {
    at_2239(&mut super::FileError::new(error)).unwrap_or_else(|never| match never {})
}
