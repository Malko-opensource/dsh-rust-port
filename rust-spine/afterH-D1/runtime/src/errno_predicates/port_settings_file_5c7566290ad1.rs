#![allow(dead_code,unused_imports,unused_parens)]
use super::{ErrnoValue,Kind};
pub fn at_4965<V:ErrnoValue>(value: &mut V) -> Result<bool,V::Thrown> {
    Ok((value.code_equals("ENOENT")?))
}
pub fn io_at_4965(error: &std::io::Error) -> bool {
    at_4965(&mut super::FileError::new(error)).unwrap_or_else(|never| match never {})
}
pub fn at_9194<V:ErrnoValue>(value: &mut V) -> Result<bool,V::Thrown> {
    Ok(!(value.code_equals("EEXIST")?))
}
