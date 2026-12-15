//! Windows: register the `dsh:` URL scheme for this executable under the
//! user's classes (`HKCU\Software\Classes\dsh`), as Electron's
//! `setAsDefaultProtocolClient('dsh')` does. Windows starts a new process
//! with the link as its argument; single instance hands it to the owner.
//! Only packaged builds or `DSH_DESKTOP_DEV_APP=1` register
//! (`model::deep_link::registers`); tests never call this.
use std::io;
use windows_sys::Win32::Foundation::ERROR_SUCCESS;
use windows_sys::Win32::System::Registry::{HKEY, HKEY_CURRENT_USER, KEY_WRITE, REG_OPTION_NON_VOLATILE, REG_SZ, RegCloseKey, RegCreateKeyExW, RegSetValueExW};

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

fn set(subkey: &str, name: Option<&str>, data: &str) -> io::Result<()> {
    let subkey = wide(subkey);
    let mut key: HKEY = std::ptr::null_mut();
    // SAFETY: NUL-terminated arguments; `key` receives an owned handle closed below.
    let status = unsafe {
        RegCreateKeyExW(HKEY_CURRENT_USER, subkey.as_ptr(), 0, std::ptr::null(), REG_OPTION_NON_VOLATILE, KEY_WRITE, std::ptr::null(), &mut key, std::ptr::null_mut())
    };
    if status != ERROR_SUCCESS {
        return Err(io::Error::from_raw_os_error(status as i32));
    }
    let name = name.map(wide);
    let data = wide(data);
    // SAFETY: a valid key; the data is a NUL-terminated UTF-16 string and its byte length.
    let status = unsafe {
        RegSetValueExW(key, name.as_ref().map_or(std::ptr::null(), |name| name.as_ptr()), 0, REG_SZ, data.as_ptr().cast(), (data.len() * 2) as u32)
    };
    // SAFETY: opened above.
    unsafe { RegCloseKey(key) };
    if status != ERROR_SUCCESS { Err(io::Error::from_raw_os_error(status as i32)) } else { Ok(()) }
}

/// Point `scheme:` links at this executable.
pub fn register(scheme: &str) -> io::Result<()> {
    let exe = std::env::current_exe()?;
    for (subkey, name, data) in crate::model::deep_link::windows_registration(scheme, &exe.to_string_lossy()) {
        set(&subkey, name, &data)?;
    }
    Ok(())
}
