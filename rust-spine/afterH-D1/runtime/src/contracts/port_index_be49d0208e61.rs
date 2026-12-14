#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_WorkflowEventName {
    #[serde(rename = "workflow/start")] V_workflow_start,
    #[serde(rename = "workflow/phase")] V_workflow_phase,
    #[serde(rename = "workflow/log")] V_workflow_log,
    #[serde(rename = "workflow/agent-start")] V_workflow_agent_start,
    #[serde(rename = "workflow/agent-end")] V_workflow_agent_end,
    #[serde(rename = "workflow/end")] V_workflow_end,
}
impl T_WorkflowEventName {
    pub const ALL: &'static [Self] = &[Self::V_workflow_start, Self::V_workflow_phase, Self::V_workflow_log, Self::V_workflow_agent_start, Self::V_workflow_agent_end, Self::V_workflow_end];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_workflow_start => "workflow/start",
            Self::V_workflow_phase => "workflow/phase",
            Self::V_workflow_log => "workflow/log",
            Self::V_workflow_agent_start => "workflow/agent-start",
            Self::V_workflow_agent_end => "workflow/agent-end",
            Self::V_workflow_end => "workflow/end",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_WorkflowErrorCode {
    #[serde(rename = "SCRIPT_PARSE")] V_SCRIPT_PARSE,
    #[serde(rename = "META_INVALID")] V_META_INVALID,
    #[serde(rename = "INVALID_ARGUMENT")] V_INVALID_ARGUMENT,
    #[serde(rename = "UNSUPPORTED_OPTION")] V_UNSUPPORTED_OPTION,
    #[serde(rename = "UNSUPPORTED_SCHEMA")] V_UNSUPPORTED_SCHEMA,
    #[serde(rename = "AGENT_CAP")] V_AGENT_CAP,
    #[serde(rename = "ITEM_CAP")] V_ITEM_CAP,
    #[serde(rename = "AGENT_START")] V_AGENT_START,
    #[serde(rename = "AGENT_RESULT")] V_AGENT_RESULT,
    #[serde(rename = "RESULT_UNSERIALIZABLE")] V_RESULT_UNSERIALIZABLE,
    #[serde(rename = "CANCELLED")] V_CANCELLED,
    #[serde(rename = "RUN_FAILED")] V_RUN_FAILED,
}
impl T_WorkflowErrorCode {
    pub const ALL: &'static [Self] = &[Self::V_SCRIPT_PARSE, Self::V_META_INVALID, Self::V_INVALID_ARGUMENT, Self::V_UNSUPPORTED_OPTION, Self::V_UNSUPPORTED_SCHEMA, Self::V_AGENT_CAP, Self::V_ITEM_CAP, Self::V_AGENT_START, Self::V_AGENT_RESULT, Self::V_RESULT_UNSERIALIZABLE, Self::V_CANCELLED, Self::V_RUN_FAILED];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_SCRIPT_PARSE => "SCRIPT_PARSE",
            Self::V_META_INVALID => "META_INVALID",
            Self::V_INVALID_ARGUMENT => "INVALID_ARGUMENT",
            Self::V_UNSUPPORTED_OPTION => "UNSUPPORTED_OPTION",
            Self::V_UNSUPPORTED_SCHEMA => "UNSUPPORTED_SCHEMA",
            Self::V_AGENT_CAP => "AGENT_CAP",
            Self::V_ITEM_CAP => "ITEM_CAP",
            Self::V_AGENT_START => "AGENT_START",
            Self::V_AGENT_RESULT => "AGENT_RESULT",
            Self::V_RESULT_UNSERIALIZABLE => "RESULT_UNSERIALIZABLE",
            Self::V_CANCELLED => "CANCELLED",
            Self::V_RUN_FAILED => "RUN_FAILED",
        }
    }
}
