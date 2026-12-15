//! Colours of this slice (a light theme; ui-theme's tokens are a later step).
use gpui::{Rgba, rgb, rgba};

pub const SURFACE: Rgba = Rgba { r: 1.0, g: 1.0, b: 1.0, a: 1.0 };
pub const TEXT: Rgba = Rgba { r: 0.13, g: 0.14, b: 0.16, a: 1.0 };

pub fn sidebar() -> Rgba {
    rgb(0xf4f5f7)
}
pub fn muted() -> Rgba {
    rgb(0x6b7280)
}
pub fn border() -> Rgba {
    rgb(0xe3e5e8)
}
pub fn hover() -> Rgba {
    rgb(0xe9ebee)
}
pub fn selected() -> Rgba {
    rgb(0xdde3ee)
}
pub fn accent() -> Rgba {
    rgb(0x3b6fd8)
}
pub fn running() -> Rgba {
    rgb(0x2f9e5b)
}
pub fn danger() -> Rgba {
    rgb(0xc2413b)
}
pub fn mask() -> Rgba {
    rgba(0x0000_0040)
}
pub fn panel() -> Rgba {
    rgb(0xffffff)
}
pub fn code_background() -> Rgba {
    rgb(0xf5f6f8)
}
/// Code-token colours: the shell is light-only for now, so the light sheet.
pub fn code_palette() -> &'static crate::model::highlight::Palette {
    &crate::model::highlight::Palette::LIGHT
}
pub fn user_bubble() -> Rgba {
    rgb(0xeef1f6)
}
pub fn warning() -> Rgba {
    rgb(0xd99a1e)
}
