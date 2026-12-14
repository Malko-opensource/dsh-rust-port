#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_ViewerPageTarget {
    #[serde(rename = "basePath", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_basePath: WireText,
    #[serde(rename = "shareId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_shareId: WireText,
    #[serde(rename = "sessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionId: WireText,
});
crate::named_wire_record!(T_ViewerCarrierOptions {
    #[serde(rename = "basePath", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_basePath: WireText,
    #[serde(rename = "shareId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_shareId: WireText,
    #[serde(rename = "sessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionId: WireText,
    #[serde(rename = "readTimeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_readTimeoutMs: WireNumber,
});
