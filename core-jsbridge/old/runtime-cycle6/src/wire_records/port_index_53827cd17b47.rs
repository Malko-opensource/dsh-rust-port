#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_Config {
    #[serde(rename = "maxSessions", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxSessions: WireNumber,
    #[serde(rename = "maxUploadBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxUploadBytes: WireNumber,
    #[serde(rename = "maxEntryBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxEntryBytes: WireNumber,
    #[serde(rename = "maxTitleBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxTitleBytes: WireNumber,
});
pub use crate::wire_records::port_types_364d8633dfbf::T_DeepseekChatImportFailureReason as T_DeepseekChatImportFailureReason;
pub use crate::wire_records::port_types_364d8633dfbf::T_DeepseekChatImportLimits as T_DeepseekChatImportLimits;
pub use crate::wire_records::port_types_364d8633dfbf::T_DeepseekChatImportLine as T_DeepseekChatImportLine;
pub use crate::wire_records::port_types_364d8633dfbf::T_DeepseekChatImportResponse as T_DeepseekChatImportResponse;
pub use crate::wire_records::port_types_364d8633dfbf::T_DeepseekChatImportResult as T_DeepseekChatImportResult;
pub use crate::wire_records::port_types_364d8633dfbf::T_DeepseekChatImportSkip as T_DeepseekChatImportSkip;
