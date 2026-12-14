#![allow(dead_code,unused_imports,unused_parens)]
use super::{ErrnoValue,Kind};
pub fn at_966<V:ErrnoValue>(value: &mut V) -> Result<bool,V::Thrown> {
    Ok((((matches!(value.kind(), Kind::Null | Kind::Object)) && !(value.kind() == Kind::Null)) && (value.code_equals("ENOENT")?)))
}
pub fn io_at_966(error: &std::io::Error) -> bool {
    at_966(&mut super::FileError::new(error)).unwrap_or_else(|never| match never {})
}
pub fn at_2966<V:ErrnoValue>(value: &mut V) -> Result<bool,V::Thrown> {
    Ok(!(value.code_equals("EEXIST")?))
}
