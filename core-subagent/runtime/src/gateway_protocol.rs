//! Validation of complete Gateway WebSocket text frames in each direction.
use crate::wire::JsonKind;
use crate::wire_json::{JsonRef, WireJson};
use std::error::Error;
use std::fmt;

#[derive(Clone, Copy)]
pub enum Direction {
    FromClient,
    FromHost,
}

#[derive(Debug)]
pub struct FrameError {
    pub message: &'static str,
    cause: Option<serde_json::Error>,
}

impl fmt::Display for FrameError {
    fn fmt(&self, fmt: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt.write_str(self.message)
    }
}

impl Error for FrameError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        self.cause.as_ref().map(|err| err as &dyn Error)
    }
}

fn is_object(value: Option<JsonRef<'_>>) -> bool {
    value.is_some_and(|v| v.kind() == JsonKind::Object)
}

fn is_text(value: Option<JsonRef<'_>>) -> bool {
    value.and_then(JsonRef::text).is_some()
}

fn nonempty_text(value: Option<JsonRef<'_>>) -> bool {
    value
        .and_then(JsonRef::text)
        .is_some_and(|v| !v.0.is_empty())
}

fn text_equals(value: Option<JsonRef<'_>>, expected: &str) -> bool {
    value
        .and_then(JsonRef::text)
        .is_some_and(|v| v.0.iter().copied().eq(expected.encode_utf16()))
}

fn exact_keys(value: Option<JsonRef<'_>>, expected: &[&str]) -> bool {
    value.is_some_and(|v| {
        v.keys().is_some_and(|keys| keys.len() == expected.len())
            && expected.iter().all(|key| v.member(key).is_some())
    })
}

fn lossless(value: Option<JsonRef<'_>>) -> bool {
    value.is_some_and(JsonRef::is_lossless)
}

include!("gateway_protocol_contract.rs");

pub fn parse_frame(text: &str, direction: Direction) -> Result<WireJson, FrameError> {
    let document: WireJson = serde_json::from_str(text).map_err(|cause| FrameError {
        message: INVALID_JSON,
        cause: Some(cause),
    })?;
    let root = document.root();
    let check = if root.kind() != JsonKind::Object {
        Err(NON_OBJECT)
    } else {
        match direction {
            Direction::FromClient => client_frame(root),
            Direction::FromHost => server_frame(root),
        }
    };
    check.map(|()| document).map_err(|message| FrameError {
        message,
        cause: None,
    })
}
