use std::{io::Cursor, mem::size_of, path::Path};
use windows::{
    core::{HRESULT, PCWSTR},
    Win32::Foundation::{HWND, LPARAM, WPARAM},
    Win32::UI::{
        Controls::{
            TaskDialogIndirect, TASKDIALOGCONFIG, TASKDIALOGCONFIG_0, TASKDIALOG_BUTTON,
            TASKDIALOG_NOTIFICATIONS, TDF_ALLOW_DIALOG_CANCELLATION, TDF_USE_HICON_MAIN,
            TDN_BUTTON_CLICKED,
        },
        WindowsAndMessaging::{
            CreateIconFromResourceEx, DestroyIcon, GetSystemMetrics, HICON, LR_DEFAULTCOLOR,
            SM_CXICON, SM_CYICON,
        },
    },
};

struct DialogIcon(HICON);
impl Drop for DialogIcon {
    fn drop(&mut self) {
        let _ = unsafe { DestroyIcon(self.0) };
    }
}
fn icon() -> Option<DialogIcon> {
    let group =
        ico::IconDir::read(Cursor::new(include_bytes!("../icons/tray-windows.ico"))).ok()?;
    let width = unsafe { GetSystemMetrics(SM_CXICON) }.max(1);
    let height = unsafe { GetSystemMetrics(SM_CYICON) }.max(1);
    let entry = group.entries().iter().min_by_key(|entry| {
        (
            entry.width().abs_diff(width as u32) + entry.height().abs_diff(height as u32),
            entry.width() < width as u32,
        )
    })?;
    unsafe { CreateIconFromResourceEx(entry.data(), true, 0x30000, width, height, LR_DEFAULTCOLOR) }
        .ok()
        .map(DialogIcon)
}

const FIRST_ID: i32 = 100;

pub(crate) struct Reveal<'a> {
    pub index: usize,
    pub path: &'a Path,
}

// The borrowed action outlives the synchronous TaskDialogIndirect call.
unsafe extern "system" fn keep_reveal_open(
    _: HWND,
    event: TASKDIALOG_NOTIFICATIONS,
    button: WPARAM,
    _: LPARAM,
    data: isize,
) -> HRESULT {
    if event == TDN_BUTTON_CLICKED {
        let action = unsafe { &*(data as *const Reveal<'_>) };
        if button.0 == FIRST_ID as usize + action.index {
            let _ = crate::startup_recovery::reveal(action.path);
            return HRESULT(1);
        }
    }
    HRESULT(0)
}

pub(crate) fn choose(
    title: &str,
    message: &str,
    detail: &str,
    labels: &[&str],
    default: usize,
) -> Result<usize, String> {
    choose_owned(
        title,
        message,
        detail,
        labels,
        default,
        HWND::default(),
        None,
    )
}

pub(crate) fn choose_owned(
    title: &str,
    message: &str,
    detail: &str,
    labels: &[&str],
    default: usize,
    owner: HWND,
    reveal: Option<Reveal<'_>>,
) -> Result<usize, String> {
    choose_dialog(title, message, detail, labels, default, owner, reveal, None)
}

pub(crate) fn choose_command(
    title: &str,
    message: &str,
    detail: &str,
    labels: &[&str],
    default: usize,
    owner: HWND,
    severity: crate::command_management::DialogKind,
) -> Result<usize, String> {
    use crate::command_management::DialogKind::{Error, Info, Warning};
    use windows::Win32::UI::Controls::{TD_ERROR_ICON, TD_INFORMATION_ICON, TD_WARNING_ICON};
    let glyph = match severity {
        Info => TD_INFORMATION_ICON,
        Warning => TD_WARNING_ICON,
        Error => TD_ERROR_ICON,
    };
    choose_dialog(
        title,
        message,
        detail,
        labels,
        default,
        owner,
        None,
        Some(glyph),
    )
}

fn choose_dialog(
    title: &str,
    message: &str,
    detail: &str,
    labels: &[&str],
    default: usize,
    owner: HWND,
    reveal: Option<Reveal<'_>>,
    system_icon: Option<PCWSTR>,
) -> Result<usize, String> {
    let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<_>>();
    let title = wide(title);
    let message = wide(message);
    let detail = wide(detail);
    let labels = labels.iter().map(|s| wide(s)).collect::<Vec<_>>();
    // Reserve private ids so Escape and the window close button select cancel.
    let buttons = labels
        .iter()
        .enumerate()
        .map(|(index, label)| TASKDIALOG_BUTTON {
            nButtonID: FIRST_ID + index as i32,
            pszButtonText: PCWSTR(label.as_ptr()),
        })
        .collect::<Vec<_>>();
    let icon = system_icon.is_none().then(icon).flatten();
    let mut config = TASKDIALOGCONFIG {
        cbSize: size_of::<TASKDIALOGCONFIG>() as u32,
        hwndParent: owner,
        dwFlags: TDF_ALLOW_DIALOG_CANCELLATION,
        pszWindowTitle: PCWSTR(title.as_ptr()),
        pszMainInstruction: PCWSTR(message.as_ptr()),
        pszContent: PCWSTR(detail.as_ptr()),
        cButtons: buttons.len() as u32,
        pButtons: buttons.as_ptr(),
        nDefaultButton: FIRST_ID + default as i32,
        ..Default::default()
    };
    if let Some(icon) = &icon {
        config.dwFlags = config.dwFlags | TDF_USE_HICON_MAIN;
        config.Anonymous1 = TASKDIALOGCONFIG_0 { hMainIcon: icon.0 };
    } else if let Some(pszMainIcon) = system_icon {
        config.Anonymous1 = TASKDIALOGCONFIG_0 { pszMainIcon };
    }
    if let Some(action) = reveal.as_ref() {
        config.pfCallback = Some(keep_reveal_open);
        config.lpCallbackData = (action as *const Reveal<'_>) as isize;
    }
    let mut choice = 0;
    unsafe { TaskDialogIndirect(&config, Some(&mut choice), None, None) }
        .map_err(|e| e.to_string())?;
    Ok(usize::try_from(choice - FIRST_ID)
        .ok()
        .filter(|i| *i < labels.len())
        .unwrap_or(usize::MAX))
}
