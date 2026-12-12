#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_22_T_ProfileRecomposition_f_restartReason, V0 => "package-moved");
crate::named_wire_record!(T_ProfileRecomposition {
    #[serde(rename = "warnings", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_warnings: Vec<WireText>,
    #[serde(rename = "restartReason", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_restartReason: MaybeMissing<N_22_T_ProfileRecomposition_f_restartReason>,
});
crate::wire_choices!(T_FailLoudEvent, V0 => "unhandledRejection", V1 => "uncaughtException");
pub use crate::wire_records::port_startup_diagnostics_4e475bc8aff9::T_StartupCompositionDiagnostic as T_StartupCompositionDiagnostic;
pub use crate::wire_records::port_startup_diagnostics_4e475bc8aff9::T_StartupPluginState as T_StartupPluginState;
pub use crate::wire_records::port_startup_diagnostics_4e475bc8aff9::T_StartupServiceState as T_StartupServiceState;
pub use crate::wire_records::port_profile_context_79d7a32926cd::T_ProfilePnpmInvocation as T_ProfilePnpmInvocation;
pub use crate::wire_records::port_plugin_compatibility_15b926a1d270::T_PluginCompatibility as T_PluginCompatibility;
pub use crate::wire_records::port_profile_compatibility_7c390150607a::T_ProfileCompatibility as T_ProfileCompatibility;
pub use crate::wire_records::port_profile_plugins_58848dd4bbac::T_ProfilePluginLocation as T_ProfilePluginLocation;
pub use crate::wire_records::port_profile_plugins_58848dd4bbac::T_ProfilePluginDependency as T_ProfilePluginDependency;
pub use crate::wire_records::port_profile_8e680696709e::T_SkippedBundle as T_SkippedBundle;
pub use crate::wire_records::port_profile_8e680696709e::T_LinkedRoot as T_LinkedRoot;
pub use crate::wire_records::port_profile_8e680696709e::T_BundlePlugin as T_BundlePlugin;
