#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_RemoteStreamMuxServerOptions {
    #[serde(rename = "heartbeatIntervalMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_heartbeatIntervalMs: WireNumber,
    #[serde(rename = "streamInboxBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_streamInboxBytes: WireNumber,
    #[serde(rename = "streamOutboxBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_streamOutboxBytes: WireNumber,
    #[serde(rename = "compression", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_compression: bool,
});
