#![allow(non_camel_case_types, non_snake_case)]
pub type T_AttachmentId = crate::brand::BrandedString<super::B_AttachmentId>;
pub type T_ImageVariantId = crate::brand::BrandedString<super::B_ImageVariantId>;
pub fn f_AttachmentId(value: crate::wire::WireText) -> T_AttachmentId { T_AttachmentId::new(value) }
pub fn f_ImageVariantId(value: crate::wire::WireText) -> T_ImageVariantId { T_ImageVariantId::new(value) }
