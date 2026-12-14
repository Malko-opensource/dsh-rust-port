//! Update channel selection from the product document (original main.ts
//! `updatesChannelGet`, `updatesChannelSet` and `updatesChannelChanged`).
use crate::document_owner::{Document, REJECTED};
use ported_runtime::desktop_settings::{Channel, StartupSettings};
use serde_json::{json, Value};
use tauri::{AppHandle, Emitter, Manager, State, Webview};

pub(crate) const CHANGED: &str = "dsh-desktop:updates-channel-changed";

/// Pending UI requests; `changing` stays true until the last one settles.
/// The async lock orders persisted choices like the original `switchTail`.
#[derive(Default)]
pub(crate) struct ChannelRequests {
    pending: std::sync::Mutex<usize>,
    order: tokio::sync::Mutex<()>,
}

/// assertProductSender: the invoking top document of the primary window.
async fn sender(webview: &Webview, document_id: Option<&str>) -> Result<Document, String> {
    Document::bind(webview, document_id.unwrap_or_default()).await
}

/// The current selection, including whether a request from any window is pending.
pub(crate) fn state(app: &AppHandle) -> Value {
    let mut value = app.state::<StartupSettings>().channel_state();
    if let Some(requests) = app.try_state::<ChannelRequests>() {
        value["changing"] = (*requests.pending.lock().unwrap() > 0).into();
    }
    value
}

/// Push a channel state and the update presentation derived from it.
pub(crate) fn publish(app: &AppHandle, value: Value) -> Value {
    let _ = app.emit_to("main", CHANGED, &value);
    crate::update_feed::publish(app);
    value
}

#[tauri::command]
pub(crate) async fn shell_update_channel(
    webview: Webview,
    document_id: Option<String>,
) -> Result<Value, String> {
    sender(&webview, document_id.as_deref()).await?;
    Ok(state(webview.app_handle()))
}

#[tauri::command]
pub(crate) async fn shell_update_channel_set(
    webview: Webview,
    requests: State<'_, ChannelRequests>,
    document_id: Option<String>,
    channel: Value,
) -> Result<Value, String> {
    let document = sender(&webview, document_id.as_deref()).await?;
    let Some(channel) = channel.as_str().and_then(Channel::parse) else {
        return Err("desktop update: unsupported channel".into());
    };
    let app = webview.app_handle().clone();
    // Counted at admission, so installation is refused while this choice waits.
    let ticket = match admit(&app) {
        Ok(ticket) => ticket,
        Err(reason) => {
            eprintln!("desktop update: channel change failed: {reason}");
            let current = publish(&app, state(&app));
            return Ok(json!({"kind": "failed", "state": current, "reason": reason}));
        }
    };
    *requests.pending.lock().unwrap() += 1;
    publish(&app, state(&app));
    let orphaned = std::sync::atomic::AtomicBool::new(false);
    let outcome = {
        let _order = requests.order.lock().await;
        // The binding is kept through the queue: a document that navigated
        // away or closed while waiting cannot persist its choice.
        let owned = async {
            if document.confirm(&webview).await.is_err() {
                orphaned.store(true, std::sync::atomic::Ordering::Relaxed);
                return Err("apply");
            }
            persist(&app, channel).await
        };
        crate::update_feed::switch_channel(&app, ticket, owned).await
    };
    *requests.pending.lock().unwrap() -= 1;
    let current = state(&app);
    if orphaned.load(std::sync::atomic::Ordering::Relaxed) {
        publish(&app, current);
        return Err(REJECTED.into());
    }
    Ok(match outcome {
        Ok(kind) => {
            if kind == "applied" {
                crate::mandatory_policy::wake(&app);
            }
            json!({"kind": kind, "state": publish(&app, current)})
        }
        Err(reason) => {
            eprintln!("desktop update: channel change failed: {reason}");
            json!({"kind": "failed", "state": publish(&app, current), "reason": reason})
        }
    })
}

/// Admission in the update coordinator: refused during installation, after
/// quit approval, and where this platform has no update feed to switch.
fn admit(app: &AppHandle) -> Result<crate::update_feed::SwitchTicket, &'static str> {
    if crate::quit::approved(app) {
        return Err("apply");
    }
    crate::update_feed::admit_switch(app)
}

async fn persist(app: &AppHandle, channel: Channel) -> Result<&'static str, &'static str> {
    let settings = app.state::<StartupSettings>();
    if settings.channel_error().is_none()
        && settings
            .selected_channel()
            .is_some_and(|current| current.channel == channel.as_str())
    {
        return Ok("unchanged");
    }
    let owner = app.clone();
    let saved = tauri::async_runtime::spawn_blocking(move || {
        owner.state::<StartupSettings>().file.save_channel(channel)
    })
    .await
    .map_err(|_| "apply")?;
    if let Err(error) = saved {
        let reason = error.channel_save_failure();
        if reason == "uncertain" {
            settings.suspend(error);
            publish(app, state(app));
        }
        return Err(reason);
    }
    settings.reload_channel();
    if settings.channel_error().is_some() {
        return Err("apply");
    }
    Ok("applied")
}
