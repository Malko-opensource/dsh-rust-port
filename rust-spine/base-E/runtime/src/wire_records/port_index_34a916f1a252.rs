#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_Config {
    #[serde(rename = "vmTimeoutMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_vmTimeoutMs: MaybeMissing<WireNumber>,
    #[serde(rename = "clientInspectTimeoutMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_clientInspectTimeoutMs: MaybeMissing<WireNumber>,
});
pub use crate::wire_records::port_registry_e11d3a56aaa3::T_DynamicCordisDefineReceipt as T_DynamicCordisDefineReceipt;
pub use crate::wire_records::port_registry_e11d3a56aaa3::T_DynamicCordisDefineRequest as T_DynamicCordisDefineRequest;
pub use crate::wire_records::port_registry_e11d3a56aaa3::T_DynamicCordisDefinition as T_DynamicCordisDefinition;
pub use crate::wire_records::port_registry_e11d3a56aaa3::T_DynamicCordisPackageInspection as T_DynamicCordisPackageInspection;
pub use crate::wire_records::port_registry_e11d3a56aaa3::T_DynamicCordisPluginInspection as T_DynamicCordisPluginInspection;
pub use crate::wire_records::port_registry_e11d3a56aaa3::T_DynamicCordisReference as T_DynamicCordisReference;
pub use crate::wire_records::port_inspect_registry_10067f6789a9::T_InspectErrorCode as T_InspectErrorCode;
pub use crate::wire_records::port_guard_ac63fff0d692::T_PluginToolErrorCode as T_PluginToolErrorCode;
