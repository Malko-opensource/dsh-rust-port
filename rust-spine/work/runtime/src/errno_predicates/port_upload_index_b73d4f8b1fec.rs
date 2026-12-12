#![allow(dead_code,unused_imports,unused_parens)]
use super::{ErrnoValue,Kind};
pub fn at_2091<V:ErrnoValue>(value: &mut V) -> Result<bool,V::Thrown> {
    Ok(((!matches!(value.kind(), Kind::Null | Kind::Undefined) && value.code_equals("ENOENT")?)))
}
pub fn io_at_2091(error: &std::io::Error) -> bool {
    at_2091(&mut super::FileError::new(error)).unwrap_or_else(|never| match never {})
}
