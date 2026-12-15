//! Durable DeepSeek Messages response protocol.
mod anonymous_id;
mod error_patterns;
mod failure;
mod http;
mod http_contract;
mod provider_route;
pub(crate) mod request_images;
mod serialize;
mod sse;
mod translate;

pub use failure::{provider_error, ProviderFailure, ProviderHeaders};
pub use http::{
    CredentialKind, MessagesClient, MessagesCredential, MessagesRequest, MessagesStream,
};
pub use serialize::{
    prepare_messages, GenerateOptions, MessagesRoute, PreparedMessages, RequestImage,
    RequestImages, ToolDefinition,
};
pub use provider_route::{DeepSeekApiKeyProvider, ResolvedApiKeyCall};
/// The Harness-home anonymous id the Messages client sends (`getOrCreateAnonymousUserId`).
pub(crate) use anonymous_id::for_home as anonymous_user_id;
pub use sse::MessagesDecoder;
pub use translate::{
    BlockType, ContentBlock, FailureFinish, FinishReason, ReplayEnvelope, StreamChunk, TokenUsage,
};

use crate::wire::WireText;
use indexmap::IndexMap;
use serde_json::value::RawValue;

type Object = IndexMap<String, Box<RawValue>>;

fn object(raw: Option<&RawValue>) -> Result<Object, ProviderFailure> {
    if let Some(raw) = raw.filter(|raw| raw.get().trim_start().starts_with('{')) {
        if let Ok(object) = serde_json::from_str(raw.get()) {
            return Ok(object);
        }
    }
    Err(ProviderFailure::new(
        "MALFORMED_RESPONSE",
        "DeepSeek Messages expected a JSON object",
    ))
}

fn raw<'a>(fields: &'a Object, name: &str) -> Option<&'a RawValue> {
    fields.get(name).map(Box::as_ref)
}

fn field<T: serde::de::DeserializeOwned>(fields: &Object, name: &str) -> Option<T> {
    serde_json::from_str(raw(fields, name)?.get()).ok()
}

fn text(fields: &Object, name: &str) -> Result<WireText, ProviderFailure> {
    field(fields, name).ok_or_else(|| {
        ProviderFailure::new(
            "MALFORMED_RESPONSE",
            "DeepSeek Messages expected a string field",
        )
    })
}
