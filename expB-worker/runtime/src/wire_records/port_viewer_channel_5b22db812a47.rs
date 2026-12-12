#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_25_T_ViewerStreamNextRequest_f_op, V0 => "stream-next");
crate::named_wire_record!(T_ViewerStreamNextRequest {
    #[serde(rename = "op", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_op: N_25_T_ViewerStreamNextRequest_f_op,
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: WireNumber,
});
crate::wire_choices!(N_27_T_ViewerStreamCancelRequest_f_op, V0 => "stream-cancel");
crate::named_wire_record!(T_ViewerStreamCancelRequest {
    #[serde(rename = "op", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_op: N_27_T_ViewerStreamCancelRequest_f_op,
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: WireNumber,
});
crate::wire_choices!(N_20_T_ViewerAssetRequest_f_op, V0 => "asset");
crate::named_wire_record!(T_ViewerAssetRequest {
    #[serde(rename = "op", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_op: N_20_T_ViewerAssetRequest_f_op,
    #[serde(rename = "path", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_path: WireText,
});
crate::named_wire_record!(T_ViewerAssetBody {
    #[serde(rename = "contentType", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_contentType: WireText,
    #[serde(rename = "base64", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_base64: WireText,
});
