//! The primary controller owns each command ID only for its current WebView2 request.
#[path = "main_context_menu_contract.rs"]
mod contract;

use contract::MenuEntry;
use ported_runtime::desktop_locale::DesktopMessages;
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::{Rc, Weak},
    sync::OnceLock,
};
use webview2_com::{
    take_pwstr, ContextMenuRequestedEventHandler, Microsoft::Web::WebView2::Win32::*,
};
use windows::{
    core::{w, Error, IUnknown, Interface, Result, BOOL, HSTRING, PCWSTR, PWSTR},
    Win32::{
        Foundation::{E_FAIL, HWND, LPARAM, LRESULT, POINT, WPARAM},
        System::Com::CoTaskMemFree,
        UI::{
            Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass},
            WindowsAndMessaging::*,
        },
    },
};

type Document = dyn Fn(&str) -> Option<(u64, &'static DesktopMessages)>;
thread_local! {
    static BINDINGS: RefCell<HashMap<usize, Weak<State>>> = RefCell::new(HashMap::new());
    static NEXT: Cell<usize> = const { Cell::new(1) };
}
fn next_id() -> Result<usize> {
    NEXT.with(|n| {
        let id = n.get();
        n.set(id.checked_add(1).ok_or_else(|| Error::from(E_FAIL))?);
        Ok(id)
    })
}
fn dispatch_message() -> u32 {
    static ID: OnceLock<u32> = OnceLock::new();
    *ID.get_or_init(|| unsafe { RegisterWindowMessageW(w!("DSH.Primary.EditContextMenu")) })
}

struct Popup(HMENU);
impl Drop for Popup {
    fn drop(&mut self) {
        unsafe {
            let _ = DestroyMenu(self.0);
        }
    }
}
struct Deferral(ICoreWebView2Deferral);
impl Drop for Deferral {
    fn drop(&mut self) {
        unsafe {
            let _ = self.0.Complete();
        }
    }
}
struct Request {
    serial: usize,
    uri: String,
    navigation: u64,
    point: POINT,
    popup: Popup,
    // Win32 uses local positive item IDs. WebView2 command IDs are opaque i32s.
    commands: Vec<Option<i32>>,
    _deferral: Deferral,
    args: ICoreWebView2ContextMenuRequestedEventArgs,
}
struct State {
    view_identity: usize,
    hwnd: HWND,
    key: usize,
    document: Box<Document>,
    pending: RefCell<Option<Request>>,
    showing: Cell<bool>,
    serial: Cell<usize>,
    closed: Cell<bool>,
}
impl State {
    fn cancel(&self) {
        self.serial.set(0);
        let pending = self.pending.take();
        if self.showing.get() {
            unsafe {
                let _ = EndMenu();
            }
        }
        drop(pending);
    }
    fn request(&self, args: ICoreWebView2ContextMenuRequestedEventArgs) -> Result<()> {
        unsafe {
            args.SetHandled(true)?;
            self.cancel();
            if self.closed.get() {
                return Ok(());
            }
            let target = args.ContextMenuTarget()?;
            let mut main = BOOL::default();
            target.IsRequestedForMainFrame(&mut main)?;
            if !main.as_bool() {
                return Ok(());
            }
            let mut raw = PWSTR::null();
            target.PageUri(&mut raw)?;
            let uri = take_pwstr(raw);
            let Some((navigation, messages)) = (self.document)(&uri) else {
                return Ok(());
            };
            let mut editable = BOOL::default();
            target.IsEditable(&mut editable)?;
            let entries = contract::entries(
                editable.as_bool(),
                !editable.as_bool() && has_text(&target)?,
            );
            if entries.is_empty() {
                return Ok(());
            }
            let items = commands(args.MenuItems()?, entries)?;
            let (popup, selected) = build_menu(entries, messages, &items)?;
            let mut point = POINT::default();
            // Electron popup({ window }) defaults both coordinates to the mouse cursor.
            GetCursorPos(&mut point)?;
            let serial = next_id()?;
            let request = Request {
                serial,
                uri,
                navigation,
                point,
                popup,
                commands: selected,
                _deferral: Deferral(args.GetDeferral()?),
                args,
            };
            self.serial.set(serial);
            self.pending.replace(Some(request));
            // PostMessage guarantees that TrackPopupMenu will run after this COM callback returns.
            if let Err(error) = PostMessageW(
                Some(self.hwnd),
                dispatch_message(),
                WPARAM(self.key),
                LPARAM(serial as isize),
            ) {
                self.cancel();
                return Err(error);
            }
            Ok(())
        }
    }
    fn current(&self, request: &Request) -> bool {
        !self.closed.get()
            && self.serial.get() == request.serial
            && (self.document)(&request.uri).is_some_and(|(id, _)| id == request.navigation)
    }
    fn show(&self, serial: usize) -> Result<()> {
        if self.serial.get() != serial || self.showing.get() {
            return Ok(());
        }
        let Some(request) = self.pending.take() else {
            return Ok(());
        };
        if !self.current(&request) {
            return Ok(());
        }
        self.showing.set(true);
        let choice = unsafe {
            TrackPopupMenu(
                request.popup.0,
                TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON,
                request.point.x,
                request.point.y,
                None,
                self.hwnd,
                None,
            )
        };
        self.showing.set(false);
        if self.current(&request) {
            if let Some(command) = selected_command(&request.commands, choice.0) {
                unsafe {
                    request.args.SetSelectedCommandId(command)?;
                }
            }
        }
        // A new request can arrive in the Win32 modal loop. Only the outer loop may show it.
        let next = self.pending.borrow().as_ref().map(|r| r.serial);
        if let Some(serial) = next {
            unsafe {
                PostMessageW(
                    Some(self.hwnd),
                    dispatch_message(),
                    WPARAM(self.key),
                    LPARAM(serial as isize),
                )?;
            }
        }
        Ok(())
    }
}
pub(super) fn owned_document(page: &str, current: &str, scheme: Option<&str>) -> bool {
    let (Ok(mut page), Ok(mut current)) = (tauri::Url::parse(page), tauri::Url::parse(current))
    else {
        return false;
    };
    page.set_fragment(None);
    current.set_fragment(None);
    page == current
        && matches!(page.path(), "/" | "/index.html")
        && crate::shell_navigation::route(&page, scheme) == crate::shell_navigation::Route::App
}

fn selected_command(commands: &[Option<i32>], choice: i32) -> Option<i32> {
    let index = usize::try_from(choice).ok()?.checked_sub(1)?;
    commands.get(index).copied().flatten()
}

fn has_text(target: &ICoreWebView2ContextMenuTarget) -> Result<bool> {
    unsafe {
        let mut selected = BOOL::default();
        target.HasSelection(&mut selected)?;
        if !selected.as_bool() {
            return Ok(false);
        }
        let mut raw = PWSTR::null();
        target.SelectionText(&mut raw)?;
        let nonempty = !raw.is_null() && *raw.0 != 0;
        CoTaskMemFree(Some(raw.0.cast()));
        Ok(nonempty)
    }
}
fn commands(
    items: ICoreWebView2ContextMenuItemCollection,
    entries: &[MenuEntry],
) -> Result<HashMap<String, i32>> {
    let mut found = HashMap::new();
    let mut collections = vec![items];
    unsafe {
        while let Some(items) = collections.pop() {
            let mut count = 0;
            items.Count(&mut count)?;
            for i in 0..count {
                let item = items.GetValueAtIndex(i)?;
                let mut kind = COREWEBVIEW2_CONTEXT_MENU_ITEM_KIND::default();
                item.Kind(&mut kind)?;
                if kind != COREWEBVIEW2_CONTEXT_MENU_ITEM_KIND_COMMAND
                    && kind != COREWEBVIEW2_CONTEXT_MENU_ITEM_KIND_SUBMENU
                {
                    continue;
                }
                let mut enabled = BOOL::default();
                item.IsEnabled(&mut enabled)?;
                if !enabled.as_bool() {
                    continue;
                }
                if kind == COREWEBVIEW2_CONTEXT_MENU_ITEM_KIND_SUBMENU {
                    collections.push(item.Children()?);
                    continue;
                }
                let mut raw = PWSTR::null();
                item.Name(&mut raw)?;
                let name = take_pwstr(raw);
                if entries
                    .iter()
                    .any(|entry| matches!(entry, MenuEntry::Command(role) if role.name()==name))
                {
                    let mut id = -1;
                    item.CommandId(&mut id)?;
                    if id != -1 {
                        found.entry(name).or_insert(id);
                    }
                }
            }
        }
    }
    Ok(found)
}
fn build_menu(
    entries: &[MenuEntry],
    messages: &DesktopMessages,
    items: &HashMap<String, i32>,
) -> Result<(Popup, Vec<Option<i32>>)> {
    let popup = Popup(unsafe { CreatePopupMenu()? });
    let mut commands = Vec::new();
    for entry in entries {
        match *entry {
            MenuEntry::Separator => unsafe {
                AppendMenuW(popup.0, MF_SEPARATOR, 0, PCWSTR::null())?;
            },
            MenuEntry::Command(role) => {
                let command = items.get(role.name()).copied();
                commands.push(command);
                let flags = if command.is_some() {
                    MF_STRING
                } else {
                    MF_STRING | MF_GRAYED
                };
                let caption = HSTRING::from(role.caption(messages).replace('&', "&&"));
                unsafe {
                    AppendMenuW(popup.0, flags, commands.len(), &caption)?;
                }
            }
        }
    }
    Ok((popup, commands))
}

unsafe extern "system" fn window_message(
    hwnd: HWND,
    msg: u32,
    wp: WPARAM,
    lp: LPARAM,
    key: usize,
    _: usize,
) -> LRESULT {
    if msg == dispatch_message() && wp.0 == key {
        let state = BINDINGS.with(|b| b.borrow().get(&key).and_then(Weak::upgrade));
        if let Some(state) = state.filter(|s| s.hwnd == hwnd) {
            if let Err(error) = state.show(lp.0 as usize) {
                state.cancel();
                eprintln!("Desktop edit menu: {error}");
            }
        }
        return LRESULT(0);
    }
    if msg == WM_NCDESTROY {
        let state = BINDINGS.with(|b| b.borrow_mut().remove(&key).and_then(|w| w.upgrade()));
        if let Some(state) = state {
            state.closed.set(true);
            state.cancel();
        }
        let _ = RemoveWindowSubclass(hwnd, Some(window_message), key);
    }
    DefSubclassProc(hwnd, msg, wp, lp)
}

pub(super) struct Binding {
    core: ICoreWebView2_11,
    state: Rc<State>,
    token: Option<i64>,
}
impl Binding {
    pub(super) fn on_navigation(&self) -> impl Fn() + 'static {
        let state = Rc::downgrade(&self.state);
        move || {
            if let Some(state) = state.upgrade() {
                state.cancel();
            }
        }
    }
}
impl Drop for Binding {
    fn drop(&mut self) {
        self.state.closed.set(true);
        let replaced = BINDINGS.with(|b| {
            let mut bindings = b.borrow_mut();
            bindings.remove(&self.state.key);
            bindings
                .values()
                .filter_map(Weak::upgrade)
                .any(|s| !s.closed.get() && s.view_identity == self.state.view_identity)
        });
        unsafe {
            if !replaced {
                if let Ok(settings) = self.core.Settings() {
                    let _ = settings.SetAreDefaultContextMenusEnabled(false);
                }
            }
            if let Some(token) = self.token.take() {
                let _ = self.core.remove_ContextMenuRequested(token);
            }
            let _ = RemoveWindowSubclass(self.state.hwnd, Some(window_message), self.state.key);
            self.state.cancel();
        }
    }
}
pub(super) fn install(
    core: &ICoreWebView2,
    controller: &ICoreWebView2Controller,
    document: impl Fn(&str) -> Option<(u64, &'static DesktopMessages)> + 'static,
) -> Result<Binding> {
    unsafe {
        let events = core.cast::<ICoreWebView2_11>()?;
        let mut parent = HWND::default();
        controller.ParentWindow(&mut parent)?;
        let hwnd = GetAncestor(parent, GA_ROOT);
        if hwnd.is_invalid() || dispatch_message() == 0 {
            return Err(Error::from_thread());
        }
        let key = next_id()?;
        let state = Rc::new(State {
            view_identity: core.cast::<IUnknown>()?.as_raw() as usize,
            hwnd,
            key,
            document: Box::new(document),
            pending: RefCell::new(None),
            serial: Cell::new(0),
            showing: Cell::new(false),
            closed: Cell::new(false),
        });
        SetWindowSubclass(hwnd, Some(window_message), key, 0).ok()?;
        BINDINGS.with(|b| b.borrow_mut().insert(key, Rc::downgrade(&state)));
        let mut binding = Binding {
            core: events,
            state: state.clone(),
            token: None,
        };
        let weak = Rc::downgrade(&state);
        let mut token = 0;
        binding.core.add_ContextMenuRequested(
            &ContextMenuRequestedEventHandler::create(Box::new(move |_, args| {
                if let Some(args) = args {
                    if let Some(state) = weak.upgrade() {
                        state.request(args)?;
                    } else {
                        args.SetHandled(true)?;
                    }
                }
                Ok(())
            })),
            &mut token,
        )?;
        binding.token = Some(token);
        // A disabled WebView2 setting suppresses this event as well as the native browser menu.
        core.Settings()?.SetAreDefaultContextMenusEnabled(true)?;
        Ok(binding)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn menu_selection_uses_the_enabled_webview_command_for_the_request() {
        // Zero is a valid WebView ID. The Win32 zero return denotes dismissal.
        let ids = [None, Some(0), Some(42003), Some(-4)];
        for (choice, result) in [
            (-1, None),
            (0, None),
            (1, None),
            (2, Some(0)),
            (3, Some(42003)),
            (4, Some(-4)),
            (5, None),
        ] {
            assert_eq!(selected_command(&ids, choice), result);
        }
    }
    #[test]
    fn page_and_live_document_share_primary_origin_path_and_query() {
        let url = "http://tauri.localhost/index.html?p=1#first";
        assert!(owned_document(
            url,
            "http://tauri.localhost/index.html?p=1#next",
            Some("http")
        ));
        assert!(!owned_document(
            url,
            "http://tauri.localhost/index.html?p=2",
            Some("http")
        ));
        assert!(!owned_document(url, url, Some("https")));
        for foreign in [
            "http://example.org/",
            "http://tauri.localhost/welcome.html",
            "about:blank",
        ] {
            assert!(!owned_document(foreign, foreign, Some("http")));
        }
    }
    #[test]
    fn native_popup_draws_localized_commands_separators_and_disabled_roles() {
        let messages = ported_runtime::desktop_locale::resolve("ja").messages;
        let items = HashMap::from([("undo".to_owned(), 104), ("copy".to_owned(), 0)]);
        let entries = contract::entries(true, false);
        let (popup, commands) = build_menu(entries, messages, &items).unwrap();
        unsafe {
            assert_eq!(GetMenuItemCount(Some(popup.0)), entries.len() as i32);
            for (pos, entry) in entries.iter().enumerate() {
                let flags = GetMenuState(popup.0, pos as u32, MF_BYPOSITION);
                assert_ne!(flags, u32::MAX);
                match entry {
                    MenuEntry::Separator => assert_ne!(flags & MF_SEPARATOR.0, 0),
                    MenuEntry::Command(role) => {
                        let mut text = [0u16; 128];
                        let len =
                            GetMenuStringW(popup.0, pos as u32, Some(&mut text), MF_BYPOSITION);
                        assert_eq!(
                            String::from_utf16(&text[..len as usize]).unwrap(),
                            role.caption(messages)
                        );
                        assert_eq!(flags & MF_GRAYED.0 != 0, !items.contains_key(role.name()));
                        let local = GetMenuItemID(popup.0, pos as i32);
                        assert_eq!(
                            selected_command(&commands, local as i32),
                            items.get(role.name()).copied()
                        );
                    }
                }
            }
        }
    }
}
