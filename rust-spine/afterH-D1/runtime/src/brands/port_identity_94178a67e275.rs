#![allow(non_camel_case_types, non_snake_case)]
pub type T_OfficeSourceKey = crate::brand::BrandedString<super::B_OfficeSourceKey>;
pub type T_OfficeKitGeneration = crate::brand::BrandedString<super::B_OfficeKitGeneration>;
pub type T_OfficeKitKey = crate::brand::BrandedString<super::B_OfficeKitKey>;
pub fn f_OfficeSourceKey(value: crate::wire::WireText) -> T_OfficeSourceKey { T_OfficeSourceKey::new(value) }
pub fn f_OfficeKitGeneration(value: crate::wire::WireText) -> T_OfficeKitGeneration { T_OfficeKitGeneration::new(value) }
pub fn f_OfficeKitKey(value: crate::wire::WireText) -> T_OfficeKitKey { T_OfficeKitKey::new(value) }
