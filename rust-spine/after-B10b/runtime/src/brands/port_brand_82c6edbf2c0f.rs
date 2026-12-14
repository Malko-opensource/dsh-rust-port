#![allow(non_camel_case_types, non_snake_case)]
pub type T_RetryId = crate::brand::BrandedString<super::B_RetryId>;
pub fn f_RetryId(value: crate::wire::WireText) -> T_RetryId { T_RetryId::new(value) }
