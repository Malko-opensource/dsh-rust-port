#![allow(non_camel_case_types, non_snake_case)]
pub type T_MessageId = crate::brand::BrandedString<super::B_MessageId>;
pub type T_ToolCallId = crate::brand::BrandedString<super::B_ToolCallId>;
pub type T_ProviderRequestId = crate::brand::BrandedString<super::B_ProviderRequestId>;
pub type T_LlmAttemptId = crate::brand::BrandedString<super::B_LlmAttemptId>;
pub type T_ReasoningEffortId = crate::brand::BrandedString<super::B_ReasoningEffortId>;
pub fn f_MessageId(value: crate::wire::WireText) -> T_MessageId { T_MessageId::new(value) }
pub fn f_ToolCallId(value: crate::wire::WireText) -> T_ToolCallId { T_ToolCallId::new(value) }
pub fn f_ProviderRequestId(value: crate::wire::WireText) -> T_ProviderRequestId { T_ProviderRequestId::new(value) }
pub fn f_LlmAttemptId(value: crate::wire::WireText) -> T_LlmAttemptId { T_LlmAttemptId::new(value) }
pub fn f_ReasoningEffortId(value: crate::wire::WireText) -> T_ReasoningEffortId { T_ReasoningEffortId::new(value) }
