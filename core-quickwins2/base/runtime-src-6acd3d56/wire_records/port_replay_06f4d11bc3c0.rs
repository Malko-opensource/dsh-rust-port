#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_25_N_17_T_PiAiReplayBlock_V0_f_type, V0 => "text");
crate::named_wire_record!(N_17_T_PiAiReplayBlock_V0 {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_25_N_17_T_PiAiReplayBlock_V0_f_type,
    #[serde(rename = "textSignature", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_textSignature: MaybeMissing<WireText>,
});
crate::wire_choices!(N_25_N_17_T_PiAiReplayBlock_V1_f_type, V0 => "reasoning");
crate::named_wire_record!(N_17_T_PiAiReplayBlock_V1 {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_25_N_17_T_PiAiReplayBlock_V1_f_type,
    #[serde(rename = "thinkingSignature", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_thinkingSignature: MaybeMissing<WireText>,
    #[serde(rename = "redacted", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_redacted: MaybeMissing<bool>,
});
crate::wire_choices!(N_25_N_17_T_PiAiReplayBlock_V2_f_type, V0 => "tool-call");
crate::named_wire_record!(N_17_T_PiAiReplayBlock_V2 {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_25_N_17_T_PiAiReplayBlock_V2_f_type,
    #[serde(rename = "thoughtSignature", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_thoughtSignature: MaybeMissing<WireText>,
    #[serde(rename = "namespace", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_namespace: MaybeMissing<WireText>,
});
crate::tagged_wire_union!(T_PiAiReplayBlock, "type",
    V0(N_17_T_PiAiReplayBlock_V0) => ["text"],
    V1(N_17_T_PiAiReplayBlock_V1) => ["reasoning"],
    V2(N_17_T_PiAiReplayBlock_V2) => ["tool-call"],
);
impl T_PiAiReplayBlock {
    pub fn from_text(f_textSignature: MaybeMissing<WireText>) -> Self { Self::V0(N_17_T_PiAiReplayBlock_V0 { f_type: N_25_N_17_T_PiAiReplayBlock_V0_f_type::V0, f_textSignature }) }
    pub fn from_reasoning(f_thinkingSignature: MaybeMissing<WireText>, f_redacted: MaybeMissing<bool>) -> Self { Self::V1(N_17_T_PiAiReplayBlock_V1 { f_type: N_25_N_17_T_PiAiReplayBlock_V1_f_type::V0, f_thinkingSignature, f_redacted }) }
}
