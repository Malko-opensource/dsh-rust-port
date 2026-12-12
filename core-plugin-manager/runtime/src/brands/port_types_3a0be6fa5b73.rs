#![allow(non_camel_case_types, non_snake_case)]
pub type T_TeamId = crate::brand::BrandedString<super::B_TeamId>;
pub type T_TeamTaskId = crate::brand::BrandedString<super::B_TeamTaskId>;
pub type T_TeamMessageId = crate::brand::BrandedString<super::B_TeamMessageId>;
pub fn f_TeamTaskId(value: crate::wire::WireText) -> T_TeamTaskId { T_TeamTaskId::new(value) }
pub fn f_TeamMessageId(value: crate::wire::WireText) -> T_TeamMessageId { T_TeamMessageId::new(value) }
