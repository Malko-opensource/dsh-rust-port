//! Carrier entry points: one unary dispatcher for the desktop's Tauri command
//! and the Host stream routes. Every method keeps the original's Remote
//! endpoint name (`session/<method>`).
use super::{
    error::{Detail, HostError},
    request::{self, FollowRequest, PageRequest},
    SessionHost,
};
use crate::{
    host_stream::{FrameSource, StreamRoute},
    wire::WireMap,
};
use serde_json::value::RawValue;
use std::sync::Arc;

/// Unary endpoints served by [`SessionHost::call`].
pub const UNARY: &[&str] = &["session/list", "session/page", "session/events", "session/projections", "session/rename", "session/attachment", "session/search"];

/// Stream endpoints served by [`follow_route`].
pub const FOLLOW: &str = "session/follow";
pub const CONTROL: &str = "session/control";
pub const OBSERVE_PROJECTIONS: &str = "session/observeProjections";

fn arguments_invalid(endpoint: &'static str, message: &str) -> String {
    HostError::new(
        "gateway/arguments-invalid",
        format!("typert gateway: {endpoint}: {message}"),
    )
    .with("endpoint", Detail::Fixed(endpoint))
    .into_ipc()
}

/// A zero-parameter method: any argument is refused.
fn no_arguments(endpoint: &'static str, args: &WireMap<Box<RawValue>>) -> Result<(), String> {
    let unexpected = args
        .entries()
        .into_iter()
        .map(|(key, _)| serde_json::to_string(key))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| HostError::internal(error.to_string()).into_ipc())?;
    if unexpected.is_empty() {
        return Ok(());
    }
    Err(arguments_invalid(
        endpoint,
        &format!("args fields do not match the descriptor: unexpected {}", unexpected.join(", ")),
    ))
}

/// The single `request` argument of a one-parameter method, or the descriptor failure.
fn single_request<'a>(
    endpoint: &'static str,
    args: &'a WireMap<Box<RawValue>>,
) -> Result<&'a RawValue, String> {
    const REQUEST: &[u16] = &[114, 101, 113, 117, 101, 115, 116];
    let unexpected = args
        .entries()
        .into_iter()
        .filter(|(key, _)| key.0.as_slice() != REQUEST)
        .map(|(key, _)| serde_json::to_string(key))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| HostError::internal(error.to_string()).into_ipc())?;
    if !unexpected.is_empty() {
        return Err(arguments_invalid(
            endpoint,
            &format!("args fields do not match the descriptor: unexpected {}", unexpected.join(", ")),
        ));
    }
    args.get(REQUEST)
        .map(Box::as_ref)
        .ok_or_else(|| arguments_invalid(endpoint, "args fields do not match the descriptor: missing \"request\""))
}

#[derive(serde::Serialize)]
struct Success<T> {
    ok: bool,
    value: T,
}

fn success(value: impl serde::Serialize) -> Result<String, HostError> {
    serde_json::to_string(&Success { ok: true, value }).map_err(|e| HostError::internal(e.to_string()))
}

impl SessionHost {
    /// Serve one unary method; `Ok` is the `{ok: true, value}` packet, `Err` the IPC failure.
    pub async fn call(&self, endpoint: &str, request: &str) -> Result<String, String> {
        self.call_with(endpoint, request, super::search::Cancel::default()).await
    }

    /// [`Self::call`] with the caller's cancellation (`session/search` honours it).
    pub async fn call_with(&self, endpoint: &str, request: &str, cancel: super::search::Cancel) -> Result<String, String> {
        match endpoint {
            "session/attachment" => self.attachment_call(request).await,
            "session/rename" => {
                let request = request::decode::<super::commands::RenameRequest>("session/rename", request)
                    .map_err(HostError::into_ipc)?;
                self.rename(&request)
                    .await
                    .and_then(|value| success(RawValue::from_string(value).map_err(|e| HostError::internal(e.to_string()))?))
                    .map_err(HostError::into_ipc)
            }
            // Live registry and host facts are read on this (host) thread;
            // only the cold store and engine I/O leaves it, with owned data
            // (thread policy layer A).
            _ => self.call_on_host(endpoint, request, &cancel).await,
        }
    }

    async fn call_on_host(&self, endpoint: &str, request: &str, cancel: &super::search::Cancel) -> Result<String, String> {
        let result = match endpoint {
            "session/list" => {
                // `SessionListRequest` is a reserved object; its fields are ignored.
                match request::decode::<serde_json::Map<String, serde_json::Value>>("session/list", request) {
                    Ok(_) => self.list_on_host().await.and_then(success),
                    Err(error) => Err(error),
                }
            }
            "session/page" | "session/events" => {
                let name = if endpoint == "session/page" { "session/page" } else { "session/events" };
                match request::decode::<PageRequest>(name, request) {
                    Ok(request) => self.page_on_host(&request).await.and_then(|page| {
                        let page = RawValue::from_string(page).map_err(|e| HostError::internal(e.to_string()))?;
                        success(page)
                    }),
                    Err(error) => Err(error),
                }
            }
            "session/projections" => {
                match request::decode::<super::projections::ProjectionsRequest>("session/projections", request) {
                    Ok(request) => self.projections_on_host(&request).await.and_then(|value| {
                        let value = RawValue::from_string(value).map_err(|e| HostError::internal(e.to_string()))?;
                        success(value)
                    }),
                    Err(error) => Err(error),
                }
            }
            "session/search" => match request::decode::<super::search::SearchWire>("session/search", request) {
                Ok(request) => self.search_on_host(&request.query, cancel).await.and_then(success),
                Err(error) => Err(error),
            },
            _ => Err(HostError::new(
                "gateway/invocation-unavailable",
                format!("typert gateway: {endpoint}: no active Remote method exports this endpoint"),
            )),
        };
        result.map_err(HostError::into_ipc)
    }

    async fn attachment_call(&self, request: &str) -> Result<String, String> {
        let request: super::commands::AttachmentRequest =
            request::decode("session/attachment", request).map_err(HostError::into_ipc)?;
        // Only the attachment store (a path) and the owned request cross.
        let store = self.attachments.clone();
        let value = crate::offthread::blocking(move || super::commands::read_attachment(store.as_ref(), &request)).await?;
        let value = RawValue::from_string(value).map_err(|e| HostError::internal(e.to_string()).into_ipc())?;
        success(value).map_err(HostError::into_ipc)
    }
}

/// `session/follow` on the Host stream.
pub fn follow_route(host: SessionHost) -> StreamRoute {
    Arc::new(move |args| {
        let raw = single_request(FOLLOW, args)?;
        let request: FollowRequest = serde_json::from_str(raw.get())
            .map_err(|error| arguments_invalid(FOLLOW, &error.to_string()))?;
        let follower = host.follow(&request).map_err(HostError::into_ipc)?;
        Ok(Box::new(follower) as Box<dyn FrameSource>)
    })
}

/// `session/observeProjections`: `{request: {sessionId}}`.
pub fn observe_projections_route(host: SessionHost) -> StreamRoute {
    Arc::new(move |args| {
        let raw = single_request(OBSERVE_PROJECTIONS, args)?;
        let request: super::projections::ProjectionsRequest = serde_json::from_str(raw.get())
            .map_err(|error| arguments_invalid(OBSERVE_PROJECTIONS, &error.to_string()))?;
        let stream = host.observe_projections(&request.session_id).map_err(HostError::into_ipc)?;
        Ok(Box::new(stream) as Box<dyn FrameSource>)
    })
}

/// `session/control`: a zero-parameter stream; any argument is refused.
pub fn control_route(host: SessionHost) -> StreamRoute {
    Arc::new(move |args| {
        no_arguments(CONTROL, args)?;
        let control = host.control().map_err(HostError::into_ipc)?;
        Ok(Box::new(control) as Box<dyn FrameSource>)
    })
}

/// `remoteAccess/follow` (`@deepseek-ai/dsh-api-remote-access` `follow`).
/// The desktop's only caller is the Host owner, so the stream is the owner
/// baseline followed by silence until the Host unloads.
pub const REMOTE_ACCESS_FOLLOW: &str = "remoteAccess/follow";

struct OwnerAccess {
    baseline: bool,
    lifetime: Option<Arc<crate::session_events::Subscription>>,
}

impl FrameSource for OwnerAccess {
    fn next(&mut self) -> crate::plugin_host::BoxFuture<'_, Option<Result<String, String>>> {
        Box::pin(async move {
            if std::mem::take(&mut self.baseline) {
                return Some(Ok(r#"{"type":"baseline","owner":true}"#.to_owned()));
            }
            match self.lifetime.clone() {
                // Drain session signals until the hub closes with the Host.
                Some(lifetime) => while lifetime.next().await.is_some() {},
                None => std::future::pending::<()>().await,
            }
            None
        })
    }
}

impl Drop for OwnerAccess {
    fn drop(&mut self) {
        if let Some(lifetime) = &self.lifetime {
            lifetime.close();
        }
    }
}

pub fn remote_access_route(signals: Option<Arc<crate::session_events::SessionSignals>>) -> StreamRoute {
    Arc::new(move |args| {
        no_arguments(REMOTE_ACCESS_FOLLOW, args)?;
        Ok(Box::new(OwnerAccess {
            baseline: true,
            lifetime: signals.as_ref().map(|signals| signals.subscribe()),
        }) as Box<dyn FrameSource>)
    })
}
