#![allow(non_snake_case,unused_parens)]

pub fn F_optional<T,E>(a0:&crate::public_types::Dictionary<crate::public_types::Unknown>,a1:&crate::wire::WireText,a2:&crate::wire::WireText,read:&mut impl FnMut(crate::public_types::Unknown,crate::wire::WireText)->Result<T,E>)->Result<crate::public_types::MaybeUndefined<T>,E>{use crate::public_types::{MaybeMissing,MaybeUndefined};match a0.get_own(&a1.0){MaybeMissing::Missing=>Ok(MaybeUndefined::Undefined),MaybeMissing::Present(value)=>{let mut key=Vec::new();key.extend_from_slice(&[]);key.extend_from_slice(&a2.0);key.extend_from_slice(&[46]);key.extend_from_slice(&a1.0);key.extend_from_slice(&[]);read(value,crate::wire::WireText(key)).map(MaybeUndefined::Value)}}}

pub fn F_own<T>(a0:&crate::public_types::Dictionary<T>,a1:&crate::wire::WireText,a2:T){a0.set(a1.clone(),a2)}
