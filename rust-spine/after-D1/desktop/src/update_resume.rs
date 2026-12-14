use tauri::{AppHandle, Manager, Window};
use windows::Win32::{
    Foundation::{HWND, LPARAM, LRESULT, WPARAM},
    UI::{
        Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass},
        WindowsAndMessaging::{PBT_APMRESUMEAUTOMATIC, WM_NCDESTROY, WM_POWERBROADCAST},
    },
};

pub(super) fn install(main: &Window) -> Result<(), Box<dyn std::error::Error>> {
    let raw = main.hwnd()?;
    let handle = Box::into_raw(Box::new(main.app_handle().clone()));
    // The main window is created and subclassed on the Tauri UI thread.
    // Its non-client destroy message releases this owner on the same thread.
    unsafe {
        if !SetWindowSubclass(HWND(raw.0), Some(window_message), 1, handle as usize).as_bool() {
            drop(Box::from_raw(handle));
            return Err("Unable to register desktop update wake notifications".into());
        }
    }
    Ok(())
}

unsafe extern "system" fn window_message(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    id: usize,
    owner: usize,
) -> LRESULT {
    if message == WM_POWERBROADCAST && wparam.0 == PBT_APMRESUMEAUTOMATIC as usize {
        let app = unsafe { &*(owner as *const AppHandle) };
        crate::update_feed::wake(app, None);
        crate::mandatory_policy::wake(app);
    }
    if message == WM_NCDESTROY {
        let removed = unsafe { RemoveWindowSubclass(window, Some(window_message), id) }.as_bool();
        let result = unsafe { DefSubclassProc(window, message, wparam, lparam) };
        if removed {
            drop(unsafe { Box::from_raw(owner as *mut AppHandle) });
        }
        return result;
    }
    unsafe { DefSubclassProc(window, message, wparam, lparam) }
}
