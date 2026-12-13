//! Primary renderer diagnostics. Neither the preload proof nor its observer is installed on a guest.
use serde_json::Value;
use std::sync::Mutex;
use tauri::{Manager, Webview};
use uuid::Uuid;
#[cfg(windows)]
#[path = "renderer_diagnostics_windows.rs"]
mod platform;
#[path = "renderer_diagnostics_contract.rs"]
mod source;

#[derive(Default)]
pub(crate) struct PrimaryProof(Mutex<Option<Uuid>>);

impl PrimaryProof {
    pub(crate) fn install(&self) -> Uuid {
        let id = Uuid::new_v4();
        *self.0.lock().unwrap() = Some(id);
        id
    }

    fn owns(&self, id: Uuid) -> bool {
        *self.0.lock().unwrap() == Some(id)
    }

    pub(crate) fn retire(&self) -> Option<Uuid> {
        self.0.lock().unwrap().take()
    }
}

#[cfg(windows)]
pub(crate) use platform::{attach, unbind};
#[cfg(any(windows, test))]
#[derive(Default)]
pub(crate) struct InitialNavigation(Mutex<(bool, Option<tauri::Url>)>);
#[cfg(any(windows, test))]
impl InitialNavigation {
    pub(crate) fn allow(&self, url: &tauri::Url) -> bool {
        let mut gate = self.0.lock().unwrap();
        if !gate.0 {
            gate.1 = Some(url.clone());
        }
        gate.0
    }
    fn open(&self) -> Option<tauri::Url> {
        let mut gate = self.0.lock().unwrap();
        gate.0 = true;
        gate.1.take()
    }
}

#[cfg(windows)]
pub(crate) fn bootstrap(id: Uuid, scheme: &str, initialize: &str) -> String {
    format!(
        "{}(\"{id}\", \"{scheme}://tauri.localhost\", function () {{ {initialize} }});",
        include_str!("renderer_boot.js")
    )
}

#[cfg(windows)]
fn current(app: &tauri::AppHandle, id: Uuid) -> bool {
    app.try_state::<crate::shell_window::Primary>()
        .is_some_and(|primary| primary.proof.owns(id))
        && app.get_webview("main").is_some()
}

#[cfg(windows)]
pub(crate) async fn verify_document(
    webview: &Webview,
    token: &str,
    document_id: &str,
) -> Result<(), String> {
    let app = webview.app_handle();
    let local = crate::shell_window::local_scheme(app);
    let id = Uuid::parse_str(token).map_err(|_| source::FOREIGN_FRAME)?;
    let trusted = webview.label() == "main"
        && webview.window().label() == "main"
        && current(app, id)
        && webview.url().is_ok_and(|url| {
            crate::shell_navigation::route(&url, local) == crate::shell_navigation::Route::App
        });
    if !trusted {
        return Err(source::FOREIGN_FRAME.into());
    }
    // Re-read the proof from the actual current top frame. Queued messages from a
    // replaced document must not become fatal reports against its successor.
    if document_id.len() != 32 || !document_id.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(source::FOREIGN_FRAME.into());
    }
    let (send, received) = tokio::sync::oneshot::channel();
    let send = Mutex::new(Some(send));
    webview
        .eval_with_callback("window.__DSH_BOOT_DOCUMENT_ID__", move |json| {
            if let Some(send) = send.lock().unwrap().take() {
                let _ = send.send(json);
            }
        })
        .map_err(|_| source::FOREIGN_FRAME)?;
    let response = tokio::time::timeout(std::time::Duration::from_secs(5), received)
        .await
        .map_err(|_| source::FOREIGN_FRAME)?
        .map_err(|_| source::FOREIGN_FRAME)?;
    if serde_json::from_str::<String>(&response).ok().as_deref() != Some(document_id)
        || !current(app, id)
    {
        return Err(source::FOREIGN_FRAME.into());
    }
    Ok(())
}

#[tauri::command]
pub(crate) async fn shell_boot_failed(
    webview: Webview,
    token: String,
    document_id: String,
    message: Value,
    preload: bool,
) -> Result<(), String> {
    #[cfg(windows)]
    {
        verify_document(&webview, &token, &document_id).await?;
        let app = webview.app_handle();
        let text = message.as_str().ok_or(source::NON_TEXT)?;
        crate::startup_recovery::report(
            app,
            if preload {
                ported_runtime::desktop_recovery::CrashSource::Renderer
            } else {
                ported_runtime::desktop_recovery::CrashSource::WebBoot
            },
            text.to_owned(),
        );
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = (webview, token, document_id, message, preload);
        Err(source::FOREIGN_FRAME.into())
    }
}

#[cfg(any(windows, test))]
fn console_message(json: &str) -> Option<String> {
    #[derive(serde::Deserialize)]
    struct Event {
        message: Message,
    }
    #[derive(serde::Deserialize)]
    struct Message {
        level: String,
        text: String,
        #[serde(default)]
        url: String,
        #[serde(default)]
        line: u64,
    }
    let m = serde_json::from_str::<Event>(json).ok()?.message;
    (m.level == "error").then(|| source::console_line(&m.url, m.line, &m.text))
}

// Blink's browser-originated entries use a zero-based source line. JavaScript
// exception and console API lines already arrive via the V8 Console domain.
#[cfg(any(windows, test))]
fn browser_log(json: &str) -> Option<String> {
    #[derive(serde::Deserialize)]
    struct Event {
        entry: Entry,
    }
    #[derive(serde::Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Entry {
        source: String,
        level: String,
        text: String,
        #[serde(default)]
        url: String,
        line_number: Option<u64>,
    }
    let m = serde_json::from_str::<Event>(json).ok()?.entry;
    (m.level == "error" && m.source != "javascript").then(|| {
        source::console_line(
            &m.url,
            m.line_number.map_or(0, |line| line.saturating_add(1)),
            &m.text,
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn replacement_invalidates_the_preceding_window_and_releases_navigation_once() {
        let proof = PrimaryProof::default();
        let old = proof.install();
        let new = proof.install();
        assert!(!proof.owns(old));
        assert!(proof.owns(new));
        assert_eq!(proof.retire(), Some(new));
        assert!(!proof.owns(new));
        let gate = InitialNavigation::default();
        let url = tauri::Url::parse("http://tauri.localhost/").unwrap();
        let already_bound = InitialNavigation::default();
        assert!(already_bound.open().is_none());
        assert!(already_bound.allow(&url));
        assert!(!gate.allow(&url));
        assert_eq!(gate.open(), Some(url.clone()));
        assert!(gate.allow(&url));
        assert_eq!(gate.open(), None);
    }
    #[test]
    fn renderer_console_preserves_browser_source_line_and_error_level() {
        assert_eq!(browser_log(r#"{"entry":{"source":"network","level":"error","text":"failed","url":"asset","lineNumber":0}}"#).as_deref(), Some("asset:1 failed"));
        assert_eq!(
            browser_log(r#"{"entry":{"source":"javascript","level":"error","text":"duplicate"}}"#),
            None
        );
        assert_eq!(
            console_message(
                r#"{"message":{"level":"error","text":"boom","url":"app.js","line":19}}"#
            )
            .as_deref(),
            Some("app.js:19 boom")
        );
        assert_eq!(
            console_message(r#"{"message":{"level":"info","text":"ok"}}"#),
            None
        );
        assert_eq!(
            console_message(r#"{"message":{"level":"error","text":"early"}}"#).as_deref(),
            Some(":0 early")
        );
    }
}
