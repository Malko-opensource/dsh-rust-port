#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_HookDialect, V0 => "claude-code", V1 => "codex");
crate::named_wire_record!(T_CommandHook {
    #[serde(rename = "command", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_command: WireText,
    #[serde(rename = "timeoutSec", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_timeoutSec: MaybeMissing<WireNumber>,
});
crate::named_wire_record!(T_MatcherGroup {
    #[serde(rename = "matcher", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_matcher: MaybeMissing<WireText>,
    #[serde(rename = "hooks", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_hooks: Vec<T_CommandHook>,
});
crate::wire_choices!(T_MatcherMode, V0 => "claude-code", V1 => "codex");
crate::named_wire_record!(T_SessionEvent_62b64eb16057 {
    #[serde(rename = "turn", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_turn: WireNumber,
    #[serde(rename = "point", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_point: WireText,
    #[serde(rename = "dialect", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_dialect: T_HookDialect,
    #[serde(rename = "matcher", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_matcher: MaybeMissing<WireText>,
    #[serde(rename = "handlerId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_handlerId: WireText,
});
crate::named_wire_record!(T_SessionEvent_23dee07cec97 {
    #[serde(rename = "turn", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_turn: WireNumber,
    #[serde(rename = "point", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_point: WireText,
    #[serde(rename = "handlerId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_handlerId: WireText,
    #[serde(rename = "decision", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_decision: WireText,
    #[serde(rename = "exitCode", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_exitCode: MaybeMissing<WireNumber>,
    #[serde(rename = "stderrSummary", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_stderrSummary: MaybeMissing<WireText>,
    #[serde(rename = "durationMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_durationMs: WireNumber,
});

pub fn event_SessionEvent_62b64eb16057(payload: &T_SessionEvent_62b64eb16057) -> Result<crate::sqlite_sessions::SessionEventInput, String> {
    crate::sqlite_sessions::SessionEventInput::from_payload(crate::wire::WireText(vec![104, 111, 111, 107, 47, 105, 110, 118, 111, 107, 101, 100]), payload)
}

pub fn event_SessionEvent_23dee07cec97(payload: &T_SessionEvent_23dee07cec97) -> Result<crate::sqlite_sessions::SessionEventInput, String> {
    crate::sqlite_sessions::SessionEventInput::from_payload(crate::wire::WireText(vec![104, 111, 111, 107, 47, 114, 101, 115, 117, 108, 116]), payload)
}
