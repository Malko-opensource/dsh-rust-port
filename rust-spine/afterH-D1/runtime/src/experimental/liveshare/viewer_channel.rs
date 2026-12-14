//! Port of the request half of `src/viewer-channel.ts`: the viewer requests a share reader sends
//! through the Relay (`ViewerRequest`, `parseViewerRequest`) and the owner's answer
//! (`ViewerAnswer`).

use serde_json::{Map, Value};

use super::wire_json::is_record;
use crate::experimental::liveshare_protocol::js_json::{self, js_str, JsJson};

/// One request a reader sent (`ViewerRequest`). Strings are held text; `body` and `payload` are
/// held JSON, kept as the frame carried them.
#[derive(Clone, Debug, PartialEq)]
pub enum ViewerRequest {
    Call { path: String, body: JsJson },
    StreamOpen { id: f64, endpoint: String, payload: JsJson },
    StreamNext { id: f64 },
    StreamCancel { id: f64 },
    Asset { path: String },
}

impl ViewerRequest {
    /// The request as the original's object literal builds it, in its key order.
    pub fn to_json(&self) -> JsJson {
        let mut m = Map::new();
        let text = |s: &str| Value::String(s.to_owned());
        match self {
            Self::Call { path, body } => {
                m.insert("op".into(), text("call"));
                m.insert("path".into(), text(path));
                m.insert("body".into(), body.as_held().clone());
            }
            Self::StreamOpen { id, endpoint, payload } => {
                m.insert("op".into(), text("stream-open"));
                m.insert("id".into(), js_json::number_value(*id));
                m.insert("endpoint".into(), text(endpoint));
                m.insert("payload".into(), payload.as_held().clone());
            }
            Self::StreamNext { id } => {
                m.insert("op".into(), text("stream-next"));
                m.insert("id".into(), js_json::number_value(*id));
            }
            Self::StreamCancel { id } => {
                m.insert("op".into(), text("stream-cancel"));
                m.insert("id".into(), js_json::number_value(*id));
            }
            Self::Asset { path } => {
                m.insert("op".into(), text("asset"));
                m.insert("path".into(), text(path));
            }
        }
        JsJson::from_held(Value::Object(m))
    }
}

/// The owner's answer to one request (`ViewerAnswer`): an HTTP-like status and a JSON body.
#[derive(Clone, Debug, PartialEq)]
pub struct ViewerAnswer {
    pub status: f64,
    pub body: JsJson,
}

/// `Number.isSafeInteger(value) && Number(value) > 0`.
fn stream_id(value: Option<&Value>) -> Option<f64> {
    let n = value?.as_f64()?;
    (n.fract() == 0.0 && n.abs() <= 9_007_199_254_740_991.0 && n > 0.0).then_some(n)
}

/// `parseViewerRequest(value)`: the request one frame body carries, or `None` when it is not one.
pub fn parse_viewer_request(value: &JsJson) -> Option<ViewerRequest> {
    let held = value.as_held();
    if !is_record(held) {
        return None;
    }
    let m = held.as_object()?;
    let text = |key: &str| m.get(key).and_then(js_str);
    match text("op")? {
        "call" => {
            let path = text("path").filter(|p| p.starts_with('/'))?;
            let body = m.get("body")?;
            Some(ViewerRequest::Call {
                path: path.to_owned(),
                body: JsJson::from_held(body.clone()),
            })
        }
        "stream-open" => {
            let id = stream_id(m.get("id"))?;
            let endpoint = text("endpoint").filter(|e| !e.is_empty())?;
            let payload = m.get("payload")?;
            Some(ViewerRequest::StreamOpen {
                id,
                endpoint: endpoint.to_owned(),
                payload: JsJson::from_held(payload.clone()),
            })
        }
        "stream-next" => Some(ViewerRequest::StreamNext {
            id: stream_id(m.get("id"))?,
        }),
        "stream-cancel" => Some(ViewerRequest::StreamCancel {
            id: stream_id(m.get("id"))?,
        }),
        "asset" => Some(ViewerRequest::Asset {
            path: text("path")?.to_owned(),
        }),
        _ => None,
    }
}
