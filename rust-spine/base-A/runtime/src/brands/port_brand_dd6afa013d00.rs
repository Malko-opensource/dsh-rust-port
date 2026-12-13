#![allow(non_camel_case_types, non_snake_case)]
pub type T_CommandDefinitionId = crate::brand::BrandedString<super::B_CommandDefinitionId>;
pub type T_CommandId = crate::brand::BrandedString<super::B_CommandId>;
pub fn f_CommandDefinitionId(value: crate::wire::WireText) -> T_CommandDefinitionId { T_CommandDefinitionId::new(value) }
pub fn f_CommandId(value: crate::wire::WireText) -> T_CommandId { T_CommandId::new(value) }
