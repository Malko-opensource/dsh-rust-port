#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_DeepseekChatImportLimits {
    #[serde(rename = "maxSessions", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxSessions: WireNumber,
    #[serde(rename = "maxEntryBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxEntryBytes: WireNumber,
    #[serde(rename = "maxTitleBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxTitleBytes: WireNumber,
});
