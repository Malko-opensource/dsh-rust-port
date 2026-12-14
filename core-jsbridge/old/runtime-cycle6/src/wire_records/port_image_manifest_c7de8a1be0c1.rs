#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_ImageLazyFile {
    #[serde(rename = "path", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_path: WireText,
    #[serde(rename = "size", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_size: WireNumber,
});
crate::named_wire_record!(T_ImageLazyArchive {
    #[serde(rename = "archive", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_archive: WireText,
    #[serde(rename = "files", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_files: Vec<T_ImageLazyFile>,
});
crate::named_wire_record!(T_ImageManifest {
    #[serde(rename = "root", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_root: WireText,
    #[serde(rename = "profile", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_profile: WireText,
    #[serde(rename = "installation", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_installation: MaybeMissing<WireText>,
    #[serde(rename = "lowered", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_lowered: WireText,
    #[serde(rename = "javascriptEntries", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_javascriptEntries: WireNumber,
    #[serde(rename = "visitedEntries", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_visitedEntries: WireNumber,
    #[serde(rename = "rewrittenEntries", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_rewrittenEntries: WireNumber,
    #[serde(rename = "lazy", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_lazy: Vec<T_ImageLazyArchive>,
});
