#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_DesktopUploadArtifact {
    #[serde(rename = "path", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_path: WireText,
    #[serde(rename = "filename", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_filename: WireText,
    #[serde(rename = "key", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_key: WireText,
    #[serde(rename = "contentType", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_contentType: WireText,
    #[serde(rename = "contentDisposition", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_contentDisposition: MaybeMissing<WireText>,
    #[serde(rename = "channelMetadata", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_channelMetadata: bool,
    #[serde(rename = "contents", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_contents: MaybeMissing<WireText>,
});
