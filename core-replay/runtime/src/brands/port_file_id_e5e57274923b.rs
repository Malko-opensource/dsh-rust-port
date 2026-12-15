#![allow(non_camel_case_types, non_snake_case)]
pub type T_DeepSeekFileId = crate::brand::BrandedString<super::B_DeepSeekFileId>;
pub type T_DeepSeekFileScope = crate::brand::BrandedString<super::B_DeepSeekFileScope>;
pub fn f_DeepSeekFileId(value: crate::wire::WireText) -> T_DeepSeekFileId { T_DeepSeekFileId::new(value) }
pub fn f_DeepSeekFileScope(value: crate::wire::WireText) -> T_DeepSeekFileScope { T_DeepSeekFileScope::new(value) }
