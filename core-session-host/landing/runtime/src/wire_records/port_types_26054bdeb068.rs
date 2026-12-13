#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_ToolWorkflowRunStartData {
    #[serde(rename = "runId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_runId: crate::brands::port_types_61db74d5a20e::T_WorkflowRunId,
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
});
crate::named_wire_record!(T_ToolWorkflowAgentStartData {
    #[serde(rename = "runId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_runId: crate::brands::port_types_61db74d5a20e::T_WorkflowRunId,
    #[serde(rename = "seq", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_seq: WireNumber,
    #[serde(rename = "label", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_label: WireText,
    #[serde(rename = "phase", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_phase: MaybeMissing<WireText>,
    #[serde(rename = "childId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_childId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
});
crate::named_wire_record!(T_ToolWorkflowAgentEndData {
    #[serde(rename = "runId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_runId: crate::brands::port_types_61db74d5a20e::T_WorkflowRunId,
    #[serde(rename = "seq", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_seq: WireNumber,
    #[serde(rename = "outcome", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_outcome: crate::wire_records::port_types_61db74d5a20e::T_WorkflowAgentOutcome,
});
crate::named_wire_record!(T_ToolWorkflowRunEndData {
    #[serde(rename = "runId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_runId: crate::brands::port_types_61db74d5a20e::T_WorkflowRunId,
    #[serde(rename = "stopReason", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_stopReason: crate::wire_records::port_types_61db74d5a20e::T_WorkflowStopReason,
});
pub type T_SessionEvent_e600ca7f892a = T_ToolWorkflowRunStartData;
pub type T_SessionEvent_fa294ae66b15 = T_ToolWorkflowAgentStartData;
pub type T_SessionEvent_58ab0405ca5f = T_ToolWorkflowAgentEndData;
pub type T_SessionEvent_83f3113cfe65 = T_ToolWorkflowRunEndData;

pub fn event_SessionEvent_e600ca7f892a(payload: &T_SessionEvent_e600ca7f892a) -> Result<crate::sqlite_sessions::SessionEventInput, String> {
    crate::sqlite_sessions::SessionEventInput::from_payload(crate::wire::WireText(vec![116, 111, 111, 108, 45, 119, 111, 114, 107, 102, 108, 111, 119, 47, 114, 117, 110, 45, 115, 116, 97, 114, 116]), payload)
}

pub fn event_SessionEvent_fa294ae66b15(payload: &T_SessionEvent_fa294ae66b15) -> Result<crate::sqlite_sessions::SessionEventInput, String> {
    crate::sqlite_sessions::SessionEventInput::from_payload(crate::wire::WireText(vec![116, 111, 111, 108, 45, 119, 111, 114, 107, 102, 108, 111, 119, 47, 97, 103, 101, 110, 116, 45, 115, 116, 97, 114, 116]), payload)
}

pub fn event_SessionEvent_58ab0405ca5f(payload: &T_SessionEvent_58ab0405ca5f) -> Result<crate::sqlite_sessions::SessionEventInput, String> {
    crate::sqlite_sessions::SessionEventInput::from_payload(crate::wire::WireText(vec![116, 111, 111, 108, 45, 119, 111, 114, 107, 102, 108, 111, 119, 47, 97, 103, 101, 110, 116, 45, 101, 110, 100]), payload)
}

pub fn event_SessionEvent_83f3113cfe65(payload: &T_SessionEvent_83f3113cfe65) -> Result<crate::sqlite_sessions::SessionEventInput, String> {
    crate::sqlite_sessions::SessionEventInput::from_payload(crate::wire::WireText(vec![116, 111, 111, 108, 45, 119, 111, 114, 107, 102, 108, 111, 119, 47, 114, 117, 110, 45, 101, 110, 100]), payload)
}
