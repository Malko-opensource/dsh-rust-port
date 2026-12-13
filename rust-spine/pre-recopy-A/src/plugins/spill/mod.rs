//! The spill area: `@deepseek-ai/dsh-spill` (the `spillStore` service
//! contract, this file), `@deepseek-ai/dsh-spill-local` ([`local`],
//! [`cleanup`]) and `@deepseek-ai/dsh-spill-policy` ([`policy`],
//! [`retention`]).
//!
//! Design note (original 841f76d → Rust):
//! - `SpillStore` is an abstract cordis `Service` registered as
//!   `ctx.spillStore`. Rust: the [`SpillStore`] trait, stored as
//!   [`SpillStoreService`] (`Arc<dyn SpillStore>`) under `"spillStore"` by
//!   [`provide`] and read by [`spill_store`]; consumers never downcast to a
//!   backend type. One implementation per scope: a second `provide` fails, as
//!   cordis' duplicate-service check does.
//! - `saveText` is asynchronous and rejects on a storage failure; the error
//!   text is the JavaScript `String(error)` of the failure, which callers
//!   (the spill policy, fs search) log and degrade on.
//! - Strings are Rust `String`s: the original writes JavaScript strings as
//!   UTF-8, where a lone surrogate becomes U+FFFD, so the byte count of the
//!   lossily converted text equals `Buffer.byteLength(content, 'utf8')`.
pub mod cleanup;
pub mod interim_host;
pub mod local;
pub mod policy;
pub mod retention;

use crate::plugin_host::fiber::Plugin;
use crate::plugin_host::{BoxFuture, Context, Effect, ServiceBridge};
use crate::plugins::FnPlugin;
use serde_json::{json, Value};
use std::sync::Arc;

/// The service name (`ctx.spillStore`).
pub const SERVICE: &str = "spillStore";

/// `SpillOwner`: the save-time storage namespace (the producing Session).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpillOwner {
    pub session_id: String,
}

/// `SpillSource`: the producer of a spilled artifact; descriptive only.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SpillSource {
    /// A tool result: its tool, model-issued call id and a short label.
    Tool {
        tool_name: String,
        call_id: String,
        label: String,
    },
    /// A captured session reference.
    SessionReference { session_id: String, label: String },
}

/// `SaveTextSpill`: one request to persist text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SaveTextSpill {
    pub owner: SpillOwner,
    pub source: SpillSource,
    /// A base-name hint (`web_fetch.txt`); the backend sanitizes it.
    pub suggested_name: String,
    /// The full text to persist.
    pub content: String,
}

/// `SpillRef`: the saved artifact's opaque locator, UTF-8 byte length and
/// backend-specific retrieval guidance.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpillRef {
    pub locator: String,
    pub bytes: u64,
    pub retrieval_hint: String,
}

/// The `spillStore` service: persist the full content verbatim and return
/// its [`SpillRef`]; the error is the storage failure's text.
pub trait SpillStore: Send + Sync {
    fn save_text(&self, input: SaveTextSpill) -> BoxFuture<'static, Result<SpillRef, String>>;
}

/// The stored form of the service.
pub type SpillStoreService = Arc<dyn SpillStore>;

/// Provide `service` as `"spillStore"` on `ctx`, with the JavaScript bridge.
pub fn provide(ctx: &Context, service: SpillStoreService) -> Result<Effect, String> {
    let bridge: Arc<dyn ServiceBridge> = Arc::new(SpillBridge(service.clone()));
    ctx.provide(SERVICE, Arc::new(service), Some(bridge))
}

/// The `spillStore` service visible from `ctx`, if one is loaded.
pub fn spill_store(ctx: &Context) -> Option<SpillStoreService> {
    ctx.get::<SpillStoreService>(SERVICE)
        .map(|service| (*service).clone())
}

impl SpillSource {
    pub fn to_json(&self) -> Value {
        match self {
            Self::Tool {
                tool_name,
                call_id,
                label,
            } => json!({"kind": "tool", "toolName": tool_name, "callId": call_id, "label": label}),
            Self::SessionReference { session_id, label } => {
                json!({"kind": "session-reference", "sessionId": session_id, "label": label})
            }
        }
    }

    pub fn from_json(value: &Value) -> Result<Self, String> {
        let field = |name: &str| {
            value[name]
                .as_str()
                .map(str::to_owned)
                .ok_or_else(|| format!("spill source {name} must be a string"))
        };
        match value["kind"].as_str() {
            Some("tool") => Ok(Self::Tool {
                tool_name: field("toolName")?,
                call_id: field("callId")?,
                label: field("label")?,
            }),
            Some("session-reference") => Ok(Self::SessionReference {
                session_id: field("sessionId")?,
                label: field("label")?,
            }),
            _ => Err("spill source kind must be \"tool\" or \"session-reference\"".into()),
        }
    }
}

impl SaveTextSpill {
    pub fn from_json(value: &Value) -> Result<Self, String> {
        let text = |value: &Value, name: &str| {
            value
                .as_str()
                .map(str::to_owned)
                .ok_or_else(|| format!("saveText {name} must be a string"))
        };
        Ok(Self {
            owner: SpillOwner {
                session_id: text(&value["owner"]["sessionId"], "owner.sessionId")?,
            },
            source: SpillSource::from_json(&value["source"])?,
            suggested_name: text(&value["suggestedName"], "suggestedName")?,
            content: text(&value["content"], "content")?,
        })
    }
}

impl SpillRef {
    pub fn to_json(&self) -> Value {
        json!({"locator": self.locator, "bytes": self.bytes, "retrievalHint": self.retrieval_hint})
    }
}

/// `ctx.spillStore.saveText(input)` for JavaScript plugins.
struct SpillBridge(SpillStoreService);

impl ServiceBridge for SpillBridge {
    fn call(
        &self,
        _caller: Context,
        method: String,
        args: Vec<Value>,
    ) -> BoxFuture<'static, Result<Value, String>> {
        let store = self.0.clone();
        Box::pin(async move {
            match method.as_str() {
                "saveText" => {
                    let input = SaveTextSpill::from_json(args.first().unwrap_or(&Value::Null))?;
                    Ok(store.save_text(input).await?.to_json())
                }
                other => Err(format!(
                    "spillStore.{other}() is not available to JavaScript plugins"
                )),
            }
        })
    }
}

pub(super) fn plugin(name: &str) -> Option<Arc<dyn Plugin>> {
    let plugin = match name {
        "@deepseek-ai/dsh-spill-local" => FnPlugin {
            name: "@deepseek-ai/dsh-spill-local",
            inject: &[],
            apply: local::apply,
        },
        // `@deepseek-ai/dsh-spill-policy` is not served: the tools registry
        // has no `tools/post-execute` dispatch (spine ask 20), so a configured
        // `maxInlineTokens` could not reach any tool result. [`policy`] is the
        // tested transformation to register once ask 20 lands.
        _ => return None,
    };
    Some(Arc::new(plugin))
}

#[cfg(test)]
mod tests;
