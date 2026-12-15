//! Platform pieces without window-toolkit types.
#[cfg(windows)]
pub mod deep_link_windows;
pub mod linux;
pub mod single_instance;
#[cfg(windows)]
pub mod tray_windows;
