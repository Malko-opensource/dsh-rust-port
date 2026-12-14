#![allow(dead_code,unused_imports,unused_parens)]
use super::{ErrnoValue,Kind};
pub fn at_2140<V:ErrnoValue>(value: &mut V) -> Result<bool,V::Thrown> {
    Ok((value.code_equals("ENOENT")?))
}
pub fn io_at_2140(error: &std::io::Error) -> bool {
    at_2140(&mut super::FileError::new(error)).unwrap_or_else(|never| match never {})
}
pub fn at_2862<V:ErrnoValue>(value: &mut V) -> Result<bool,V::Thrown> {
    Ok((value.code_equals("ENOENT")?))
}
pub fn io_at_2862(error: &std::io::Error) -> bool {
    at_2862(&mut super::FileError::new(error)).unwrap_or_else(|never| match never {})
}
pub fn at_10814<V:ErrnoValue>(value: &mut V) -> Result<bool,V::Thrown> {
    Ok(!(value.code_equals("ENOENT")?))
}
pub fn io_at_10814(error: &std::io::Error) -> bool {
    at_10814(&mut super::FileError::new(error)).unwrap_or_else(|never| match never {})
}
