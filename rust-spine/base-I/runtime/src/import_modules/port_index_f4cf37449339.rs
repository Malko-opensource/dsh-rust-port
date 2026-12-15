//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub use crate::error_classes::port_error_00a77e0fa810::C_PluginMarketError as C_PluginMarketError;
pub use crate::error_classes::port_error_00a77e0fa810::PluginMarketError as f_PluginMarketError;
pub use crate::error_classes::port_error_00a77e0fa810::T_PluginMarketError as T_PluginMarketError;
pub use crate::contracts::port_error_00a77e0fa810::T_PluginMarketErrorCode as T_PluginMarketErrorCode;
pub use crate::contracts::port_types_c8ea09545682::T_MarketInstallationStatus as T_MarketInstallationStatus;
pub use crate::wire_records::port_types_c8ea09545682::T_MarketInstallation as T_MarketInstallation;
pub use crate::wire_records::port_types_c8ea09545682::T_MarketCompatibility as T_MarketCompatibility;
pub use crate::wire_records::port_types_c8ea09545682::T_MarketListingVersion as T_MarketListingVersion;
pub use crate::wire_records::port_types_c8ea09545682::T_MarketSort as T_MarketSort;
pub use crate::wire_records::port_types_c8ea09545682::T_MarketQuery as T_MarketQuery;
pub use crate::brands::port_types_c8ea09545682::T_PluginDetailDocumentId as T_PluginDetailDocumentId;
pub use crate::contracts::port_types_c8ea09545682::T_PluginDetailOrigin as T_PluginDetailOrigin;
pub use crate::wire_records::port_types_c8ea09545682::T_PluginDetail as T_PluginDetail;
pub(crate) mod imports {
    pub use crate::scalar_declarations::port_index_50088bb7af31::C_MAX_TIMER_DELAY_MS as C_MAX_TIMER_DELAY_MS;
    pub use crate::error_classes::port_files_64c432323d63::C_DetailFailure as C_DetailFailure;
    pub use crate::error_classes::port_files_64c432323d63::DetailFailure as f_DetailFailure;
}
