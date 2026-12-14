#![allow(non_camel_case_types, non_snake_case)]
pub type T_SessionId = crate::brand::BrandedString<super::B_SessionId>;
pub type T_SessionSeq = crate::brand::BrandedNumber<super::B_SessionSeq>;
pub type T_SessionLogOffset = crate::brand::BrandedNumber<super::B_SessionLogOffset>;
pub fn f_SessionId(value: crate::wire::WireText) -> T_SessionId { T_SessionId::new(value) }
