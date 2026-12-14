//! `src/types.ts`: channel identity and state, viewports, frame metadata and
//! the `frameForwarding` event stream, with the original's JSON shapes.

use serde::{Deserialize, Serialize};

/// Physical size and display state of one viewport version.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FrameForwardingViewport {
    pub version: u64,
    pub width: u32,
    pub height: u32,
    pub device_scale_factor: f64,
    pub visible: bool,
}

/// Identity of one delivered frame (Desktop shared-texture metadata).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FrameForwardingFrameMetadata {
    pub rx: String,
    pub connection_id: u64,
    pub request_id: String,
    pub frame_id: u64,
    pub generation: u64,
    pub revision: u64,
    pub width: u32,
    pub height: u32,
}

/// Native frame support of the running Host.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FrameForwardingCapabilities {
    pub supported: bool,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub reason: Option<String>,
}

/// Why a channel closed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FrameChannelCloseCause {
    Closed,
    Lost,
    Failed,
}

/// Producer state of one channel.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "lowercase")]
pub enum FrameChannelState {
    Idle,
    Connected {
        #[serde(rename = "connectionId")]
        connection_id: u64,
        #[serde(
            rename = "viewportVersion",
            skip_serializing_if = "Option::is_none",
            default
        )]
        viewport_version: Option<u64>,
    },
    Closed {
        cause: FrameChannelCloseCause,
        reason: String,
    },
}

/// Where a frame failed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FrameFailureSource {
    Producer,
    Presentation,
}

/// One channel's state with the Host sequence number it was published under.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FrameChannelSnapshot {
    pub rx: String,
    pub sequence: u64,
    pub channel: FrameChannelState,
}

/// Items of the `frameForwarding` event stream.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum FrameForwardingEvent {
    Snapshot {
        channels: Vec<FrameChannelSnapshot>,
    },
    State {
        rx: String,
        sequence: u64,
        channel: FrameChannelState,
    },
    Error {
        rx: String,
        #[serde(rename = "connectionId")]
        connection_id: u64,
        source: FrameFailureSource,
        #[serde(rename = "requestId", skip_serializing_if = "Option::is_none", default)]
        request_id: Option<String>,
        error: String,
    },
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn serializes_the_original_shapes() {
        let event = FrameForwardingEvent::State {
            rx: "r".into(),
            sequence: 2,
            channel: FrameChannelState::Connected {
                connection_id: 4,
                viewport_version: None,
            },
        };
        assert_eq!(
            serde_json::to_value(&event).unwrap(),
            json!({"kind": "state", "rx": "r", "sequence": 2, "channel": {"state": "connected", "connectionId": 4}})
        );
        let closed = FrameChannelState::Closed {
            cause: FrameChannelCloseCause::Lost,
            reason: "x".into(),
        };
        assert_eq!(
            serde_json::to_value(&closed).unwrap(),
            json!({"state": "closed", "cause": "lost", "reason": "x"})
        );
    }
}
