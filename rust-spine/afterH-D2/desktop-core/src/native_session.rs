//! Owner Session commands (fork, prompt, upload, cancel, queue, create,
//! model selection) and the Session host / plugin Remote unary gateways, as
//! plain async functions over the Host. A shell checks its caller (the Tauri
//! shell: a trusted WebView document) and passes `access`, its accessor for
//! the published Host generation; each function calls it where the Tauri
//! command did, so validation and availability errors keep their order.
//! Requests and replies are the JSON wire text of the IPC contract.
use crate::backend::{self, HostUse};
use ported_runtime::{session_fork, wire_records::port_types_bff8ad47a5fd::T_SessionForkRequest};
use serde_json::{json, Value};

pub fn failure(code: &str, message: &str, details: Value) -> String {
    json!({"code":code,"message":message,"details":details}).to_string()
}

pub async fn session_fork(
    access: impl FnOnce() -> Result<HostUse, String>,
    request: String,
) -> Result<String, String> {
    let request: T_SessionForkRequest = serde_json::from_str(&request).map_err(|error| {
        failure(
            "gateway/input-invalid",
            &error.to_string(),
            json!({"endpoint":"session/fork","field":"request"}),
        )
    })?;
    let host = access()?;
    // Keep the Host admitted through child publication and workspace attachment.
    host.spawn(move |host| async move {
        let store = host
            .session_store
            .as_ref()
            .map_err(|error| {
                failure(
                    "gateway/service-unavailable",
                    error,
                    json!({"endpoint":"session/fork"}),
                )
            })?
            .clone();
        let writers = host
            .live_sessions
            .as_ref()
            .ok_or_else(|| {
                failure(
                    "gateway/service-unavailable",
                    "Active Session storage is unavailable",
                    json!({"endpoint":"session/fork"}),
                )
            })?
            .clone();
        let workspace = host.workspace_file.as_ref().ok().cloned();
        let value = session_fork::fork_session(request, store, writers, workspace)
            .await
            .map_err(|error| failure(error.code, &error.message, error.details))?;
        Ok(json!({"ok":true,"value":value}).to_string())
    })
    .await
    .map_err(|error| failure("gateway/internal", &error.to_string(), json!({})))?
}

pub async fn session_prompt(
    access: impl FnOnce() -> Result<HostUse, String>,
    request: String,
) -> Result<String, String> {
    use ported_runtime::{
        live_agents::{OwnerPrompt, OwnerPromptPart},
        schedule_calendar::canonical_zone,
        session_inbox::InboxTarget,
        wire::WireText,
    };
    use serde::Deserialize;

    #[derive(Deserialize)]
    enum Mode {
        #[serde(rename = "queue")]
        Queue,
        #[serde(rename = "steer")]
        Steer,
    }
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Request {
        session_id: WireText,
        request_id: WireText,
        mode: Mode,
        client_time_zone: Option<String>,
        content: Vec<OwnerPromptPart>,
    }

    let host = access()?;
    host.spawn(move |host| async move {
        let error =
            |code, message: &str| failure(code, message, json!({"endpoint":"session/prompt"}));
        let request: Request = serde_json::from_str(&request)
            .map_err(|error_value| error("gateway/input-invalid", &error_value.to_string()))?;
        if request.session_id.0.is_empty() || request.request_id.0.is_empty() {
            return Err(error(
                "gateway/input-invalid",
                "Session and request identities are required",
            ));
        }
        let time_zone = request
            .client_time_zone
            .as_deref()
            .map(canonical_zone)
            .transpose()
            .map_err(|_| {
                failure(
                    "session/invalid-time-zone",
                    "clientTimeZone must be UTC or a valid IANA Area/Location name",
                    json!({"value":request.client_time_zone}),
                )
            })?
            .map(WireText::from);
        if !request.content.is_empty() && !request.content.iter().any(OwnerPromptPart::has_content)
        {
            return Err(error(
                "gateway/bad-request",
                "prompt content must include non-whitespace text or an attachment",
            ));
        }
        let store = host
            .session_store
            .as_ref()
            .map_err(|value| error("gateway/service-unavailable", value))?;
        let workspace = host
            .workspace_file
            .as_ref()
            .map_err(|value| error("gateway/service-unavailable", value))?;
        // The desktop's API-key route; on the plugin root other routes
        // (the account route) answer without it.
        let provider_lookup = host
            .deepseek_api_key
            .as_ref()
            .map(|provider| provider.as_ref())
            .map_err(|value| error("gateway/service-unavailable", value));
        let (header, _) = store
            .workspace_file_session(&request.session_id, false)
            .map_err(|value| error("gateway/internal", &value))?
            .ok_or_else(|| {
                failure(
                    "session/not-found",
                    "Session not found",
                    json!({"sessionId":request.session_id}),
                )
            })?;
        if header.origin.as_deref() == Some("subagent") {
            return Err(failure(
                "session/agent-busy",
                "Session is owned by subagent routing",
                json!({"reason":"use subagent delivery for this child session"}),
            ));
        }
        let target = match request.mode {
            Mode::Queue => InboxTarget::NextTurn,
            Mode::Steer => InboxTarget::NextStep,
        };
        let prompt = OwnerPrompt {
            request_id: &request.request_id,
            target,
            content: request.content,
            client_time_zone: time_zone.as_ref(),
        };
        let accepted = if let Some(spine) = host.spine_sessions.as_ref() {
            // The plugin root's agent loop runs the turn.
            let provider = provider_lookup.ok().flatten().map(|provider| provider.as_ref());
            let agent = spine
                .resolve(&header, provider.and_then(ported_runtime::desktop_sessions::default_selection))
                .await
                .map_err(|value| error("session/agent-busy", &value))?;
            spine.prompt(&agent, provider, workspace, host.attachments.as_ref().ok(), prompt).await
        } else {
            let provider = provider_lookup?.ok_or_else(|| {
                error(
                    "session/model-unavailable",
                    "DeepSeek API-key provider is unavailable",
                )
            })?;
            let agents = host
                .live_agents
                .as_ref()
                .map_err(|value| error("gateway/service-unavailable", value))?
                .as_ref()
                .ok_or_else(|| {
                    error(
                        "gateway/service-unavailable",
                        "Agent registry is unavailable",
                    )
                })?;
            let agent = agents
                .activate_owner_session(&header)
                .await
                .map_err(|value| error("session/agent-busy", &value))?;
            agent
                .accept_owner_prompt(
                    provider.clone(),
                    workspace.clone(),
                    host.attachments.as_ref().ok().cloned(),
                    prompt,
                )
                .await
        };
        accepted
            .map_err(|error| {
                let details = error
                    .reason
                    .map_or_else(|| json!({}), |reason| json!({"reason":reason}));
                failure(error.code, &error.message, details)
            })?;
        Ok(json!({"ok":true,"value":{"accepted":true}}).to_string())
    })
    .await
    .map_err(|error| failure("gateway/internal", &error.to_string(), json!({})))?
}

pub async fn session_file_upload(
    access: impl FnOnce() -> Result<HostUse, String>,
    session_id: String,
    request: String,
) -> Result<String, String> {
    use ported_runtime::{live_agents::EncodedUpload, wire::WireText};

    let host = access()?;
    host.spawn(move |host| async move {
        let unavailable =
            |message: &str| failure("gateway/service-unavailable", message, json!({}));
        let session_id: WireText = serde_json::from_str(&session_id).map_err(|error| {
            failure(
                "gateway/input-invalid",
                &error.to_string(),
                json!({"field":"agentId"}),
            )
        })?;
        let upload: EncodedUpload = serde_json::from_str(&request).map_err(|error| {
            failure(
                "gateway/input-invalid",
                &error.to_string(),
                json!({"field":"request"}),
            )
        })?;
        let owner = upload_agent(&host, &session_id).await?;
        let attachments = host
            .attachments
            .as_ref()
            .map_err(|error| unavailable(error))?;
        let value = match owner {
            UploadOwner::Live(agent) => agent.upload_owner_file(attachments, upload).await,
            UploadOwner::Spine(sessions, agent) => {
                match ported_runtime::desktop_sessions::DesktopSessions::admit_file(attachments, upload).await {
                    Ok(staged) => sessions.stage_upload(&agent, staged).await,
                    Err(error) => Err(error),
                }
            }
        }
        .map_err(|error| {
            let details = error
                .reason
                .map_or_else(|| json!({}), |reason| json!({"reason":reason}));
            failure(error.code, &error.message, details)
        })?;
        Ok(json!({"ok":true,"value":value}).to_string())
    })
    .await
    .map_err(|error| failure("gateway/internal", &error.to_string(), json!({})))?
}

/// The Agent an upload is staged for: the plugin root's (spine) or a
/// `LiveAgents` one when the root is not mounted.
pub enum UploadOwner {
    Live(std::sync::Arc<ported_runtime::live_agents::LiveAgent>),
    Spine(
        std::sync::Arc<ported_runtime::desktop_sessions::DesktopSessions>,
        std::sync::Arc<ported_runtime::plugins::agent_loop::Agent>,
    ),
}

pub async fn upload_agent(
    host: &backend::Host,
    session_id: &ported_runtime::wire::WireText,
) -> Result<UploadOwner, String> {
    let unavailable = |message: &str| failure("gateway/service-unavailable", message, json!({}));
    let store = host
        .session_store
        .as_ref()
        .map_err(|error| unavailable(error))?;
    let (header, _) = store
        .workspace_file_session(session_id, false)
        .map_err(|error| failure("gateway/internal", &error, json!({})))?
        .ok_or_else(|| {
            failure(
                "session/not-found",
                "Session not found",
                json!({"sessionId":session_id}),
            )
        })?;
    if header.origin.as_deref() == Some("subagent") {
        return Err(failure(
            "subagent/attachment-invalid",
            "subagent conversations do not accept file uploads",
            json!({"reason":"SUBAGENT_FILE_UNSUPPORTED"}),
        ));
    }
    if let Some(spine) = host.spine_sessions.as_ref() {
        let default = host
            .deepseek_api_key
            .as_ref()
            .ok()
            .and_then(Option::as_deref)
            .and_then(ported_runtime::desktop_sessions::default_selection);
        let agent = spine
            .resolve(&header, default)
            .await
            .map_err(|error| failure("session/agent-busy", &error, json!({"reason":error})))?;
        return Ok(UploadOwner::Spine(spine.clone(), agent));
    }
    let agents = host
        .live_agents
        .as_ref()
        .map_err(|error| unavailable(error))?
        .as_ref()
        .ok_or_else(|| unavailable("Agent registry is unavailable"))?;
    agents
        .activate_owner_session(&header)
        .await
        .map(UploadOwner::Live)
        .map_err(|error| failure("session/agent-busy", &error, json!({"reason":error})))
}

pub async fn session_cancel(
    access: impl FnOnce() -> Result<HostUse, String>,
    request: String,
) -> Result<String, String> {
    use ported_runtime::wire::WireText;
    #[derive(serde::Deserialize)]
    #[serde(rename_all = "camelCase", deny_unknown_fields)]
    struct CancelRequest {
        session_id: WireText,
    }

    let request: CancelRequest = serde_json::from_str(&request).map_err(|error| {
        failure(
            "gateway/input-invalid",
            &error.to_string(),
            json!({"endpoint":"session/cancel"}),
        )
    })?;
    let host = access()?;
    host.run(move |host| {
        let unavailable = |message: &str| failure("gateway/service-unavailable", message, json!({}));
        let not_found = || {
            failure(
                "session/not-found",
                "Session not found (not attached)",
                json!({"sessionId":request.session_id}),
            )
        };
        let store = host
            .session_store
            .as_ref()
            .map_err(|error| unavailable(error))?;
        let (header, _) = store
            .workspace_file_session(&request.session_id, false)
            .map_err(|error| failure("gateway/internal", &error, json!({})))?
            .ok_or_else(not_found)?;
        if header.origin.as_deref() == Some("subagent") {
            return Err(failure(
                "session/agent-busy",
                "Session is owned by subagent routing",
                json!({"reason":"use subagent delivery for this child session"}),
            ));
        }
        if let Some(spine) = host.spine_sessions.as_ref() {
            let cancelled = spine
                .cancel(&request.session_id)
                .map_err(|error| failure("gateway/internal", &error, json!({})))?;
            if !cancelled {
                return Err(not_found());
            }
            return Ok(json!({"ok":true,"value":{"accepted":true}}).to_string());
        }
        let agents = host
            .live_agents
            .as_ref()
            .map_err(|error| unavailable(error))?
            .as_ref()
            .ok_or_else(not_found)?;
        if !agents.cancel_owner(&request.session_id) {
            return Err(not_found());
        }
        Ok(json!({"ok":true,"value":{"accepted":true}}).to_string())
    })
    .await
    .map_err(|error| failure("gateway/internal", &error.to_string(), json!({})))?
}

pub async fn session_update_queue(
    access: impl FnOnce() -> Result<HostUse, String>,
    request: String,
) -> Result<String, String> {
    use ported_runtime::{live_agents::QueueAction, wire::WireText};

    #[derive(serde::Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Request {
        session_id: WireText,
        item_id: WireText,
        action: QueueAction,
    }

    let request: Request = serde_json::from_str(&request).map_err(|error| {
        failure(
            "gateway/input-invalid",
            &error.to_string(),
            json!({"endpoint":"session/updateQueue"}),
        )
    })?;
    request.action.validate().map_err(|error| {
        failure(
            error.code,
            &error.message,
            error
                .reason
                .map_or_else(|| json!({}), |reason| json!({"reason":reason})),
        )
    })?;
    let host = access()?;
    host.spawn(move |host| async move {
        let unavailable =
            |message: &str| failure("gateway/service-unavailable", message, json!({}));
        let not_found = || {
            failure(
                "session/queue-item-not-found",
                "queued item is no longer pending",
                json!({"itemId":request.item_id}),
            )
        };
        let store = host
            .session_store
            .as_ref()
            .map_err(|error| unavailable(error))?;
        let (header, _) = store
            .workspace_file_session(&request.session_id, false)
            .map_err(|error| failure("gateway/internal", &error, json!({})))?
            .ok_or_else(not_found)?;
        if header.origin.as_deref() == Some("subagent") {
            return Err(failure(
                "session/agent-busy",
                "Session is owned by subagent routing",
                json!({"reason":"use subagent delivery for this child session"}),
            ));
        }
        let updated = if let Some(spine) = host.spine_sessions.as_ref() {
            // The plugin root's agent loop owns the Session's inbox.
            let agent = spine
                .resolve(&header, None)
                .await
                .map_err(|error| failure("session/agent-busy", &error, json!({"reason":error})))?;
            spine.update_queue(&agent, &request.item_id, request.action).await
        } else {
            let agents = host
                .live_agents
                .as_ref()
                .map_err(|error| unavailable(error))?
                .as_ref()
                .ok_or_else(|| unavailable("Agent registry is unavailable"))?;
            let agent = agents
                .activate_owner_session(&header)
                .await
                .map_err(|error| failure("session/agent-busy", &error, json!({"reason":error})))?;
            agent.update_queue(&request.item_id, request.action).await
        };
        updated
            .map_err(|error| {
                let details = match error.code {
                    "session/queue-item-not-found" | "session/steer-unavailable" => {
                        json!({"itemId":request.item_id})
                    }
                    _ => error
                        .reason
                        .map_or_else(|| json!({}), |reason| json!({"reason":reason})),
                };
                failure(error.code, &error.message, details)
            })?;
        Ok(json!({"ok":true,"value":{"accepted":true}}).to_string())
    })
    .await
    .map_err(|error| failure("gateway/internal", &error.to_string(), json!({})))?
}

fn owner_success(value: impl serde::Serialize) -> Result<String, String> {
    #[derive(serde::Serialize)]
    struct Envelope<V> {
        ok: bool,
        value: V,
    }
    serde_json::to_string(&Envelope { ok: true, value })
        .map_err(|error| failure("gateway/internal", &error.to_string(), json!({})))
}

pub async fn session_create(
    access: impl FnOnce() -> Result<HostUse, String>,
    request: String,
) -> Result<String, String> {
    use ported_runtime::wire_records::port_types_bff8ad47a5fd::T_SessionCreateRequest;
    let request: T_SessionCreateRequest = serde_json::from_str(&request).map_err(|error| {
        failure(
            "gateway/input-invalid",
            &error.to_string(),
            json!({"endpoint":"session/create"}),
        )
    })?;
    let session_id = match &request.f_sessionId {
        ported_runtime::wire::MaybeMissing::Present(id) => Some(id.value().clone()),
        ported_runtime::wire::MaybeMissing::Missing => None,
    };
    let workspace_id = match &request.f_workspaceId {
        ported_runtime::wire::MaybeMissing::Present(id) => Some(id.value().clone()),
        ported_runtime::wire::MaybeMissing::Missing => None,
    };
    let host = access()?;
    host.spawn(move |host| async move {
        let unavailable =
            |message: &str| failure("gateway/service-unavailable", message, json!({}));
        let store = host
            .session_store
            .as_ref()
            .map_err(|error| unavailable(error))?;
        let created = if let Some(spine) = host.spine_sessions.as_ref() {
            let default = host
                .deepseek_api_key
                .as_ref()
                .ok()
                .and_then(Option::as_deref)
                .and_then(ported_runtime::desktop_sessions::default_selection);
            let _ = &store;
            spine.create(host.workspace_file.as_ref().ok(), request, default).await
        } else {
            let agents = host
                .live_agents
                .as_ref()
                .map_err(|error| unavailable(error))?
                .as_ref()
                .ok_or_else(|| unavailable("Agent registry is unavailable"))?;
            agents
                .create_owner_session(store.as_ref(), host.workspace_file.as_ref().ok(), request)
                .await
        };
        let value = created
            .map_err(|error| {
                let details = match error.code {
                    "workspace/not-found" => json!({"workspaceId":workspace_id}),
                    "session/workspace-attach-failed" => {
                        json!({"workspaceId":workspace_id,"sessionId":error.reason})
                    }
                    "session/conflict" | "agent-preset/conflict" => json!({"sessionId":session_id}),
                    _ => json!({}),
                };
                failure(error.code, &error.message, details)
            })?;
        owner_success(value)
    })
    .await
    .map_err(|error| failure("gateway/internal", &error.to_string(), json!({})))?
}

pub async fn session_model_catalog(
    access: impl FnOnce() -> Result<HostUse, String>,
) -> Result<String, String> {
    let host = access()?;
    host.run(|host| {
        let provider = owner_provider(host)?;
        let value = provider.owner_model_catalog().ok_or_else(|| {
            failure(
                "gateway/service-unavailable",
                "Agent default model settings are unavailable",
                json!({}),
            )
        })?;
        owner_success(value)
    })
    .await
    .map_err(|error| failure("gateway/internal", &error.to_string(), json!({})))?
}

fn owner_provider(
    host: &backend::Host,
) -> Result<&ported_runtime::deepseek_messages::DeepSeekApiKeyProvider, String> {
    let unavailable = |message: &str| failure("gateway/service-unavailable", message, json!({}));
    host.deepseek_api_key
        .as_ref()
        .map_err(|error| unavailable(error))?
        .as_deref()
        .ok_or_else(|| unavailable("DeepSeek API-key provider is unavailable"))
}

pub async fn session_select_model(
    access: impl FnOnce() -> Result<HostUse, String>,
    request: String,
) -> Result<String, String> {
    use ported_runtime::wire_records::port_types_bff8ad47a5fd::{
        T_ModelSelection, T_SessionSelectModelRequest, T_SessionSelectModelValue,
    };
    let request: T_SessionSelectModelRequest = serde_json::from_str(&request).map_err(|error| {
        failure(
            "gateway/input-invalid",
            &error.to_string(),
            json!({"endpoint":"session/selectModel"}),
        )
    })?;
    let host = access()?;
    host.spawn(move |host| async move {
        let unavailable =
            |message: &str| failure("gateway/service-unavailable", message, json!({}));
        let store = host
            .session_store
            .as_ref()
            .map_err(|error| unavailable(error))?;
        let id = request.f_sessionId.value();
        let (header, _) = store
            .workspace_file_session(id, false)
            .map_err(|error| failure("gateway/internal", &error, json!({})))?
            .ok_or_else(|| {
                failure(
                    "session/not-found",
                    "Session not found",
                    json!({"sessionId":id}),
                )
            })?;
        if header.origin.as_deref() == Some("subagent") {
            return Err(failure(
                "session/agent-busy",
                "Session is owned by subagent routing",
                json!({"reason":"use subagent delivery for this child session"}),
            ));
        }
        let selected = T_ModelSelection {
            f_provider: request.f_provider,
            f_model: request.f_model,
            f_reasoningEffort: request.f_reasoningEffort,
        };
        let recorded = if let Some(spine) = host.spine_sessions.as_ref() {
            let provider = host.deepseek_api_key.as_ref().ok().and_then(Option::as_deref);
            let agent = spine
                .resolve(&header, provider.and_then(ported_runtime::desktop_sessions::default_selection))
                .await
                .map_err(|error| failure("session/agent-busy", &error, json!({"reason":error})))?;
            spine.select_model(&agent, provider, &selected).await
        } else {
            let provider = owner_provider(&host)?;
            let agents = host
                .live_agents
                .as_ref()
                .map_err(|error| unavailable(error))?
                .as_ref()
                .ok_or_else(|| unavailable("Agent registry is unavailable"))?;
            let agent = agents
                .activate_owner_session(&header)
                .await
                .map_err(|error| failure("session/agent-busy", &error, json!({"reason":error})))?;
            agent.select_owner_model(provider, &selected).await
        };
        recorded
            .map_err(|error| {
                let details = if error.code == "session/model-unavailable" {
                    json!({"provider":selected.f_provider,"model":selected.f_model})
                } else {
                    error
                        .reason
                        .map_or_else(|| json!({}), |reason| json!({"reason":reason}))
                };
                failure(error.code, &error.message, details)
            })?;
        owner_success(T_SessionSelectModelValue {
            f_selected: selected,
        })
    })
    .await
    .map_err(|error| failure("gateway/internal", &error.to_string(), json!({})))?
}

/// Unary `session/*` endpoints served by the native Session host
/// (`ported_runtime::plugins::session_host`). The packet is `{ok:true,value}`
/// JSON; a failure is Remote failure JSON. `requestId` names the call for
/// [`session_host_cancel`] (the renderer's `AbortSignal`).
pub async fn session_host_request(
    access: impl FnOnce() -> Result<HostUse, String>,
    endpoint: String,
    request: String,
    request_id: Option<String>,
) -> Result<String, String> {
    let host = access()?;
    // The reads and commands touch the live writers and the Agent registry:
    // they run on the host thread, keeping the Host admitted until they settle.
    host.spawn(move |host| async move {
        // A profile without the Session controller exports none of its methods.
        let Some(session_host) = host.session_host.clone() else {
            return Err(failure(
                "gateway/invocation-unavailable",
                &format!("typert gateway: {endpoint}: no active Remote method exports this endpoint"),
                json!({"endpoint": endpoint}),
            ));
        };
        let cancel = request_id.as_deref().map(|id| session_host.cancellations.begin(id)).unwrap_or_default();
        let result = session_host.call_with(&endpoint, &request, cancel.clone()).await;
        if let Some(id) = &request_id {
            session_host.cancellations.end_entry(id, &cancel);
        }
        result
    })
    .await
    .map_err(|error| failure("gateway/internal", &error.to_string(), json!({})))?
}

/// Unary Remote methods only a plugin of the desktop root serves (e.g.
/// `agentTeams/setEnabled`), dispatched through
/// `ported_runtime::plugin_host::gateway`. `request` is the wire `args`
/// object; the packet is `{ok:true,value}` JSON, a failure Remote failure JSON.
pub async fn plugin_remote_request(
    access: impl FnOnce() -> Result<HostUse, String>,
    endpoint: String,
    request: String,
) -> Result<String, String> {
    let host = access()?;
    host.spawn(move |host| async move {
        let root = match &*host.plugin_root {
            Ok(root) if ported_runtime::plugin_host::gateway::serves(&endpoint) => root.clone(),
            _ => {
                return Err(failure(
                    "gateway/invocation-unavailable",
                    &format!("typert gateway: {endpoint}: no active Remote method exports this endpoint"),
                    json!({"endpoint": endpoint}),
                ))
            }
        };
        let args: Value = serde_json::from_str(&request).map_err(|error| failure("gateway/protocol", &error.to_string(), json!({})))?;
        match ported_runtime::plugin_host::gateway::call(root.context(), &endpoint, &args).await {
            Ok(value) => Ok(ported_runtime::plugin_host::gateway::success_packet(value).to_string()),
            Err(error) => Err(failure(&error.code, &error.message, error.details)),
        }
    })
    .await
    .map_err(|error| failure("gateway/internal", &error.to_string(), json!({})))?
}

/// Cancel one in-flight [`session_host_request`] by its `requestId`.
/// `access` is called again a minute later (see below), so it is `Fn`.
pub async fn session_host_cancel(
    access: impl Fn() -> Result<HostUse, String> + Send + 'static,
    request_id: String,
) -> Result<(), String> {
    let host = access()?;
    // The registry is Session host state: cancel and clean up on the host thread.
    let id = request_id.clone();
    let marked = host
        .run(move |host| {
            host.session_host
                .as_ref()
                .map(|session_host| session_host.cancellations.cancel_entry(&id))
        })
        .await
        .map_err(|error| error.to_string())?;
    let runtime = host.runtime().clone();
    // The admission is not held across the wait: teardown never waits on it.
    drop(host);
    if let Some(marked) = marked {
        // A cancel for a request that already settled (or never began) leaves
        // its entry behind: drop that entry, and only that one, a minute later,
        // if the same Host still runs.
        runtime.spawn(async move {
            tokio::time::sleep(std::time::Duration::from_secs(60)).await;
            let Ok(host) = access() else { return };
            let _ = host
                .run(move |host| {
                    if let Some(session_host) = host.session_host.as_ref() {
                        session_host.cancellations.end_entry(&request_id, &marked);
                    }
                })
                .await;
        });
    }
    Ok(())
}

#[cfg(test)]
#[path = "native_session_tests.rs"]
mod tests;
