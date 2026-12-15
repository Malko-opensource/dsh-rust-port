//! The Windows notification-area icon (original tray.ts over Electron's
//! `Tray`): `Shell_NotifyIconW` on a hidden top-level window (a message-only
//! window would miss the broadcast `TaskbarCreated`) that runs its own
//! message loop on a thread of its own, so GPUI's loop is untouched. Clicks
//! and menu picks arrive as [`Command`]s on a runtime-agnostic channel.
//! GPUI 0.3 has no tray API.
use crate::model::tray::{CLICK, Command, Item, TrayMenu};
use std::cell::RefCell;
use std::io;
use std::path::PathBuf;
use tokio::sync::mpsc;
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Shell::{NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY, NOTIFYICONDATAW, Shell_NotifyIconW};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu, DestroyWindow, DispatchMessageW, GetCursorPos, GetMessageW,
    HICON, IDI_APPLICATION, IMAGE_ICON, LR_DEFAULTSIZE, LR_LOADFROMFILE, LoadIconW, LoadImageW, MF_SEPARATOR, MF_STRING, MSG,
    PostMessageW, PostQuitMessage, RegisterClassW, RegisterWindowMessageW, SetForegroundWindow, TPM_RETURNCMD, TPM_RIGHTBUTTON,
    TrackPopupMenu, TranslateMessage, WM_APP, WM_CLOSE, WM_CONTEXTMENU, WM_DESTROY, WM_LBUTTONUP, WM_NULL, WM_RBUTTONUP, WNDCLASSW,
};

/// The icon's callback message.
const CALLBACK: u32 = WM_APP + 1;
/// "Relabel from the shared menu".
const RELABEL: u32 = WM_APP + 2;

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

struct State {
    menu: TrayMenu,
    commands: mpsc::UnboundedSender<Command>,
    icon: HICON,
    taskbar_created: u32,
}

thread_local! {
    static STATE: RefCell<Option<State>> = const { RefCell::new(None) };
}

/// The running tray; dropping it removes the icon (`DesktopTray.dispose`).
pub struct Tray {
    window: isize,
    next_menu: std::sync::Arc<std::sync::Mutex<Option<TrayMenu>>>,
}

impl Tray {
    /// Show the icon with `menu`. `icon`: a `.ico` file (the original's
    /// multi-size `tray.ico`); the system's application icon when absent.
    pub fn start(menu: TrayMenu, icon: Option<PathBuf>) -> io::Result<(Self, mpsc::UnboundedReceiver<Command>)> {
        let (commands, receiver) = mpsc::unbounded_channel();
        let (ready, started) = std::sync::mpsc::channel::<io::Result<isize>>();
        let next_menu = std::sync::Arc::new(std::sync::Mutex::new(None));
        let shared = next_menu.clone();
        std::thread::Builder::new().name("dsh-tray".into()).spawn(move || run(menu, icon, commands, shared, ready))?;
        let window = started.recv().map_err(|_| io::Error::other("the tray thread stopped"))??;
        Ok((Self { window, next_menu }, receiver))
    }

    /// Rebuild the tooltip and menu (a locale change).
    pub fn relabel(&self, menu: TrayMenu) {
        *self.next_menu.lock().unwrap() = Some(menu);
        // SAFETY: posting to a window of another thread; a destroyed window just fails.
        unsafe { PostMessageW(self.window as HWND, RELABEL, 0, 0) };
    }
}

impl Drop for Tray {
    fn drop(&mut self) {
        // SAFETY: as above; WM_CLOSE → WM_DESTROY removes the icon and ends the loop.
        unsafe { PostMessageW(self.window as HWND, WM_CLOSE, 0, 0) };
    }
}

fn notify_data(window: HWND, state: &State, flags: u32) -> NOTIFYICONDATAW {
    // SAFETY: an all-zero NOTIFYICONDATAW is valid.
    let mut data: NOTIFYICONDATAW = unsafe { std::mem::zeroed() };
    data.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
    data.hWnd = window;
    data.uID = 1;
    data.uFlags = flags;
    data.uCallbackMessage = CALLBACK;
    data.hIcon = state.icon;
    let tip: Vec<u16> = state.menu.tooltip.encode_utf16().take(data.szTip.len() - 1).collect();
    data.szTip[..tip.len()].copy_from_slice(&tip);
    data
}

fn run(
    menu: TrayMenu,
    icon: Option<PathBuf>,
    commands: mpsc::UnboundedSender<Command>,
    next_menu: std::sync::Arc<std::sync::Mutex<Option<TrayMenu>>>,
    ready: std::sync::mpsc::Sender<io::Result<isize>>,
) {
    // SAFETY: plain Win32 calls with valid, NUL-terminated arguments on this thread.
    unsafe {
        let instance = GetModuleHandleW(std::ptr::null());
        let class = wide("DshGpuiTray");
        let mut window_class: WNDCLASSW = std::mem::zeroed();
        window_class.lpfnWndProc = Some(procedure);
        window_class.hInstance = instance;
        window_class.lpszClassName = class.as_ptr();
        RegisterClassW(&window_class);
        let window = CreateWindowExW(0, class.as_ptr(), std::ptr::null(), 0, 0, 0, 0, 0, std::ptr::null_mut(), std::ptr::null_mut(), instance, std::ptr::null());
        if window.is_null() {
            let _ = ready.send(Err(io::Error::last_os_error()));
            return;
        }
        let loaded = icon.map(|path| {
            let path = wide(&path.to_string_lossy());
            LoadImageW(std::ptr::null_mut(), path.as_ptr(), IMAGE_ICON, 0, 0, LR_LOADFROMFILE | LR_DEFAULTSIZE) as HICON
        });
        let icon = match loaded {
            Some(icon) if !icon.is_null() => icon,
            _ => LoadIconW(std::ptr::null_mut(), IDI_APPLICATION),
        };
        let taskbar_created = RegisterWindowMessageW(wide("TaskbarCreated").as_ptr());
        let state = State { menu, commands, icon, taskbar_created };
        let data = notify_data(window, &state, NIF_MESSAGE | NIF_ICON | NIF_TIP);
        if Shell_NotifyIconW(NIM_ADD, &data) == 0 {
            DestroyWindow(window);
            let _ = ready.send(Err(io::Error::other("Shell_NotifyIconW refused the icon")));
            return;
        }
        STATE.with(|slot| *slot.borrow_mut() = Some(state));
        NEXT_MENU.with(|slot| *slot.borrow_mut() = Some(next_menu));
        let _ = ready.send(Ok(window as isize));
        let mut message: MSG = std::mem::zeroed();
        while GetMessageW(&mut message, std::ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&message);
            DispatchMessageW(&message);
        }
    }
}

thread_local! {
    static NEXT_MENU: RefCell<Option<std::sync::Arc<std::sync::Mutex<Option<TrayMenu>>>>> = const { RefCell::new(None) };
}

/// Show the context menu at the cursor; the picked command, if any.
unsafe fn pick(window: HWND, menu: &TrayMenu) -> Option<Command> {
    // SAFETY: the caller is the tray thread; every handle is created and destroyed here.
    unsafe {
        let popup = CreatePopupMenu();
        let mut ids = Vec::new();
        for item in &menu.items {
            match item {
                Item::Separator => {
                    AppendMenuW(popup, MF_SEPARATOR, 0, std::ptr::null());
                }
                Item::Command { command, label } => {
                    ids.push(*command);
                    let label = wide(label);
                    AppendMenuW(popup, MF_STRING, ids.len(), label.as_ptr());
                }
            }
        }
        let mut point = POINT { x: 0, y: 0 };
        GetCursorPos(&mut point);
        // Without the foreground the menu does not close on an outside click.
        SetForegroundWindow(window);
        let picked = TrackPopupMenu(popup, TPM_RETURNCMD | TPM_RIGHTBUTTON, point.x, point.y, 0, window, std::ptr::null());
        PostMessageW(window, WM_NULL, 0, 0);
        DestroyMenu(popup);
        usize::try_from(picked).ok().filter(|id| *id > 0).and_then(|id| ids.get(id - 1).copied())
    }
}

unsafe extern "system" fn procedure(window: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    let send = |command| STATE.with(|slot| slot.borrow().as_ref().map(|state| state.commands.send(command)));
    match message {
        CALLBACK => {
            match (lparam & 0xffff) as u32 {
                WM_LBUTTONUP => {
                    send(CLICK);
                }
                WM_RBUTTONUP | WM_CONTEXTMENU => {
                    let menu = STATE.with(|slot| slot.borrow().as_ref().map(|state| state.menu.clone()));
                    // SAFETY: on the tray thread, with its window.
                    if let Some(command) = menu.and_then(|menu| unsafe { pick(window, &menu) }) {
                        send(command);
                    }
                }
                _ => {}
            }
            0
        }
        RELABEL => {
            let next = NEXT_MENU.with(|slot| slot.borrow().as_ref().and_then(|shared| shared.lock().unwrap().take()));
            STATE.with(|slot| {
                if let (Some(state), Some(menu)) = (slot.borrow_mut().as_mut(), next) {
                    state.menu = menu;
                    let data = notify_data(window, state, NIF_TIP);
                    // SAFETY: the icon this window added.
                    unsafe { Shell_NotifyIconW(NIM_MODIFY, &data) };
                }
            });
            0
        }
        WM_CLOSE => {
            // SAFETY: our own window, on its thread.
            unsafe { DestroyWindow(window) };
            0
        }
        WM_DESTROY => {
            STATE.with(|slot| {
                if let Some(state) = slot.borrow_mut().take() {
                    let data = notify_data(window, &state, 0);
                    // SAFETY: the icon this window added.
                    unsafe { Shell_NotifyIconW(NIM_DELETE, &data) };
                }
            });
            // SAFETY: ends this thread's message loop.
            unsafe { PostQuitMessage(0) };
            0
        }
        // Explorer restarted: add the icon again.
        _ if STATE.with(|slot| slot.borrow().as_ref().is_some_and(|state| state.taskbar_created == message)) => {
            STATE.with(|slot| {
                if let Some(state) = slot.borrow().as_ref() {
                    let data = notify_data(window, state, NIF_MESSAGE | NIF_ICON | NIF_TIP);
                    // SAFETY: re-adding our own icon.
                    unsafe { Shell_NotifyIconW(NIM_ADD, &data) };
                }
            });
            0
        }
        // SAFETY: default handling.
        _ => unsafe { DefWindowProcW(window, message, wparam, lparam) },
    }
}
