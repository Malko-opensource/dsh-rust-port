#![allow(non_camel_case_types, non_snake_case)]
pub type T_JobId = crate::brand::BrandedString<super::B_JobId>;
pub fn f_JobId(value: crate::wire::WireText) -> T_JobId { T_JobId::new(value) }
