//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub use crate::scalar_declarations::port_projection_70ffbbee7df6::C_TIMED_WAIT_PARAMETER as C_TIMED_WAIT_PARAMETER;
pub use crate::error_classes::port_index_dafad863b284::C_UserQuestionError as C_UserQuestionError;
pub use crate::error_classes::port_index_dafad863b284::UserQuestionError as f_UserQuestionError;
pub use crate::wire_records::port_types_20bd05c79d7d::T_AskUserQuestionAnswer as T_AskUserQuestionAnswer;
pub use crate::wire_records::port_types_20bd05c79d7d::T_AskUserQuestionAnswerItem as T_AskUserQuestionAnswerItem;
pub use crate::wire_records::port_types_20bd05c79d7d::T_AskUserQuestionOption as T_AskUserQuestionOption;
pub use crate::wire_records::port_types_20bd05c79d7d::T_SettledUserQuestion as T_SettledUserQuestion;
pub use crate::contracts::port_types_20bd05c79d7d::T_UserQuestionState as T_UserQuestionState;
pub use crate::error_classes::port_index_dafad863b284::T_UserQuestionError as T_UserQuestionError;
pub(crate) mod imports {
    pub use crate::error_module_facades::port_index_9fc3a0eae0d5::C_HarnessError as C_HarnessError;
    pub use crate::error_classes::port_index_9fc3a0eae0d5::HarnessError as f_HarnessError;
}
