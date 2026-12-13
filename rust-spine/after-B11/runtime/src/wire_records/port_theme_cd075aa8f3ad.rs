#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_18_T_ThemeHookOptions_f_colorScheme, V0 => "light", V1 => "dark");
crate::named_wire_record!(T_ThemeHookOptions {
    #[serde(rename = "colorScheme", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_colorScheme: MaybeMissing<N_18_T_ThemeHookOptions_f_colorScheme>,
});
