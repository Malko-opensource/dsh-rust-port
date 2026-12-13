#![allow(non_camel_case_types, non_snake_case)]
pub type T_LspProviderId = crate::brand::BrandedString<super::B_LspProviderId>;
pub fn f_LspProviderId(value: crate::wire::WireText) -> T_LspProviderId { T_LspProviderId::new(value) }
