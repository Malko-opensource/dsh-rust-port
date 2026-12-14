//! The `terminal` Remote namespace on the wire (the typert descriptor of `TerminalController`, contract
//! app/src/gateway/remotes/owners/dsh-api-terminal-controller.js): args objects keyed by wire name, JSON results,
//! stream items and the attach uplink. Desktop wiring calls [`TerminalRoutes::request`] for direct endpoints and
//! [`TerminalRoutes::open`] for streams.
//!
//! | endpoint | kind | args |
//! |---|---|---|
//! | `terminal/environment` | direct | `{agentId}` |
//! | `terminal/shells` | direct | `{agentId}` |
//! | `terminal/list` | direct | `{sessionId}` |
//! | `terminal/create` | direct | `{agentId, request: {id, shellPath?, cols, rows}}` |
//! | `terminal/rename` | direct | `{agentId, id, title}` |
//! | `terminal/close` | direct | `{agentId, id}` |
//! | `terminal/attach` | stream + uplink | `{agentId, id}`; uplink `write{sequence,data,typed?}` / `resize{sequence,cols,rows}` |
//! | `terminal/retain` | stream | `{sessionId, id}`; items `{type:"retained"}` |
//! | `terminal/watch` | stream | `{sessionId}`; items `WebTerminalInfo[]` |
//!
//! `agentId` is resolved by the caller's resolver into the Session owner (its failure, e.g. `session/not-found`, is
//! returned as given). A failure that is not a Remote error is `gateway/internal` with the error's message.
use super::controller::{RosterWatch, TerminalController, TerminalOwner};
use super::retention::Hold;
use super::terminal::{Attachment, TerminalFailure};
use super::types::{TerminalCreateRequest, TerminalInput};
use crate::plugin_host::registries::Signal;
use crate::plugin_host::remote_error::RemoteError;
use serde_json::{json, Map, Value};
use std::sync::Arc;
use tokio::sync::mpsc;

/// Resolves `agentId` to the Session owner the way the Gateway resolves an Agent parameter.
pub type Resolve = Arc<dyn Fn(&str) -> Result<Arc<dyn TerminalOwner>, RemoteError> + Send + Sync>;

pub const DIRECT_ENDPOINTS: [&str; 6] = [
    "terminal/environment",
    "terminal/shells",
    "terminal/list",
    "terminal/create",
    "terminal/rename",
    "terminal/close",
];
pub const STREAM_ENDPOINTS: [&str; 3] = ["terminal/attach", "terminal/retain", "terminal/watch"];

/// `rpcFailure`: Remote errors keep their code; anything else is `gateway/internal`.
pub fn remote_error(failure: TerminalFailure) -> RemoteError {
    match failure {
        TerminalFailure::Remote(failure) => {
            RemoteError::new(failure.code(), failure.message(), failure.details())
        }
        other => RemoteError::new("gateway/internal", other.message(), json!({})),
    }
}

fn arguments_invalid(endpoint: &str, message: String) -> RemoteError {
    RemoteError::new("gateway/arguments-invalid", message, json!({ "endpoint": endpoint }))
}

fn input_invalid(endpoint: &str, field: &str) -> RemoteError {
    RemoteError::new(
        "gateway/input-invalid",
        format!("wire field {} failed boundary validation", serde_json::to_string(field).unwrap()),
        json!({ "endpoint": endpoint, "field": field }),
    )
}

/// `assertArgsShape`: exactly the descriptor's wire fields.
fn args<'a>(endpoint: &str, value: &'a Value, expected: &[&str]) -> Result<&'a Map<String, Value>, RemoteError> {
    let Some(object) = value.as_object() else {
        return Err(arguments_invalid(endpoint, "args must be a plain object".into()));
    };
    let missing: Vec<String> = expected
        .iter()
        .filter(|key| !object.contains_key(**key))
        .map(|key| serde_json::to_string(key).unwrap())
        .collect();
    let extra: Vec<String> = object
        .keys()
        .filter(|key| !expected.contains(&key.as_str()))
        .map(|key| serde_json::to_string(key).unwrap())
        .collect();
    if missing.is_empty() && extra.is_empty() {
        return Ok(object);
    }
    let mut clauses = Vec::new();
    if !missing.is_empty() {
        clauses.push(format!("missing {}", missing.join(", ")));
    }
    if !extra.is_empty() {
        clauses.push(format!("unexpected {}", extra.join(", ")));
    }
    Err(arguments_invalid(
        endpoint,
        format!("args fields do not match the descriptor: {}", clauses.join("; ")),
    ))
}

fn string(endpoint: &str, object: &Map<String, Value>, field: &str) -> Result<String, RemoteError> {
    object
        .get(field)
        .and_then(Value::as_str)
        .map(str::to_string)
        .ok_or_else(|| input_invalid(endpoint, field))
}

fn number(value: Option<&Value>) -> Option<f64> {
    value.and_then(Value::as_f64)
}

/// `TerminalCreateRequest` (`{id, shellPath?, cols, rows}`).
pub fn create_request(value: &Value) -> Option<TerminalCreateRequest> {
    let object = value.as_object()?;
    // `z.strictObject`: unknown keys fail boundary validation.
    if object.keys().any(|key| !matches!(key.as_str(), "id" | "shellPath" | "cols" | "rows")) {
        return None;
    }
    let shell_path = match object.get("shellPath") {
        None => None,
        Some(Value::String(path)) => Some(path.clone()),
        Some(_) => return None,
    };
    Some(TerminalCreateRequest {
        shell_path,
        id: object.get("id")?.as_str()?.to_string(),
        cols: number(object.get("cols"))?,
        rows: number(object.get("rows"))?,
    })
}

/// One decoded uplink item (`TerminalInput`).
pub fn terminal_input(value: &Value) -> Option<TerminalInput> {
    let object = value.as_object()?;
    let sequence = number(object.get("sequence"))?;
    match object.get("type")?.as_str()? {
        "write" => Some(TerminalInput::Write {
            sequence,
            data: object.get("data")?.as_str()?.to_string(),
            typed: match object.get("typed") {
                None => None,
                Some(Value::Bool(typed)) => Some(*typed),
                Some(_) => return None,
            },
        }),
        "resize" => Some(TerminalInput::Resize {
            sequence,
            cols: number(object.get("cols"))?,
            rows: number(object.get("rows"))?,
        }),
        _ => None,
    }
}

/// The terminal namespace's route table.
#[derive(Clone)]
pub struct TerminalRoutes {
    pub controller: Arc<TerminalController>,
    pub resolve: Resolve,
}

/// An open stream.
pub enum TerminalStream {
    Attach {
        attachment: Attachment,
        uplink: Option<mpsc::Sender<TerminalInput>>,
    },
    Retain {
        hold: Hold,
    },
    Watch {
        roster: RosterWatch,
    },
}

/// The attach uplink: decodes JSON items; a codec failure fails the whole stream (`gateway/input-invalid`).
#[derive(Clone)]
pub struct Uplink {
    sender: mpsc::Sender<TerminalInput>,
}

impl Uplink {
    /// Deliver one item; `Err` when it does not decode (the caller fails the stream) or the attachment ended.
    pub async fn send(&self, item: &Value) -> Result<(), RemoteError> {
        let Some(input) = terminal_input(item) else {
            return Err(input_invalid("terminal/attach", "uplink"));
        };
        self.sender
            .send(input)
            .await
            .map_err(|_| RemoteError::new("gateway/cancelled", "Terminal attachment ended", json!({})))
    }
}

impl TerminalStream {
    /// The uplink of an attach stream; dropping every clone ends the input (the uplink's `return()`).
    pub fn uplink(&mut self) -> Option<Uplink> {
        match self {
            TerminalStream::Attach { uplink, .. } => uplink.take().map(|sender| Uplink { sender }),
            _ => None,
        }
    }

    /// The next item as JSON; `None` ends the stream; `Some(Err)` fails it.
    pub async fn next(&mut self) -> Option<Result<Value, RemoteError>> {
        match self {
            TerminalStream::Attach { attachment, .. } => attachment.next().await.map(|frame| {
                frame
                    .map(|frame| serde_json::to_value(frame).unwrap())
                    .map_err(|message| RemoteError::new("gateway/internal", message, json!({})))
            }),
            TerminalStream::Retain { hold } => hold.next().await.map(|item| {
                item.map(|()| json!({ "type": "retained" }))
                    .map_err(|error| remote_error(error.into()))
            }),
            TerminalStream::Watch { roster } => roster
                .next()
                .await
                .map(|set| Ok(serde_json::to_value(set).unwrap())),
        }
    }
}

impl TerminalRoutes {
    fn owner(&self, endpoint: &str, object: &Map<String, Value>) -> Result<Arc<dyn TerminalOwner>, RemoteError> {
        let agent_id = string(endpoint, object, "agentId")?;
        (self.resolve)(&agent_id)
    }

    /// Invoke a direct endpoint with its args object.
    pub async fn request(&self, endpoint: &str, value: &Value, signal: Signal) -> Result<Value, RemoteError> {
        let controller = &self.controller;
        match endpoint {
            "terminal/environment" => {
                let object = args(endpoint, value, &["agentId"])?;
                let owner = self.owner(endpoint, object)?;
                let environment = controller.environment(owner.as_ref(), &signal).map_err(remote_error)?;
                Ok(serde_json::to_value(environment).unwrap())
            }
            "terminal/shells" => {
                let object = args(endpoint, value, &["agentId"])?;
                let owner = self.owner(endpoint, object)?;
                let shells = controller.shells(owner.as_ref(), &signal).await.map_err(remote_error)?;
                Ok(serde_json::to_value(shells).unwrap())
            }
            "terminal/list" => {
                let object = args(endpoint, value, &["sessionId"])?;
                let session_id = string(endpoint, object, "sessionId")?;
                Ok(serde_json::to_value(controller.list(&session_id)).unwrap())
            }
            "terminal/create" => {
                let object = args(endpoint, value, &["agentId", "request"])?;
                let request = create_request(&object["request"]).ok_or_else(|| input_invalid(endpoint, "request"))?;
                let owner = self.owner(endpoint, object)?;
                let info = controller.create(&owner, request, signal).await.map_err(remote_error)?;
                Ok(serde_json::to_value(info).unwrap())
            }
            "terminal/rename" => {
                let object = args(endpoint, value, &["agentId", "id", "title"])?;
                let id = string(endpoint, object, "id")?;
                let title = string(endpoint, object, "title")?;
                let owner = self.owner(endpoint, object)?;
                controller.rename(owner.as_ref(), &id, &title).map_err(remote_error)?;
                Ok(Value::Null)
            }
            "terminal/close" => {
                let object = args(endpoint, value, &["agentId", "id"])?;
                let id = string(endpoint, object, "id")?;
                let owner = self.owner(endpoint, object)?;
                controller.close(&owner, &id).await.map_err(remote_error)?;
                Ok(Value::Null)
            }
            _ => Err(RemoteError::new(
                "gateway/method-unavailable",
                format!("Remote method {endpoint} is unavailable"),
                json!({ "endpoint": endpoint }),
            )),
        }
    }

    /// Open a stream endpoint. `input_window` is the carrier's `RemoteUplinkWindow` for `terminal/attach`.
    pub async fn open(
        &self,
        endpoint: &str,
        value: &Value,
        signal: Signal,
        input_window: Option<Value>,
    ) -> Result<TerminalStream, RemoteError> {
        let controller = &self.controller;
        match endpoint {
            "terminal/attach" => {
                let object = args(endpoint, value, &["agentId", "id"])?;
                let id = string(endpoint, object, "id")?;
                let owner = self.owner(endpoint, object)?;
                let (sender, receiver) = mpsc::channel(64);
                let attachment = controller
                    .attach(owner.as_ref(), &id, receiver, signal, input_window)
                    .await
                    .map_err(remote_error)?;
                Ok(TerminalStream::Attach {
                    attachment,
                    uplink: Some(sender),
                })
            }
            "terminal/retain" => {
                let object = args(endpoint, value, &["sessionId", "id"])?;
                let session_id = string(endpoint, object, "sessionId")?;
                let id = string(endpoint, object, "id")?;
                let hold = controller.retain(&session_id, &id, signal).map_err(remote_error)?;
                Ok(TerminalStream::Retain { hold })
            }
            "terminal/watch" => {
                let object = args(endpoint, value, &["sessionId"])?;
                let session_id = string(endpoint, object, "sessionId")?;
                Ok(TerminalStream::Watch {
                    roster: controller.watch(&session_id, signal),
                })
            }
            _ => Err(RemoteError::new(
                "gateway/method-unavailable",
                format!("Remote method {endpoint} is unavailable"),
                json!({ "endpoint": endpoint }),
            )),
        }
    }
}
