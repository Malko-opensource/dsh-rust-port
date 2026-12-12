#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_ViewerState, V0 => "share-not-found", V1 => "share-stopped", V2 => "share-expired", V3 => "owner-offline", V4 => "sign-in-expired", V5 => "access-denied", V6 => "relay-unreachable");
crate::wire_choices!(T_ViewerStateReach, V0 => "retryable", V1 => "terminal");
