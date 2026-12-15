//! The GPUI side: the app (start, menus, single instance, quit order), the
//! main window's Shell view and its elements, and the text input.
pub mod app;
pub mod conversation;
pub mod markdown_view;
pub mod shell;
pub mod text_input;
pub mod theme;
pub mod updates;
mod views;
pub mod welcome;
pub mod window_visibility;

/// A keystroke with the platform's primary modifier: cmd on macOS, ctrl
/// elsewhere (GPUI's `secondary-` needs an OS-aware keymap context).
#[macro_export]
macro_rules! primary {
    ($key:literal) => {
        if cfg!(target_os = "macos") { concat!("cmd-", $key) } else { concat!("ctrl-", $key) }
    };
}
