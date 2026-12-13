#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_TypertGatewayBindingOptions {
    #[serde(rename = "namespace", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_namespace: MaybeMissing<WireText>,
});
crate::wire_choices!(N_32_N_24_T_RemoteInvocationMarker_V0_f_kind, V0 => "direct");
crate::named_wire_record!(N_24_T_RemoteInvocationMarker_V0 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_32_N_24_T_RemoteInvocationMarker_V0_f_kind,
});
crate::wire_choices!(N_32_N_24_T_RemoteInvocationMarker_V1_f_kind, V0 => "context");
crate::named_wire_record!(N_24_T_RemoteInvocationMarker_V1 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_32_N_24_T_RemoteInvocationMarker_V1_f_kind,
    #[serde(rename = "context", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_context: WireText,
});
crate::tagged_wire_union!(T_RemoteInvocationMarker, "kind",
    V0(N_24_T_RemoteInvocationMarker_V0) => ["direct"],
    V1(N_24_T_RemoteInvocationMarker_V1) => ["context"],
);
impl T_RemoteInvocationMarker {
    pub fn from_direct() -> Self { Self::V0(N_24_T_RemoteInvocationMarker_V0 { f_kind: N_32_N_24_T_RemoteInvocationMarker_V0_f_kind::V0 }) }
    pub fn from_context(f_context: WireText) -> Self { Self::V1(N_24_T_RemoteInvocationMarker_V1 { f_kind: N_32_N_24_T_RemoteInvocationMarker_V1_f_kind::V0, f_context }) }
}
pub use crate::wire_records::port_types_985b0253175b::T_InvocationSourceLocation as T_InvocationSourceLocation;
pub use crate::brands::port_types_985b0253175b::T_PeerId as T_PeerId;
pub use crate::wire_records::port_types_985b0253175b::T_RemoteUplinkWindow as T_RemoteUplinkWindow;
pub use crate::wire_records::port_types_985b0253175b::T_TypertLookupDefinition as T_TypertLookupDefinition;
pub use crate::wire_records::port_types_985b0253175b::T_TypertRemoteInputOptions as T_TypertRemoteInputOptions;
pub use crate::wire_records::port_types_985b0253175b::T_TypertRegistryChange as T_TypertRegistryChange;
