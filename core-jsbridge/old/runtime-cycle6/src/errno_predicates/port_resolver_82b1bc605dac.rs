#![allow(dead_code,unused_imports,unused_parens)]
use super::{ErrnoValue,Kind};
pub fn at_28193<V:ErrnoValue>(value: &mut V) -> Result<bool,V::Thrown> {
    Ok(((((matches!(value.kind(), Kind::Null | Kind::Object)) && !(value.kind() == Kind::Null)) && value.has_code()?) && (value.code_equals("ENOENT")?)))
}
pub fn io_at_28193(error: &std::io::Error) -> bool {
    at_28193(&mut super::FileError::new(error)).unwrap_or_else(|never| match never {})
}
