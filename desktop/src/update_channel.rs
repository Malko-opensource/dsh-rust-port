//! Update channel selection from the product document (original main.ts
//! `updatesChannelGet`, `updatesChannelSet` and `updatesChannelChanged`).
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

fn sender(webview: &Webview) -> Result<(), String> {
    if crate::shell_window::primary_document(webview) {
        Ok(())
    } else {
        Err("dsh desktop: rejected IPC from an unowned renderer".into())
    }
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
pub(crate) fn shell_update_channel(webview: Webview) -> Result<Value, String> {
    sender(&webview)?;
    Ok(state(webview.app_handle()))
}

#[tauri::command]
pub(crate) async fn shell_update_channel_set(
    webview: Webview,
    requests: State<'_, ChannelRequests>,
    channel: Value,
) -> Result<Value, String> {
    sender(&webview)?;
    let Some(channel) = channel.as_str().and_then(Channel::parse) else {
        return Err("desktop update: unsupported channel".into());
    };
    let app = webview.app_handle().clone();
    *requests.pending.lock().unwrap() += 1;
    publish(&app, state(&app));
    let outcome = {
        let _order = requests.order.lock().await;
        switch(&app, channel).await
    };
    *requests.pending.lock().unwrap() -= 1;
    let current = state(&app);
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

async fn switch(app: &AppHandle, channel: Channel) -> Result<&'static str, &'static str> {
    // switchChannel rejects while an installation is in progress.
    #[cfg(windows)]
    let installing = crate::update_feed::is_installing(app);
    #[cfg(not(windows))]
    let installing = false;
    if crate::quit::approved(app) || installing {
        return Err("apply");
    }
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
    crate::update_feed::wake_for_policy(app);
    Ok("applied")
}
