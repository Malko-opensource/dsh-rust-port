//! One wry webview island inside the GPUI window.
//!
//! The island is a native child view (WKWebView on macOS, WebView2 on
//! Windows, WebKitGTK on Linux/X11) laid over the GPUI surface. GPUI lays out
//! a placeholder element; its prepaint moves the webview to the placeholder's
//! bounds (logical pixels, so HiDPI scale is the platform's on both sides).
//!
//! JSON gateway contract (the same packets the Svelte app gets from the
//! Session host routes): the page calls `dsh.call(endpoint, request)`, which
//! posts `{id, endpoint, request}` over wry's IPC; the shell runs
//! `SpikeHost::call` and answers with `window.__dshReply(id, ok, text)`,
//! where `text` is the `{ok: true, value}` packet or the IPC failure.
use crate::host::SpikeHost;
use gpui::{AnyElement, Bounds, Context, IntoElement, Pixels, Window, canvas, prelude::*};
use std::{rc::Rc, sync::Arc};
use tokio::sync::mpsc;
use wry::{
    Rect, WebView, WebViewBuilder,
    dpi::{LogicalPosition, LogicalSize},
};

pub const PAGE: &str = include_str!("island.html");

#[derive(serde::Deserialize)]
struct Call {
    id: u64,
    endpoint: String,
    request: serde_json::Value,
}

/// A diagnostic line from the page (its load-time self-check).
#[derive(serde::Deserialize)]
struct Log {
    log: String,
}

pub struct Island {
    webview: Rc<WebView>,
}

/// Only these Session host reads are open to the island (no writes).
const ALLOWED: &[&str] = &["session/list", "session/page", "session/projections"];

impl Island {
    pub fn mount<V: 'static>(window: &mut Window, host: Arc<SpikeHost>, cx: &mut Context<V>) -> Result<Self, String> {
        let (calls, mut inbox) = mpsc::unbounded_channel::<String>();
        let webview = WebViewBuilder::new()
            .with_html(PAGE)
            .with_bounds(Rect { position: LogicalPosition::new(0.0, 0.0).into(), size: LogicalSize::new(1.0, 1.0).into() })
            .with_devtools(cfg!(debug_assertions))
            // Runs on the main thread; it only queues the text.
            .with_ipc_handler(move |request| {
                let _ = calls.send(request.body().clone());
            })
            .build_as_child(&*window)
            .map_err(|error| error.to_string())?;
        let webview = Rc::new(webview);
        let target = Rc::downgrade(&webview);
        // GPUI foreground task: serve each call through the host mailbox and
        // answer on the main thread, where the WebView lives.
        cx.spawn(async move |_, _| {
            while let Some(text) = inbox.recv().await {
                if let Ok(Log { log }) = serde_json::from_str::<Log>(&text) {
                    eprintln!("[island] {log}");
                    crate::timing::mark("island log");
                    continue;
                }
                let (id, outcome) = match serde_json::from_str::<Call>(&text) {
                    Ok(call) if ALLOWED.contains(&call.endpoint.as_str()) => {
                        (call.id, host.call(call.endpoint, call.request.to_string()).await)
                    }
                    Ok(call) => (call.id, Err(format!("island: {} is not open to webview islands", call.endpoint))),
                    Err(error) => (0, Err(format!("island: malformed call: {error}"))),
                };
                let Some(webview) = target.upgrade() else { break };
                let (ok, text) = match outcome {
                    Ok(packet) => (true, packet),
                    Err(error) => (false, error),
                };
                let script = format!(
                    "window.__dshReply({id}, {ok}, {})",
                    serde_json::to_string(&text).unwrap_or_else(|_| "\"\"".into())
                );
                if let Err(error) = webview.evaluate_script(&script) {
                    eprintln!("island: reply failed: {error}");
                }
            }
        })
        .detach();
        Ok(Self { webview })
    }

    /// The placeholder that positions the webview.
    pub fn element(&self) -> AnyElement {
        let webview = self.webview.clone();
        canvas(
            move |bounds: Bounds<Pixels>, _window, _cx| {
                let rect = Rect {
                    position: LogicalPosition::new(f64::from(bounds.origin.x), f64::from(bounds.origin.y)).into(),
                    size: LogicalSize::new(f64::from(bounds.size.width), f64::from(bounds.size.height)).into(),
                };
                if let Err(error) = webview.set_bounds(rect) {
                    eprintln!("island: set_bounds failed: {error}");
                }
            },
            |_, _, _, _| {},
        )
        .size_full()
        .into_any_element()
    }
}
