use windows::Win32::Foundation::{COLORREF, HWND};
use windows::Win32::Graphics::Dwm::{DwmSetWindowAttribute, DWMWA_CAPTION_COLOR, DWMWA_TEXT_COLOR};

/// DWM caption attributes exist from Windows 11; older systems keep the
/// default caption, as Electron's overlay did without a frameless window.
pub(super) fn apply(window: &tauri::Window, color: (u8, u8, u8), symbol: (u8, u8, u8)) {
    let Ok(hwnd) = window.hwnd() else {
        return;
    };
    let hwnd = HWND(hwnd.0);
    let set = |attribute, (r, g, b): (u8, u8, u8)| {
        let value = COLORREF(u32::from(r) | (u32::from(g) << 8) | (u32::from(b) << 16));
        unsafe {
            DwmSetWindowAttribute(
                hwnd,
                attribute,
                (&value as *const COLORREF).cast(),
                std::mem::size_of::<COLORREF>() as u32,
            )
        }
    };
    if let Err(error) = set(DWMWA_CAPTION_COLOR, color).and_then(|_| set(DWMWA_TEXT_COLOR, symbol))
    {
        eprintln!("Unable to update the window caption colors: {error}");
    }
}
