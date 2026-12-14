#![allow(non_camel_case_types, non_snake_case)]
pub type T_FsTargetKey = crate::brand::BrandedString<super::B_FsTargetKey>;
pub type T_FsVersion = crate::brand::BrandedString<super::B_FsVersion>;
pub fn f_FsTargetKey(value: crate::wire::WireText) -> T_FsTargetKey { T_FsTargetKey::new(value) }
pub fn f_FsVersion(value: crate::wire::WireText) -> T_FsVersion { T_FsVersion::new(value) }
