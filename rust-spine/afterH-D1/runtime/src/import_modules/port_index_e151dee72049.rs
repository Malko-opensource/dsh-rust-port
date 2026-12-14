//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub use crate::error_module_facades::port_error_8e76217d46da::C_SkillError as C_SkillError;
pub use crate::error_classes::port_error_8e76217d46da::SkillError as f_SkillError;
pub use crate::scalar_functions::port_index_e151dee72049::C_BUNDLED_SKILL_RANK as C_BUNDLED_SKILL_RANK;
pub use crate::scalar_functions::port_index_e151dee72049::f_isSkillName as f_isSkillName;
pub use crate::native_value_bodies::port_index_e151dee72049::f_isModelInvocable as f_isModelInvocable;
pub use crate::native_value_bodies::port_index_e151dee72049::f_isUserInvocable as f_isUserInvocable;
pub use crate::scalar_functions::port_index_e151dee72049::f_escapeText as f_escapeText;
pub use crate::error_module_facades::port_error_8e76217d46da::T_SkillError as T_SkillError;
pub use crate::error_module_facades::port_error_8e76217d46da::T_SkillErrorCode as T_SkillErrorCode;
pub use crate::wire_records::port_index_e151dee72049::T_SkillResourceBase as T_SkillResourceBase;
pub use crate::wire_records::port_index_e151dee72049::T_SkillInvocationPolicy as T_SkillInvocationPolicy;
pub use crate::wire_records::port_index_e151dee72049::T_SkillInvocationSource as T_SkillInvocationSource;
pub use crate::wire_records::port_index_e151dee72049::T_Config as T_Config;
pub(crate) mod imports {
    pub use crate::error_module_facades::port_error_8e76217d46da::C_SkillError as C_SkillError;
    pub use crate::error_classes::port_error_8e76217d46da::SkillError as f_SkillError;
}
pub(crate) fn f_invalidProviderObservation(p_providerName: &crate::wire::WireText) -> crate::error_classes::NativeError {
    imports::f_SkillError(&crate::wire::WireText([[115, 107, 105, 108, 108, 32, 112, 114, 111, 118, 105, 100, 101, 114, 32, 34].as_slice(), p_providerName.0.as_slice(), [34, 32, 108, 105, 115, 116, 40, 41, 32, 109, 117, 115, 116, 32, 114, 101, 116, 117, 114, 110, 32, 97, 110, 32, 97, 114, 114, 97, 121, 32, 111, 114, 32, 123, 32, 99, 97, 110, 100, 105, 100, 97, 116, 101, 115, 44, 32, 99, 111, 109, 112, 108, 101, 116, 101, 32, 125, 32, 111, 98, 115, 101, 114, 118, 97, 116, 105, 111, 110].as_slice()].concat()), &crate::wire::WireText(vec![83, 75, 73, 76, 76, 95, 73, 78, 86, 65, 76, 73, 68, 95, 68, 69, 70, 73, 78, 73, 84, 73, 79, 78]), None)
}
