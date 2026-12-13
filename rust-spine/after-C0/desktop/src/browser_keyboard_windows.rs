//! Native accelerators on one WebView2 controller. Ordinary text stays in the
//! external page. Only a command binding accepted by the host reaches the shell.
use super::super::{FocusChange, GuestInput, GuestShortcut};
use crate::{browser_guests::BrowserGuests, shortcut_host::ShortcutHost};
use ported_runtime::guest_keys::{GuestKeyRouter, KeyInput};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    sync::Arc,
};
use tao::keyboard::KeyCode;
use tauri::{ipc::Channel, Manager, Webview};
use webview2_com::{Microsoft::Web::WebView2::Win32::*, *};
use windows::{
    core::{Result as WinResult, BOOL},
    Win32::{
        Foundation::HWND,
        UI::{
            Input::{
                Ime::{ImmGetCompositionStringW, ImmGetContext, ImmReleaseContext, GCS_COMPSTR},
                KeyboardAndMouse::*,
            },
            WindowsAndMessaging::*,
        },
    },
};

#[derive(Default)]
pub(super) struct GuestKeyboard {
    router: RefCell<GuestKeyRouter>,
    focused: Cell<bool>,
}
impl GuestKeyboard {
    pub(super) fn reset(&self) {
        self.router.borrow_mut().reset();
    }
}

thread_local! { static FOCUS_SEQUENCE: Cell<u64> = const {Cell::new(0)}; }

fn focused_window(child: HWND) -> Option<HWND> {
    unsafe {
        let root = GetAncestor(child, GA_ROOT);
        if root.is_invalid()
            || root != GetForegroundWindow()
            || !IsWindowEnabled(root).as_bool()
            || !IsWindowVisible(child).as_bool()
        {
            return None;
        }
        let mut details = GUITHREADINFO {
            cbSize: std::mem::size_of::<GUITHREADINFO>() as u32,
            ..Default::default()
        };
        GetGUIThreadInfo(0, &mut details).ok()?;
        let focus = details.hwndFocus;
        if focus == child || IsChild(child, focus).as_bool() {
            Some(focus)
        } else {
            None
        }
    }
}
fn ime_composing(hwnd: HWND) -> bool {
    unsafe {
        let ctx = ImmGetContext(hwnd);
        if ctx.is_invalid() {
            return false;
        }
        // Query only whether an ongoing composition has bytes. Never read the text.
        let active = ImmGetCompositionStringW(ctx, GCS_COMPSTR, None, 0) > 0;
        let _ = ImmReleaseContext(hwnd, ctx);
        active
    }
}

pub(super) fn install(
    main: &Webview,
    lease: &str,
    hwnd: HWND,
    controller: &ICoreWebView2Controller,
    channel: Channel<GuestInput>,
) -> WinResult<Rc<GuestKeyboard>> {
    let keyboard = Rc::new(GuestKeyboard::default());
    let focus_event = |focused: bool, target: Channel<GuestInput>| {
        let state = keyboard.clone();
        FocusChangedEventHandler::create(Box::new(move |_, _| {
            state.reset();
            state.focused.set(focused);
            let sequence = FOCUS_SEQUENCE.with(|last| {
                let next = last.get() + 1;
                last.set(next);
                next
            });
            let _ = target.send(GuestInput::Focus(FocusChange {
                sequence: sequence.to_string(),
                focused,
            }));
            Ok(())
        }))
    };
    let host = main.state::<Arc<ShortcutHost>>().inner().clone();
    let owner = main.clone();
    let lease = lease.to_owned();
    let state = keyboard.clone();
    let mut token = 0;
    unsafe {
        controller.add_GotFocus(&focus_event(true, channel.clone()), &mut token)?;
        controller.add_LostFocus(&focus_event(false, channel.clone()), &mut token)?;
        controller.add_AcceleratorKeyPressed(
            &AcceleratorKeyPressedEventHandler::create(Box::new(move |_, args| {
                let Some(args) = args else { return Ok(()) };
                let mut handled = BOOL::default();
                args.Handled(&mut handled)?;
                let Some(focus) = focused_window(hwnd) else {
                    state.reset();
                    return Ok(());
                };
                if handled.as_bool()
                    || !state.focused.get()
                    || !owner.state::<BrowserGuests>().owns(owner.label(), &lease)
                {
                    state.reset();
                    return Ok(());
                }
                let settings = host.guest_settings();
                let Some(revision) = settings.revision.as_deref() else {
                    state.reset();
                    return Ok(());
                };
                let mut kind = COREWEBVIEW2_KEY_EVENT_KIND::default();
                let mut physical = COREWEBVIEW2_PHYSICAL_KEY_STATUS::default();
                let mut vk = 0;
                args.KeyEventKind(&mut kind)?;
                args.PhysicalKeyStatus(&mut physical)?;
                args.VirtualKey(&mut vk)?;
                let down = matches!(
                    kind,
                    COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN
                        | COREWEBVIEW2_KEY_EVENT_KIND_SYSTEM_KEY_DOWN
                );
                if !down
                    && !matches!(
                        kind,
                        COREWEBVIEW2_KEY_EVENT_KIND_KEY_UP
                            | COREWEBVIEW2_KEY_EVENT_KIND_SYSTEM_KEY_UP
                    )
                {
                    return Ok(());
                }
                let mut keys = [0; 256];
                if GetKeyboardState(&mut keys).is_err() {
                    state.reset();
                    return Ok(());
                }
                let pressed = |key: VIRTUAL_KEY| keys[usize::from(key.0)] & 0x80 != 0;
                let control = pressed(VK_CONTROL);
                let alt = pressed(VK_MENU) || physical.IsMenuKeyDown.as_bool();
                let shift = pressed(VK_SHIFT);
                let meta = pressed(VK_LWIN) || pressed(VK_RWIN);
                let layout = GetKeyboardLayout(GetWindowThreadProcessId(focus, None));
                let scan = if physical.ScanCode == 0 {
                    MapVirtualKeyExW(vk, MAPVK_VK_TO_VSC_EX, Some(layout))
                } else {
                    physical.ScanCode
                        | if physical.IsExtendedKey.as_bool() {
                            0xe000
                        } else {
                            0
                        }
                };
                let code = KeyCode::from_scancode(scan);
                let modifier = matches!(
                    code,
                    KeyCode::ControlLeft
                        | KeyCode::ControlRight
                        | KeyCode::AltLeft
                        | KeyCode::AltRight
                        | KeyCode::ShiftLeft
                        | KeyCode::ShiftRight
                        | KeyCode::SuperLeft
                        | KeyCode::SuperRight
                );
                let name = match code {
                    KeyCode::Unidentified(_) => format!("Unknown-{scan:x}-{vk:x}"),
                    _ => code.to_string(),
                };
                let mut scratch = [0u16; 8];
                // Bit 2 asks Windows to leave the layout's dead-key state untouched.
                let dead = down
                    && ToUnicodeEx(vk, physical.ScanCode, &keys, &mut scratch, 4, Some(layout)) < 0;
                let composing = vk == u32::from(VK_PROCESSKEY.0)
                    || vk == u32::from(VK_PACKET.0)
                    || ime_composing(focus);
                let input = KeyInput {
                    code: &name,
                    down,
                    repeat: down && physical.WasKeyDown.as_bool(),
                    modifier,
                    modifiers: u8::from(control)
                        | (u8::from(alt) << 1)
                        | (u8::from(shift) << 2)
                        | (u8::from(meta) << 3),
                    dead,
                    composing,
                    altgr: control && pressed(VK_RMENU),
                };
                let action = state.router.borrow_mut().route(
                    &input,
                    focus.0 as usize,
                    revision,
                    settings.recording,
                    |b| settings.matches(b),
                );
                if action.handled {
                    // Unblock the browser process before delivering to the separate shell webview.
                    args.SetHandled(true)?;
                }
                if let Some(binding) = action.binding {
                    let _ = channel.send(GuestInput::Shortcut(GuestShortcut {
                        kind: "webview",
                        frame_name: lease.clone(),
                        revision: revision.to_owned(),
                        code: binding.code(),
                        second_code: binding.second_code(),
                        repeat: input.repeat,
                        control,
                        alt,
                        shift,
                        meta,
                    }));
                }
                Ok(())
            })),
            &mut token,
        )?;
    }
    Ok(keyboard)
}
