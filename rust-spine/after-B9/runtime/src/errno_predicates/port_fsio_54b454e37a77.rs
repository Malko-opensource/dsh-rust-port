#![allow(dead_code,unused_imports,unused_parens)]
use super::{ErrnoValue,Kind};
pub fn at_1263<V:ErrnoValue>(value: &mut V) -> Result<bool,V::Thrown> {
    Ok(((value.instance_of_error()? && value.has_code()?) && (value.code_equals("ENOENT")?)))
}
pub fn io_at_1263(error: &std::io::Error) -> bool {
    at_1263(&mut super::FileError::new(error)).unwrap_or_else(|never| match never {})
}
pub fn at_1389<V:ErrnoValue>(value: &mut V) -> Result<bool,V::Thrown> {
    Ok(((value.instance_of_error()? && value.has_code()?) && (value.code_equals("EEXIST")?)))
}
pub fn at_1844<V:ErrnoValue>(value: &mut V) -> Result<bool,V::Thrown> {
    Ok(((value.instance_of_error()? && value.has_code()?) && (value.code_equals("ENOTDIR")?)))
}
pub fn at_2368<V:ErrnoValue>(value: &mut V) -> Result<bool,V::Thrown> {
    Ok(((value.instance_of_error()? && value.has_code()?) && ((value.code_equals("EACCES")?) || (value.code_equals("EPERM")?))))
}
