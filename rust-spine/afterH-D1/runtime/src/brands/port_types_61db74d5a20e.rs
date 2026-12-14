#![allow(non_camel_case_types, non_snake_case)]
pub type T_WorkflowRunId = crate::brand::BrandedString<super::B_WorkflowRunId>;
pub fn f_WorkflowRunId(value: crate::wire::WireText) -> T_WorkflowRunId { T_WorkflowRunId::new(value) }
