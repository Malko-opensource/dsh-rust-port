#![allow(non_camel_case_types, non_snake_case)]
pub type T_SubagentRunId = crate::brand::BrandedString<super::B_SubagentRunId>;
pub fn f_SubagentRunId(value: crate::wire::WireText) -> T_SubagentRunId { T_SubagentRunId::new(value) }
