#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_WorkflowEventName, V0 => "workflow/start", V1 => "workflow/phase", V2 => "workflow/log", V3 => "workflow/agent-start", V4 => "workflow/agent-end", V5 => "workflow/end");
crate::wire_choices!(T_WorkflowErrorCode, V0 => "SCRIPT_PARSE", V1 => "META_INVALID", V2 => "INVALID_ARGUMENT", V3 => "UNSUPPORTED_OPTION", V4 => "UNSUPPORTED_SCHEMA", V5 => "AGENT_CAP", V6 => "ITEM_CAP", V7 => "AGENT_START", V8 => "AGENT_RESULT", V9 => "RESULT_UNSERIALIZABLE", V10 => "CANCELLED", V11 => "RUN_FAILED");
pub use crate::wire_records::port_types_61db74d5a20e::T_WorkflowAgentEndInfo as T_WorkflowAgentEndInfo;
pub use crate::wire_records::port_types_61db74d5a20e::T_WorkflowAgentInfo as T_WorkflowAgentInfo;
pub use crate::wire_records::port_types_61db74d5a20e::T_WorkflowAgentOutcome as T_WorkflowAgentOutcome;
pub use crate::wire_records::port_types_61db74d5a20e::T_WorkflowMeta as T_WorkflowMeta;
pub use crate::wire_records::port_types_61db74d5a20e::T_WorkflowPhase as T_WorkflowPhase;
pub use crate::wire_records::port_types_61db74d5a20e::T_WorkflowResultInfo as T_WorkflowResultInfo;
pub use crate::wire_records::port_types_61db74d5a20e::T_WorkflowRunInfo as T_WorkflowRunInfo;
pub use crate::wire_records::port_types_61db74d5a20e::T_WorkflowStopReason as T_WorkflowStopReason;
