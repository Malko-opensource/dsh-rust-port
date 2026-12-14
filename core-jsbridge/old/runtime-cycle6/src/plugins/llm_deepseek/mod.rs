//! The DeepSeek model routes on the plugin host (original 841f76d):
//! - `@deepseek-ai/dsh-llm-deepseek` (packages/llm/llm-deepseek): no plugin of its own; its
//!   `registerDeepSeekProvider` ([`provider`]), configuration ([`config`]), `/models`
//!   listing ([`listing`]), listing cache ([`listing_cache`]) and listed catalog
//!   ([`listed_catalog`]) serve the two route plugins. The Messages transport and
//!   translation are the existing [`crate::deepseek_messages`].
//! - `@deepseek-ai/dsh-llm-deepseek-api-key` ([`api_key`]): route `deepseek-official`.
//! - `@deepseek-ai/dsh-llm-deepseek-account` ([`account`]): route `deepseek-account`.
//! - `@deepseek-ai/dsh-deepseek-auth` ([`auth`]): the `deepseekAuth` service.
//! - `@deepseek-ai/dsh-llm-retry` ([`retry`]): provider-routed request retry.
//!
//! Each plugin registers only through the host API (`ctx.provide`, the `llm` registry,
//! `ctx.on`, `ctx.effect`), as the package's TS `apply` does.
pub mod account;
pub mod api_key;
pub mod auth;
pub mod config;
pub mod listed_catalog;
pub mod listing;
pub mod listing_cache;
pub mod provider;
pub mod retry;
#[cfg(test)]
pub(crate) mod testkit;

use crate::plugin_host::events::Event;
use crate::plugin_host::fiber::Plugin;
use crate::plugin_host::registries::Signal;
use serde_json::{Map, Value};
use std::sync::Arc;

/// An `LlmError`: the provider-neutral failure (`LlmFailure`) a route reports.
#[derive(Clone, Debug, PartialEq)]
pub struct LlmError {
    pub message: String,
    pub code: String,
    pub status: Option<u16>,
    pub request_id: Option<String>,
    pub provider_retry_after_ms: Option<f64>,
    /// The `Error` name `String(error)` shows (`LlmError`, or `Error` for a foreign failure).
    pub name: &'static str,
}

impl LlmError {
    pub fn new(message: impl Into<String>, code: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            code: code.into(),
            status: None,
            request_id: None,
            provider_retry_after_ms: None,
            name: "LlmError",
        }
    }

    /// A non-`LlmError` failure (a store or configuration error); `normalizeLlmFailure`
    /// reports it as `UNKNOWN`.
    pub fn foreign(message: impl Into<String>) -> Self {
        Self { name: "Error", ..Self::new(message, "UNKNOWN") }
    }

    pub fn aborted() -> Self {
        Self { name: "AbortError", ..Self::new("This operation was aborted", "ABORTED") }
    }

    /// `String(error)`.
    pub fn js_string(&self) -> String {
        format!("{}: {}", self.name, self.message)
    }

    /// The `LlmFailure` object.
    pub fn failure(&self) -> Value {
        let mut out = Map::new();
        out.insert("message".into(), self.message.clone().into());
        out.insert("code".into(), self.code.clone().into());
        if let Some(status) = self.status {
            out.insert("status".into(), status.into());
        }
        if let Some(id) = &self.request_id {
            out.insert("requestId".into(), id.clone().into());
        }
        if let Some(delay) = self.provider_retry_after_ms {
            out.insert("providerRetryAfterMs".into(), serde_json::Number::from_f64(delay).map_or(Value::Null, Value::Number));
        }
        Value::Object(out)
    }

    /// `adapterFailureChunk(error)`: the terminal `finish` chunk.
    pub fn chunk(&self) -> Value {
        let kind = if self.code == "ABORTED" { "aborted" } else { "error" };
        serde_json::json!({"type": "finish", "reason": {"kind": kind, "failure": self.failure()}})
    }
}

impl From<crate::deepseek_messages::ProviderFailure> for LlmError {
    fn from(failure: crate::deepseek_messages::ProviderFailure) -> Self {
        Self {
            message: failure.message,
            code: failure.code,
            status: failure.status,
            request_id: failure.request_id,
            provider_retry_after_ms: failure.provider_retry_after_ms,
            name: "LlmError",
        }
    }
}

impl std::fmt::Display for LlmError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

/// Resolve when `signal` fires; never when its sender is gone without firing.
pub(crate) async fn fired(signal: &mut Signal) {
    if signal.wait_for(|aborted| *aborted).await.is_err() {
        std::future::pending::<()>().await;
    }
}

/// `llm/models-updated` (emit): a route's catalog changed.
pub struct LlmModelsUpdated;
impl Event for LlmModelsUpdated {
    const NAME: &'static str = "llm/models-updated";
    type Listener = dyn Fn(&str) + Send + Sync;
}

/// `deepseek-account/signed-out` (emit by the account service).
pub struct AccountSignedOut;
impl Event for AccountSignedOut {
    const NAME: &'static str = "deepseek-account/signed-out";
    type Listener = dyn Fn() + Send + Sync;
}

/// `deepseek-account/model-sign-in-required` (emit): a model request needs a sign-in.
pub struct ModelSignInRequired;
impl Event for ModelSignInRequired {
    const NAME: &'static str = "deepseek-account/model-sign-in-required";
    type Listener = dyn Fn() + Send + Sync;
}

/// The packages this module serves.
pub fn plugin(name: &str) -> Option<Arc<dyn Plugin>> {
    Some(match name {
        "@deepseek-ai/dsh-deepseek-auth" => Arc::new(auth::DeepSeekAuthPlugin),
        "@deepseek-ai/dsh-llm-deepseek-api-key" => Arc::new(api_key::ApiKeyRoute),
        "@deepseek-ai/dsh-llm-deepseek-account" => Arc::new(account::AccountRoute),
        "@deepseek-ai/dsh-llm-retry" => Arc::new(retry::RetryPlugin),
        _ => return None,
    })
}
