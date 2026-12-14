#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_14_T_PtcImageWire_f_kind, V0 => "image");
crate::named_wire_record!(T_PtcImageWire {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_14_T_PtcImageWire_f_kind,
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: WireText,
    #[serde(rename = "attachmentId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_attachmentId: WireText,
    #[serde(rename = "path", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_path: WireText,
    #[serde(rename = "width", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_width: WireNumber,
    #[serde(rename = "height", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_height: WireNumber,
});
crate::wire_choices!(N_16_T_ArrayWireToken_f_kind, V0 => "array");
crate::named_wire_record!(T_ArrayWireToken {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_16_T_ArrayWireToken_f_kind,
    #[serde(rename = "length", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_length: WireNumber,
});
crate::wire_choices!(N_17_T_ObjectWireToken_f_kind, V0 => "object");
crate::named_wire_record!(T_ObjectWireToken {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_17_T_ObjectWireToken_f_kind,
    #[serde(rename = "keys", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_keys: Vec<WireText>,
});
crate::tagged_wire_union!(N_27_N_14_T_PtcJsonToken_present_Object, "kind",
    V0(T_ArrayWireToken) => ["array"],
    V1(T_ObjectWireToken) => ["object"],
    V2(T_PtcImageWire) => ["image"],
);
crate::wire_shape_union!(N_14_T_PtcJsonToken_present, Bool(bool), Number(WireNumber), Text(WireText), Object(N_27_N_14_T_PtcJsonToken_present_Object));
pub type T_PtcJsonToken = Nullable<N_14_T_PtcJsonToken_present>;
pub type T_PtcJsonWire = Vec<T_PtcJsonToken>;
