//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub use crate::scalar_declarations::port_index_f6244cd2c458::C_name as C_name;
pub use crate::wire_records::port_index_f6244cd2c458::T_Config as T_Config;
pub(crate) mod imports {
    pub use crate::scalar_functions::port_index_e151dee72049::C_BUNDLED_SKILL_RANK as C_BUNDLED_SKILL_RANK;
    pub use crate::scalar_functions::port_index_e151dee72049::f_isSkillName as f_isSkillName;
    pub use crate::error_module_facades::port_error_8e76217d46da::C_SkillError as C_SkillError;
    pub use crate::error_classes::port_error_8e76217d46da::SkillError as f_SkillError;
}
