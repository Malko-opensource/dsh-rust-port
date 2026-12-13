#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
pub type T_TokenMeterConfig = crate::wire::WireMap<crate::wire::Never>;
crate::wire_choices!(N_34_N_26_T_TokenMeasurementBaseline_V0_f_kind, V0 => "none");
crate::named_wire_record!(N_26_T_TokenMeasurementBaseline_V0 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_34_N_26_T_TokenMeasurementBaseline_V0_f_kind,
    #[serde(rename = "tokens", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_tokens: crate::wire::LiteralInteger<0>,
});
crate::wire_choices!(N_34_N_26_T_TokenMeasurementBaseline_V1_f_kind, V0 => "estimated");
crate::named_wire_record!(N_26_T_TokenMeasurementBaseline_V1 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_34_N_26_T_TokenMeasurementBaseline_V1_f_kind,
    #[serde(rename = "tokens", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_tokens: WireNumber,
});
crate::wire_choices!(N_34_N_26_T_TokenMeasurementBaseline_V2_f_kind, V0 => "usage");
crate::named_wire_record!(N_26_T_TokenMeasurementBaseline_V2 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_34_N_26_T_TokenMeasurementBaseline_V2_f_kind,
    #[serde(rename = "tokens", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_tokens: WireNumber,
    #[serde(rename = "usage", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_usage: crate::wire_records::port_types_bc0471a62bde::T_TokenUsage,
});
crate::tagged_wire_union!(T_TokenMeasurementBaseline, "kind",
    V0(N_26_T_TokenMeasurementBaseline_V0) => ["none"],
    V1(N_26_T_TokenMeasurementBaseline_V1) => ["estimated"],
    V2(N_26_T_TokenMeasurementBaseline_V2) => ["usage"],
);
impl T_TokenMeasurementBaseline {
    pub fn from_none(f_tokens: crate::wire::LiteralInteger<0>) -> Self { Self::V0(N_26_T_TokenMeasurementBaseline_V0 { f_kind: N_34_N_26_T_TokenMeasurementBaseline_V0_f_kind::V0, f_tokens }) }
    pub fn from_estimated(f_tokens: WireNumber) -> Self { Self::V1(N_26_T_TokenMeasurementBaseline_V1 { f_kind: N_34_N_26_T_TokenMeasurementBaseline_V1_f_kind::V0, f_tokens }) }
    pub fn from_usage(f_tokens: WireNumber, f_usage: crate::wire_records::port_types_bc0471a62bde::T_TokenUsage) -> Self { Self::V2(N_26_T_TokenMeasurementBaseline_V2 { f_kind: N_34_N_26_T_TokenMeasurementBaseline_V2_f_kind::V0, f_tokens, f_usage }) }
}
crate::named_wire_record!(T_TokenSurfaceNode {
    #[serde(rename = "seq", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_seq: crate::brands::port_types_22a48cfd3f08::T_SessionSeq,
    #[serde(rename = "tokens", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_tokens: WireNumber,
    #[serde(rename = "heuristicTokens", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_heuristicTokens: WireNumber,
});
crate::named_wire_record!(T_TokenMeasurement {
    #[serde(rename = "logRevision", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_logRevision: crate::brands::port_types_22a48cfd3f08::T_SessionLogOffset,
    #[serde(rename = "baseline", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_baseline: T_TokenMeasurementBaseline,
    #[serde(rename = "surfaceDeltaTokens", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_surfaceDeltaTokens: WireNumber,
    #[serde(rename = "totalTokens", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_totalTokens: WireNumber,
    #[serde(rename = "surfaceTokens", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_surfaceTokens: WireNumber,
    #[serde(rename = "nodes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_nodes: Vec<T_TokenSurfaceNode>,
});
pub use crate::wire_records::port_projection_539a1177c833::T_ContextBreakdownProjection as T_ContextBreakdownProjection;
pub use crate::wire_records::port_projection_539a1177c833::T_ContextPressureProjection as T_ContextPressureProjection;
pub use crate::wire_records::port_projection_539a1177c833::T_TokenUsageProjection as T_TokenUsageProjection;
