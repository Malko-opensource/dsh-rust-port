use crate::{browser_guests::BrowserGuests, browser_policy::GuestPolicy};
use serde::{Deserialize, Serialize};
use tauri::{ipc::Channel, Manager, State, Webview};

#[cfg(any(windows, test))]
#[path = "browser_loads.rs"]
pub(crate) mod loads;

#[cfg(windows)]
#[path = "browser_webview2.rs"]
mod platform;

#[cfg(windows)]
pub(crate) fn unbind_owner(app: &tauri::AppHandle) {
    let _ = app.run_on_main_thread(platform::unbind_owner);
}

#[cfg(windows)]
pub(crate) fn sync_theme(app: &tauri::AppHandle) -> Result<(), String> {
    let owner = app.clone();
    app.run_on_main_thread(move || {
        let pref = *owner.state::<crate::shell_theme::Appearance>().0.lock().unwrap();
        platform::sync_theme(pref);
    }).map_err(|e| e.to_string())
}

#[derive(Debug, Clone, Copy, Deserialize)]
pub(crate) struct Clip {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

#[derive(Debug, Clone, Copy, Deserialize)]
pub(crate) struct Bounds {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub visible: bool,
    pub clip: Option<Clip>,
}

impl Bounds {
    fn clipped(self, view: &Webview) -> Result<Self, String> {
        let size = view.window().inner_size().map_err(|e| e.to_string())?;
        Ok(self.in_window(size.width, size.height))
    }

    fn in_window(mut self, width: u32, height: u32) -> Self {
        let w = i32::try_from(self.width).unwrap_or(i32::MAX);
        let h = i32::try_from(self.height).unwrap_or(i32::MAX);
        let mut clip = self.clip.unwrap_or(Clip {
            left: 0,
            top: 0,
            right: w,
            bottom: h,
        });
        let edge = |limit: u32, origin: i32, extent: i32| {
            (i64::from(limit) - i64::from(origin)).clamp(0, i64::from(extent)) as i32
        };
        clip.left = clip.left.clamp(edge(0, self.x, w), w);
        clip.top = clip.top.clamp(edge(0, self.y, h), h);
        clip.right = clip.right.clamp(0, edge(width, self.x, w));
        clip.bottom = clip.bottom.clamp(0, edge(height, self.y, h));
        self.visible &= clip.left < clip.right
            && clip.top < clip.bottom
            && self.width <= i32::MAX as u32
            && self.height <= i32::MAX as u32;
        self.clip = Some(clip);
        self
    }
}

#[derive(Clone, Serialize)]
pub(crate) struct FocusChange {
    pub sequence: String,
    pub focused: bool,
}

#[derive(Clone, Serialize)]
#[serde(untagged)]
#[cfg_attr(not(windows), allow(dead_code))]
pub(crate) enum GuestInput {
    Focus(FocusChange),
    Shortcut(GuestShortcut),
}
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GuestShortcut {
    pub kind: &'static str,
    pub frame_name: String,
    pub revision: String,
    pub code: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub second_code: Option<&'static str>,
    pub repeat: bool,
    pub control: bool,
    pub alt: bool,
    pub shift: bool,
    pub meta: bool,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Observation {
    kind: &'static str,
    navigation_id: String,
    url: String,
    title: String,
    loading: bool,
    can_go_back: bool,
    can_go_forward: bool,
    error_code: Option<i32>,
    error_description: Option<String>,
}

impl Observation {
    #[cfg(windows)]
    fn lifecycle(kind: &'static str, id: u64) -> Self {
        Self {
            kind, navigation_id: id.to_string(), url: String::new(), title: String::new(),
            loading: false, can_go_back: false, can_go_forward: false,
            error_code: None, error_description: None,
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum Navigation {
    Load,
    GoBack,
    GoForward,
    Reload,
    ClearHistory,
}

fn owns(view: &Webview, lease: &str) -> Result<(), String> {
    if view.label() == "main" && view.state::<BrowserGuests>().owns(view.label(), lease) {
        Ok(())
    } else {
        Err("Unknown browser guest".into())
    }
}

async fn on_ui<T: Send + 'static, F>(view: &Webview, call: F) -> Result<T, String>
where
    F: FnOnce(tauri::webview::PlatformWebview) -> Result<T, String> + Send + 'static,
{
    let (send, receive) = tokio::sync::oneshot::channel();
    view.with_webview(move |platform| {
        let _ = send.send(call(platform));
    })
    .map_err(|e| e.to_string())?;
    receive.await.map_err(|_| "Guest UI closed".to_string())?
}

#[cfg(windows)]
pub(crate) async fn acquire(
    view: &Webview,
    workspace: Option<Vec<u16>>,
) -> Result<crate::browser_guests::Reservation, String> {
    let main = view.clone();
    on_ui(view, move |platform| {
        platform::bind_owner(
            &platform.controller(),
            main.app_handle().clone(),
            main.label().to_owned(),
        )
        .map_err(|e| e.to_string())?;
        main.state::<BrowserGuests>()
            .acquire(main.label(), workspace)
    })
    .await
}

#[tauri::command]
pub(crate) async fn browser_attach(
    webview: Webview,
    guests: State<'_, BrowserGuests>,
    lease: String,
    partition: String,
    bounds: Bounds,
    events: Channel<Observation>,
    focus: Channel<GuestInput>,
) -> Result<(), String> {
    if webview.label() != "main" {
        return Err("Unknown workspace window".into());
    }
    let _creating = guests.creating.lock().await;
    guests.attach(webview.label(), &lease, &partition)?;
    let policy = GuestPolicy::new(webview.url().map_err(|e| e.to_string())?);
    let main = webview.clone();
    on_ui(&webview, move |wv| {
        owns(&main, &lease)?;
        let bounds = bounds.clipped(&main)?;
        platform::attach(&main, wv, &lease, &partition, bounds, policy, events, focus)
    })
    .await
}

#[tauri::command]
pub(crate) async fn browser_bounds(
    webview: Webview,
    lease: String,
    bounds: Bounds,
) -> Result<(), String> {
    owns(&webview, &lease)?;
    let main = webview.clone();
    on_ui(&webview, move |_| {
        owns(&main, &lease)?;
        platform::bounds(&lease, bounds.clipped(&main)?)
    })
    .await
}

#[tauri::command]
pub(crate) async fn browser_navigate(
    webview: Webview,
    lease: String,
    command: Navigation,
    url: Option<String>,
) -> Result<(), String> {
    owns(&webview, &lease)?;
    let target = match command {
        Navigation::Load => {
            let target =
                tauri::Url::parse(url.as_deref().unwrap_or("")).map_err(|e| e.to_string())?;
            if !GuestPolicy::new(webview.url().map_err(|e| e.to_string())?)
                .allows_navigation(&target)
            {
                return Err("Browser navigation refused".into());
            }
            Some(target)
        }
        _ => None,
    };
    let main = webview.clone();
    on_ui(&webview, move |_| {
        owns(&main, &lease)?;
        platform::navigate(&lease, command, target)
    })
    .await
}

pub(crate) async fn close(view: &Webview, lease: String) -> Result<(), String> {
    let (send, receive) = tokio::sync::oneshot::channel();
    view.app_handle()
        .run_on_main_thread(move || {
            platform::remove(&lease);
            let _ = send.send(());
        })
        .map_err(|e| e.to_string())?;
    receive.await.map_err(|_| "Guest UI closed".to_owned())
}

pub(crate) async fn close_for_update(app: &tauri::AppHandle, ids: Vec<String>) -> Result<(), String> {
    let (done, settled) = tokio::sync::oneshot::channel();
    app.run_on_main_thread(move || {
        for id in ids { platform::remove(&id); }
        let _ = done.send(());
    }).map_err(|error| error.to_string())?;
    settled.await.map_err(|_| "Guest UI closed".into())
}

pub(crate) fn retire_owner(app: &tauri::AppHandle, ids: Vec<String>) {
    if !ids.is_empty() {
        // The registry has already invalidated these unique leases. Post the HWND
        // teardown after the COM notification and its controller creation stack unwind.
        let app = app.clone();
        tauri::async_runtime::spawn(async move {
            let _ = app.run_on_main_thread(move || {
                for id in ids { platform::remove(&id); }
            });
        });
    }
}

pub(crate) fn cover_for_notice(app: &tauri::AppHandle, covered: bool) {
    let _ = app.run_on_main_thread(move || platform::cover_for_notice(covered));
}

#[cfg(not(windows))]
mod platform {
    use super::*;
    const MESSAGE: &str = "Native sidebar guest requires Windows WebView2";
    pub(super) fn attach(
        _: &Webview,
        _: tauri::webview::PlatformWebview,
        _: &str,
        _: &str,
        _: Bounds,
        _: GuestPolicy,
        _: Channel<Observation>,
        _: Channel<GuestInput>,
    ) -> Result<(), String> {
        Err(MESSAGE.into())
    }
    pub(super) fn bounds(_: &str, _: Bounds) -> Result<(), String> {
        Err(MESSAGE.into())
    }
    pub(super) fn navigate(_: &str, _: Navigation, _: Option<tauri::Url>) -> Result<(), String> {
        Err(MESSAGE.into())
    }
    pub(super) fn remove(_: &str) {}
    pub(super) fn cover_for_notice(_: bool) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_window_clips_child_pixels_without_resizing_the_document() {
        let full = Bounds {
            x: -30,
            y: 20,
            width: 200,
            height: 100,
            visible: true,
            clip: None,
        };
        let clipped = full.in_window(90, 70);
        let clip = clipped.clip.unwrap();
        assert!(clipped.visible);
        assert_eq!((clipped.x, clipped.width, clipped.height), (-30, 200, 100));
        assert_eq!(
            (clip.left, clip.top, clip.right, clip.bottom),
            (30, 0, 120, 50)
        );
        let outside = Bounds {
            x: i32::MIN,
            ..full
        }
        .in_window(90, 70);
        assert!(!outside.visible);
    }
}
