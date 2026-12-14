//! `RemoteError` payloads raised by the Session controller host.
use crate::wire::WireText;
use serde::Serialize;

/// One detail value: Session ids keep unpaired UTF-16, the rest is fixed text.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum Detail {
    Text(WireText),
    Fixed(&'static str),
}

/// `{code, message, details}` on the Remote carrier.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct HostError {
    pub code: &'static str,
    pub message: WireText,
    #[serde(serialize_with = "details")]
    pub details: Vec<(&'static str, Detail)>,
}

fn details<S: serde::Serializer>(
    entries: &[(&'static str, Detail)],
    serializer: S,
) -> Result<S::Ok, S::Error> {
    use serde::ser::SerializeMap;
    let mut map = serializer.serialize_map(Some(entries.len()))?;
    for (key, value) in entries {
        map.serialize_entry(key, value)?;
    }
    map.end()
}

pub(crate) fn text(value: &str) -> WireText {
    WireText(value.encode_utf16().collect())
}

/// `prefix + units + suffix` without decoding the units.
pub(crate) fn around(prefix: &str, units: &WireText, suffix: &str) -> WireText {
    WireText(
        prefix
            .encode_utf16()
            .chain(units.0.iter().copied())
            .chain(suffix.encode_utf16())
            .collect(),
    )
}

impl HostError {
    pub fn new(code: &'static str, message: impl Into<String>) -> Self {
        Self { code, message: text(&message.into()), details: Vec::new() }
    }
    pub fn bad_request(message: impl Into<String>) -> Self {
        Self::new("gateway/bad-request", message)
    }
    pub fn internal(message: impl Into<String>) -> Self {
        Self::new("gateway/internal", message)
    }
    pub fn with(mut self, key: &'static str, value: Detail) -> Self {
        self.details.push((key, value));
        self
    }
    /// `session "<id>" not found`, `{sessionId}`.
    pub fn session_not_found(id: &WireText) -> Self {
        Self {
            code: "session/not-found",
            message: around("session \"", id, "\" not found"),
            details: vec![("sessionId", Detail::Text(id.clone()))],
        }
    }
    /// JSON text for an IPC failure (Tauri cannot carry unpaired surrogates in a JSON value).
    pub fn into_ipc(self) -> String {
        serde_json::to_string(&self).unwrap_or_else(|error| {
            serde_json::json!({"code":"gateway/internal","message":error.to_string(),"details":{}})
                .to_string()
        })
    }
    pub fn message_string(&self) -> String {
        String::from_utf16_lossy(&self.message.0)
    }
}

impl From<String> for HostError {
    fn from(message: String) -> Self {
        Self::internal(message)
    }
}
