#![allow(non_camel_case_types, non_snake_case)]
pub type T_CompactionId = crate::brand::BrandedString<super::B_CompactionId>;
pub fn f_CompactionId(value: crate::wire::WireText) -> T_CompactionId { T_CompactionId::new(value) }
