#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_DynamicCordisDefinition {
    #[serde(rename = "packageId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_packageId: crate::brands::port_types_cf812e508f36::T_CordisDynamicPackageId,
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "purpose", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_purpose: WireText,
    #[serde(rename = "hostCode", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_hostCode: MaybeMissing<WireText>,
    #[serde(rename = "clientCode", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_clientCode: MaybeMissing<WireText>,
});
crate::named_wire_record!(T_DynamicCordisPendingRequest {
    #[serde(rename = "agentId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_agentId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
    #[serde(rename = "pluginId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_pluginId: crate::brands::port_types_cf812e508f36::T_CordisDynamicPluginId,
    #[serde(rename = "packageId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_packageId: crate::brands::port_types_cf812e508f36::T_CordisDynamicPackageId,
    #[serde(rename = "pluginRunId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_pluginRunId: crate::brands::port_types_cf812e508f36::T_CordisDynamicPluginRunId,
    #[serde(rename = "mode", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_mode: crate::wire_records::port_types_cf812e508f36::T_CordisDynamicRunMode,
    #[serde(rename = "requiresApproval", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_requiresApproval: bool,
});
crate::wire_choices!(N_50_N_42_N_28_T_DynamicCordisDefineRequest_f_plugin_V0_f_kind, V0 => "new");
crate::named_wire_record!(N_42_N_28_T_DynamicCordisDefineRequest_f_plugin_V0 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_50_N_42_N_28_T_DynamicCordisDefineRequest_f_plugin_V0_f_kind,
    #[serde(rename = "idPrefix", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_idPrefix: WireText,
});
crate::wire_choices!(N_50_N_42_N_28_T_DynamicCordisDefineRequest_f_plugin_V1_f_kind, V0 => "existing");
crate::named_wire_record!(N_42_N_28_T_DynamicCordisDefineRequest_f_plugin_V1 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_50_N_42_N_28_T_DynamicCordisDefineRequest_f_plugin_V1_f_kind,
    #[serde(rename = "pluginId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_pluginId: crate::brands::port_types_cf812e508f36::T_CordisDynamicPluginId,
});
crate::tagged_wire_union!(N_28_T_DynamicCordisDefineRequest_f_plugin, "kind",
    V0(N_42_N_28_T_DynamicCordisDefineRequest_f_plugin_V0) => ["new"],
    V1(N_42_N_28_T_DynamicCordisDefineRequest_f_plugin_V1) => ["existing"],
);
impl N_28_T_DynamicCordisDefineRequest_f_plugin {
    pub fn from_new(f_idPrefix: WireText) -> Self { Self::V0(N_42_N_28_T_DynamicCordisDefineRequest_f_plugin_V0 { f_kind: N_50_N_42_N_28_T_DynamicCordisDefineRequest_f_plugin_V0_f_kind::V0, f_idPrefix }) }
    pub fn from_existing(f_pluginId: crate::brands::port_types_cf812e508f36::T_CordisDynamicPluginId) -> Self { Self::V1(N_42_N_28_T_DynamicCordisDefineRequest_f_plugin_V1 { f_kind: N_50_N_42_N_28_T_DynamicCordisDefineRequest_f_plugin_V1_f_kind::V0, f_pluginId }) }
}
crate::named_wire_record!(N_28_T_DynamicCordisDefineRequest_f_code {
    #[serde(rename = "host", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_host: MaybeMissing<WireText>,
    #[serde(rename = "client", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_client: MaybeMissing<WireText>,
});
crate::named_wire_record!(T_DynamicCordisDefineRequest {
    #[serde(rename = "sessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
    #[serde(rename = "plugin", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_plugin: N_28_T_DynamicCordisDefineRequest_f_plugin,
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "purpose", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_purpose: WireText,
    #[serde(rename = "code", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_code: N_28_T_DynamicCordisDefineRequest_f_code,
});
crate::named_wire_record!(T_DynamicCordisDefineReceipt {
    #[serde(rename = "pluginId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_pluginId: crate::brands::port_types_cf812e508f36::T_CordisDynamicPluginId,
    #[serde(rename = "packageId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_packageId: crate::brands::port_types_cf812e508f36::T_CordisDynamicPackageId,
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "purpose", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_purpose: WireText,
    #[serde(rename = "hasHostHalf", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_hasHostHalf: bool,
    #[serde(rename = "hasClientHalf", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_hasClientHalf: bool,
});
crate::named_wire_record!(N_24_T_DynamicCordisReference_f_activeRun {
    #[serde(rename = "pluginRunId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_pluginRunId: crate::brands::port_types_cf812e508f36::T_CordisDynamicPluginRunId,
    #[serde(rename = "packageId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_packageId: crate::brands::port_types_cf812e508f36::T_CordisDynamicPackageId,
});
crate::named_wire_record!(T_DynamicCordisReference {
    #[serde(rename = "pluginId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_pluginId: crate::brands::port_types_cf812e508f36::T_CordisDynamicPluginId,
    #[serde(rename = "packageId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_packageId: crate::brands::port_types_cf812e508f36::T_CordisDynamicPackageId,
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "purpose", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_purpose: WireText,
    #[serde(rename = "currentPackageId", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_currentPackageId: MaybeMissing<crate::brands::port_types_cf812e508f36::T_CordisDynamicPackageId>,
    #[serde(rename = "nextPackageId", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_nextPackageId: MaybeMissing<crate::brands::port_types_cf812e508f36::T_CordisDynamicPackageId>,
    #[serde(rename = "activeRun", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_activeRun: MaybeMissing<N_24_T_DynamicCordisReference_f_activeRun>,
    #[serde(rename = "latestRun", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_latestRun: MaybeMissing<crate::wire_records::port_types_cf812e508f36::T_DynamicCordisRunAttempt>,
});
crate::named_wire_record!(N_31_T_DynamicCordisPluginInspection_f_activeRun {
    #[serde(rename = "pluginRunId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_pluginRunId: crate::brands::port_types_cf812e508f36::T_CordisDynamicPluginRunId,
    #[serde(rename = "packageId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_packageId: crate::brands::port_types_cf812e508f36::T_CordisDynamicPackageId,
});
crate::named_wire_record!(N_47_N_31_T_DynamicCordisPluginInspection_f_packages_item {
    #[serde(rename = "packageId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_packageId: crate::brands::port_types_cf812e508f36::T_CordisDynamicPackageId,
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "purpose", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_purpose: WireText,
    #[serde(rename = "hasHostHalf", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_hasHostHalf: bool,
    #[serde(rename = "hasClientHalf", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_hasClientHalf: bool,
});
crate::named_wire_record!(T_DynamicCordisPluginInspection {
    #[serde(rename = "pluginId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_pluginId: crate::brands::port_types_cf812e508f36::T_CordisDynamicPluginId,
    #[serde(rename = "packageId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_packageId: crate::brands::port_types_cf812e508f36::T_CordisDynamicPackageId,
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "purpose", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_purpose: WireText,
    #[serde(rename = "currentPackageId", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_currentPackageId: MaybeMissing<crate::brands::port_types_cf812e508f36::T_CordisDynamicPackageId>,
    #[serde(rename = "nextPackageId", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_nextPackageId: MaybeMissing<crate::brands::port_types_cf812e508f36::T_CordisDynamicPackageId>,
    #[serde(rename = "activeRun", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_activeRun: MaybeMissing<N_31_T_DynamicCordisPluginInspection_f_activeRun>,
    #[serde(rename = "latestRun", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_latestRun: MaybeMissing<crate::wire_records::port_types_cf812e508f36::T_DynamicCordisRunAttempt>,
    #[serde(rename = "packages", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_packages: Vec<N_47_N_31_T_DynamicCordisPluginInspection_f_packages_item>,
});
crate::named_wire_record!(N_32_T_DynamicCordisPackageInspection_f_activeRun {
    #[serde(rename = "pluginRunId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_pluginRunId: crate::brands::port_types_cf812e508f36::T_CordisDynamicPluginRunId,
    #[serde(rename = "packageId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_packageId: crate::brands::port_types_cf812e508f36::T_CordisDynamicPackageId,
});
crate::named_wire_record!(N_32_T_DynamicCordisPackageInspection_f_code {
    #[serde(rename = "host", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_host: MaybeMissing<WireText>,
    #[serde(rename = "client", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_client: MaybeMissing<WireText>,
});
crate::named_wire_record!(T_DynamicCordisPackageInspection {
    #[serde(rename = "pluginId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_pluginId: crate::brands::port_types_cf812e508f36::T_CordisDynamicPluginId,
    #[serde(rename = "packageId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_packageId: crate::brands::port_types_cf812e508f36::T_CordisDynamicPackageId,
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "purpose", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_purpose: WireText,
    #[serde(rename = "currentPackageId", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_currentPackageId: MaybeMissing<crate::brands::port_types_cf812e508f36::T_CordisDynamicPackageId>,
    #[serde(rename = "nextPackageId", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_nextPackageId: MaybeMissing<crate::brands::port_types_cf812e508f36::T_CordisDynamicPackageId>,
    #[serde(rename = "activeRun", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_activeRun: MaybeMissing<N_32_T_DynamicCordisPackageInspection_f_activeRun>,
    #[serde(rename = "latestRun", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_latestRun: MaybeMissing<crate::wire_records::port_types_cf812e508f36::T_DynamicCordisRunAttempt>,
    #[serde(rename = "code", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_code: N_32_T_DynamicCordisPackageInspection_f_code,
});
