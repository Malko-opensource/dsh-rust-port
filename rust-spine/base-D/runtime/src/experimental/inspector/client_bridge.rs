//! Client-realm CDP bridge implemented by the desktop shell. On Windows the shell implements it over
//! WebView2 (`ICoreWebView2::CallDevToolsProtocolMethod`, `ICoreWebView2_11::
//! CallDevToolsProtocolMethodForSession` for `sessionId` traffic, and one
//! `GetDevToolsProtocolEventReceiver(name)` subscription per forwarded event name, since WebView2
//! has no wildcard event receiver). Calls must be marshalled to the webview's UI thread; replies
//! may arrive on any thread. macOS and Linux have no implementation: WKWebView and WebKitGTK expose
//! no Chrome DevTools Protocol, so no client page target is listed there.

use std::sync::Arc;

/// One renderer the shell offers for inspection.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClientTarget {
    /// Stable hub-side id; used in `/devtools/page/<id>`.
    pub id: String,
    pub title: String,
    pub url: String,
}

/// Raw CDP event JSON (`{"method":..,"params":..[,"sessionId":..]}`) delivered to one attachment.
pub type EventSink = Arc<dyn Fn(String) + Send + Sync>;
/// Completion of one forwarded call: the `result` object JSON, or a CDP error message.
pub type Reply = Box<dyn FnOnce(Result<String, String>) + Send>;

/// One DevTools connection attached to a client renderer.
pub trait ClientAttachment: Send + Sync {
    /// Forward one call; `params` is the JSON object text.
    fn call(&self, session_id: Option<&str>, method: &str, params: &str, reply: Reply);
    /// Stop event delivery for this attachment.
    fn detach(&self);
}

/// The shell side of the client realm.
pub trait ClientCdpBridge: Send + Sync {
    fn targets(&self) -> Vec<ClientTarget>;
    fn attach(&self, target_id: &str, events: EventSink) -> Result<Arc<dyn ClientAttachment>, String>;
}

/// The event names the Windows bridge subscribes to; the frontend panels this keeps working are
/// Elements, Styles, Console, Sources, Network and Debugger.
pub const FORWARDED_EVENT_DOMAINS: [&str; 10] =
    ["Runtime", "Log", "Network", "Page", "DOM", "CSS", "Debugger", "Overlay", "Target", "Inspector"];
