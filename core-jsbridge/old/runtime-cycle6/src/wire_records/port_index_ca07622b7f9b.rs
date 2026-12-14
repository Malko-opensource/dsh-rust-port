#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
pub type T_FileDragHandle = crate::brands::port_index_ca07622b7f9b::T_FileDragHandle;
pub type T_FileDragRequestId = crate::brands::port_index_ca07622b7f9b::T_FileDragRequestId;
crate::named_wire_record!(T_DragFileName {
    #[serde(rename = "name", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_name: MaybeMissing<WireText>,
    #[serde(rename = "mediaType", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_mediaType: WireText,
    #[serde(rename = "outputExtension", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_outputExtension: MaybeMissing<WireText>,
});
