#![allow(dead_code,unused_imports,unused_parens)]
use super::{ErrnoValue,Kind};
pub fn at_14134<V:ErrnoValue>(value: &mut V) -> Result<bool,V::Thrown> {
    Ok(!(value.code_equals("ENOENT")?))
}
pub fn io_at_14134(error: &std::io::Error) -> bool {
    at_14134(&mut super::FileError::new(error)).unwrap_or_else(|never| match never {})
}
