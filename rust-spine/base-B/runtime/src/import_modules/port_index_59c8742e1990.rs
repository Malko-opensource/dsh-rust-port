//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub use crate::error_classes::port_error_2152d335995f::C_PluginManagerError as C_PluginManagerError;
pub use crate::error_classes::port_error_2152d335995f::PluginManagerError as f_PluginManagerError;
pub use crate::error_classes::port_install_spec_b09c20d57686::C_InvalidInstallSpecError as C_InvalidInstallSpecError;
pub use crate::error_classes::port_install_spec_b09c20d57686::InvalidInstallSpecError as f_InvalidInstallSpecError;
pub use crate::error_classes::port_error_2152d335995f::T_PluginManagerError as T_PluginManagerError;
pub use crate::contracts::port_error_2152d335995f::T_PluginManagerErrorCode as T_PluginManagerErrorCode;
pub use crate::error_classes::port_install_spec_b09c20d57686::T_InvalidInstallSpecError as T_InvalidInstallSpecError;
pub use crate::wire_records::port_install_spec_b09c20d57686::T_ParsedInstallSpec as T_ParsedInstallSpec;
pub use crate::wire_records::port_index_59c8742e1990::T_Config as T_Config;
pub use crate::brands::port_types_f6f9bbd05c16::T_PluginEntryId as T_PluginEntryId;
pub use crate::contracts::port_types_cf1e3fe8b033::T_ReadOnlyReason as T_ReadOnlyReason;
pub use crate::wire_records::port_types_cf1e3fe8b033::T_IncompatiblePlugin as T_IncompatiblePlugin;
pub use crate::wire_records::port_types_cf1e3fe8b033::T_ManagementError as T_ManagementError;
pub use crate::contracts::port_types_cf1e3fe8b033::T_RestartReason as T_RestartReason;
pub use crate::wire_records::port_types_cf1e3fe8b033::T_Registry as T_Registry;
pub use crate::wire_records::port_types_cf1e3fe8b033::T_PluginRegistries as T_PluginRegistries;
pub use crate::contracts::port_types_cf1e3fe8b033::T_PluginInstallFailureKind as T_PluginInstallFailureKind;
pub use crate::wire_records::port_types_cf1e3fe8b033::T_PackageResult as T_PackageResult;
pub use crate::wire_records::port_types_cf1e3fe8b033::T_ChangeResult as T_ChangeResult;
pub use crate::brands::port_types_cf1e3fe8b033::T_PluginInstallRequestId as T_PluginInstallRequestId;
pub use crate::wire_records::port_types_cf1e3fe8b033::T_InstallBundleOptions as T_InstallBundleOptions;
pub use crate::wire_records::port_types_cf1e3fe8b033::T_InspectOptions as T_InspectOptions;
pub use crate::contracts::port_types_cf1e3fe8b033::T_InstallSpecKind as T_InstallSpecKind;
pub use crate::contracts::port_types_cf1e3fe8b033::T_PluginInspectProblem as T_PluginInspectProblem;
pub use crate::wire_records::port_types_cf1e3fe8b033::T_PluginSpecInspection as T_PluginSpecInspection;
pub use crate::wire_records::port_types_cf1e3fe8b033::T_RegistryAttempt as T_RegistryAttempt;
pub use crate::wire_records::port_types_cf1e3fe8b033::T_PluginVersion as T_PluginVersion;
pub use crate::wire_records::port_types_cf1e3fe8b033::T_PluginVersionList as T_PluginVersionList;
pub use crate::wire_records::port_types_cf1e3fe8b033::T_ListVersionsOptions as T_ListVersionsOptions;
pub use crate::wire_records::port_types_cf1e3fe8b033::T_UpdateBundleOptions as T_UpdateBundleOptions;
pub use crate::contracts::port_types_cf1e3fe8b033::T_PluginUpdateStep as T_PluginUpdateStep;
pub use crate::wire_records::port_types_cf1e3fe8b033::T_PluginUpdateProgress as T_PluginUpdateProgress;
pub use crate::wire_records::port_types_cf1e3fe8b033::T_PluginUpdateResult as T_PluginUpdateResult;
pub use crate::wire_records::port_types_cf1e3fe8b033::T_PluginInstallProgress as T_PluginInstallProgress;
pub use crate::wire_records::port_types_cf1e3fe8b033::T_PluginInstallCancellation as T_PluginInstallCancellation;
pub use crate::wire_records::port_types_cf1e3fe8b033::T_PluginInstallLogChunk as T_PluginInstallLogChunk;
pub use crate::wire_records::port_types_cf1e3fe8b033::T_BundleDetail as T_BundleDetail;
pub use crate::wire_records::port_types_cf1e3fe8b033::T_PluginChange as T_PluginChange;
pub use crate::brands::port_types_cf1e3fe8b033::T_PluginOperationId as T_PluginOperationId;
pub use crate::wire_records::port_types_cf1e3fe8b033::T_PluginOperation as T_PluginOperation;
pub(crate) mod imports {
    pub use crate::scalar_declarations::port_index_50088bb7af31::C_MAX_TIMER_DELAY_MS as C_MAX_TIMER_DELAY_MS;
    pub fn C_OFFICIAL_ON_DEMAND_CATALOG(realm:&mut crate::data_values::Modules) -> crate::data_values::Value {
        realm.load("packages/util/official-bundles/src/catalog.generated.ts").expect("generated module")["OFFICIAL_ON_DEMAND_CATALOG"].clone()
    }
    pub use crate::error_classes::port_install_spec_b09c20d57686::C_InvalidInstallSpecError as C_InvalidInstallSpecError;
    pub use crate::error_classes::port_install_spec_b09c20d57686::InvalidInstallSpecError as f_InvalidInstallSpecError;
    pub use crate::scalar_declarations::port_registry_47e56a9d93ca::C_NPMMIRROR_REGISTRY as C_NPMMIRROR_REGISTRY;
    pub use crate::import_modules::port_patch_8a90bbdf442f::f_flatten as f_flatten;
    pub use crate::native_value_bodies::port_failure_7cbb3dacebc1::f_incompatiblePlugin as f_incompatiblePlugin;
    pub use crate::error_classes::port_error_2152d335995f::C_PluginManagerError as C_PluginManagerError;
    pub use crate::error_classes::port_error_2152d335995f::PluginManagerError as f_PluginManagerError;
    pub use crate::import_modules::port_error_2152d335995f::f_readProfileState as f_readProfileState;
}
