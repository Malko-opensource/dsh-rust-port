#![allow(non_camel_case_types, non_snake_case)]
pub type T_ImSourceId = crate::brand::BrandedString<super::B_ImSourceId>;
pub type T_ImChatKey = crate::brand::BrandedString<super::B_ImChatKey>;
pub type T_ImMessageKey = crate::brand::BrandedString<super::B_ImMessageKey>;
pub fn f_ImSourceId(value: crate::wire::WireText) -> T_ImSourceId { T_ImSourceId::new(value) }
