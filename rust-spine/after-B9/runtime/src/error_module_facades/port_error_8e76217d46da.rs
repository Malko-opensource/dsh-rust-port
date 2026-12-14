//! Pinned public bindings. Constructor descriptors and checked instance types retain their source owner.
#![allow(non_snake_case, unused_imports)]
pub fn initialize(realm: &mut crate::error_classes::ErrorModuleBindings) {
    realm.literal("packages/skill/skill/src/error.ts", "SKILL_ERROR_CODES", crate::error_classes::port_error_8e76217d46da::init_SKILL_ERROR_CODES);
}
pub fn C_SKILL_ERROR_CODES(realm: &mut crate::error_classes::ErrorModuleBindings) -> crate::data_values::Value {
    initialize(realm);
    realm.literal("packages/skill/skill/src/error.ts", "SKILL_ERROR_CODES", crate::error_classes::port_error_8e76217d46da::init_SKILL_ERROR_CODES)
}
pub use crate::contracts::port_error_8e76217d46da::T_SkillErrorCode as T_SkillErrorCode;
pub use crate::error_classes::port_error_8e76217d46da::C_SkillError as C_SkillError;
pub use crate::error_classes::port_error_8e76217d46da::SkillError as f_SkillError;
pub use crate::error_classes::port_error_8e76217d46da::T_SkillError as T_SkillError;
