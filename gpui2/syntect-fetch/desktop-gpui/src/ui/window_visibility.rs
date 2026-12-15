//! Hide and show a window without destroying it (Electron's `window.hide()`
//! / `show()`): GPUI 0.3 has no per-window hide, so Windows uses the HWND
//! directly. macOS hides the app instead (the shell's only window), and
//! Linux has no hide here (the caller closes the window).

/// Hide `window`; `false` when this platform cannot (the caller decides).
#[cfg(windows)]
pub fn hide(window: &gpui::Window) -> bool {
    native(window, windows_sys::Win32::UI::WindowsAndMessaging::SW_HIDE)
}

/// Show a window [`hide`] hid.
#[cfg(windows)]
pub fn show(window: &gpui::Window) -> bool {
    native(window, windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOW)
}

#[cfg(windows)]
fn native(window: &gpui::Window, command: windows_sys::Win32::UI::WindowsAndMessaging::SHOW_WINDOW_CMD) -> bool {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    match HasWindowHandle::window_handle(window).map(|handle| handle.as_raw()) {
        Ok(RawWindowHandle::Win32(handle)) => {
            // SAFETY: the HWND of a live GPUI window, on its UI thread.
            unsafe { windows_sys::Win32::UI::WindowsAndMessaging::ShowWindow(handle.hwnd.get() as _, command) };
            true
        }
        _ => false,
    }
}

#[cfg(not(windows))]
pub fn hide(_window: &gpui::Window) -> bool {
    false
}

#[cfg(not(windows))]
pub fn show(_window: &gpui::Window) -> bool {
    false
}
