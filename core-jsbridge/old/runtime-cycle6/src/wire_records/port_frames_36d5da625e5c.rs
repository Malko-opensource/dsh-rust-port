#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_shape_union!(T_TunnelRequestId, Text(WireText), Number(WireNumber));
crate::wire_choices!(N_28_T_TunnelStreamUplinkEndFrame_f_t, V0 => "stream-uplink-end");
crate::named_wire_record!(T_TunnelStreamUplinkEndFrame {
    #[serde(rename = "t", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_t: N_28_T_TunnelStreamUplinkEndFrame_f_t,
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: T_TunnelRequestId,
});
crate::wire_choices!(N_18_T_TunnelAbortFrame_f_t, V0 => "abort");
crate::named_wire_record!(T_TunnelAbortFrame {
    #[serde(rename = "t", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_t: N_18_T_TunnelAbortFrame_f_t,
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: T_TunnelRequestId,
});
crate::wire_choices!(N_17_T_TunnelInitFrame_f_t, V0 => "init");
crate::named_wire_record!(T_TunnelInitFrame {
    #[serde(rename = "t", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_t: N_17_T_TunnelInitFrame_f_t,
    #[serde(rename = "image", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_image: WireText,
    #[serde(rename = "overlays", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_overlays: Vec<WireText>,
});
crate::wire_choices!(N_25_T_TunnelResponseHeadFrame_f_t, V0 => "res-head");
crate::named_wire_record!(T_TunnelResponseHeadFrame {
    #[serde(rename = "t", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_t: N_25_T_TunnelResponseHeadFrame_f_t,
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: T_TunnelRequestId,
    #[serde(rename = "status", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_status: WireNumber,
    #[serde(rename = "headers", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_headers: crate::wire::WireMap<WireText>,
});
crate::wire_choices!(N_24_T_TunnelResponseEndFrame_f_t, V0 => "res-end");
crate::named_wire_record!(T_TunnelResponseEndFrame {
    #[serde(rename = "t", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_t: N_24_T_TunnelResponseEndFrame_f_t,
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: T_TunnelRequestId,
});
crate::wire_choices!(N_26_T_TunnelResponseErrorFrame_f_t, V0 => "res-err");
crate::named_wire_record!(T_TunnelResponseErrorFrame {
    #[serde(rename = "t", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_t: N_26_T_TunnelResponseErrorFrame_f_t,
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: T_TunnelRequestId,
    #[serde(rename = "message", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_message: WireText,
});
crate::wire_choices!(N_22_T_TunnelStreamEndFrame_f_t, V0 => "stream-end");
crate::named_wire_record!(T_TunnelStreamEndFrame {
    #[serde(rename = "t", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_t: N_22_T_TunnelStreamEndFrame_f_t,
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: T_TunnelRequestId,
});
crate::wire_choices!(N_21_T_TunnelViewTextFrame_f_t, V0 => "view-text");
crate::named_wire_record!(T_TunnelViewTextFrame {
    #[serde(rename = "t", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_t: N_21_T_TunnelViewTextFrame_f_t,
    #[serde(rename = "path", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_path: WireText,
    #[serde(rename = "text", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_text: WireText,
});
