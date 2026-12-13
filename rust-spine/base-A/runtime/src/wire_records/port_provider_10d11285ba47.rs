#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_DesktopChannelSource, V0 => "default", V1 => "explicit");
crate::wire_choices!(T_DesktopFeedPlatform, V0 => "desktop-mac", V1 => "desktop-win");
crate::wire_choices!(T_DesktopFeedArch, V0 => "arm64", V1 => "x64");
