#![allow(dead_code,unused_imports,unused_parens)]
use super::{ErrnoValue,Kind};
pub fn at_4995<V:ErrnoValue>(value: &mut V) -> Result<bool,V::Thrown> {
    Ok(((value.instance_of_error()? && value.has_code()?) && ((value.code_equals("ENOENT")?) || (value.code_equals("ENOTDIR")?))))
}
