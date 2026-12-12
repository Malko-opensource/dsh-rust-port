//! Port of `viewer-carrier.ts`'s server half: the inline script the Relay places first in the served
//! viewer document. `installViewerCarrier` itself runs in the browser and stays client code; the
//! caller passes its compiled source text (`installViewerCarrier.toString()`).

use serde_json::{Map, Value};

/// Page global naming the share one viewer page presents; the Liveshare client plugin reads it.
pub const LIVESHARE_VIEWER_GLOBAL: &str = "__DSH_LIVESHARE_VIEWER__";

/// Carrier inputs: the page target plus the page's own read budget.
#[derive(Clone, Debug, PartialEq)]
pub struct ViewerCarrierOptions {
    /// Public Relay base path every read is posted under; empty at the Relay root.
    pub base_path: String,
    pub share_id: String,
    pub session_id: String,
    /// Longest wait for one Relay answer before the read counts as lost.
    pub read_timeout_ms: f64,
}

impl ViewerCarrierOptions {
    /// The options object as `JSON.stringify` writes it (key order of the original's spread).
    pub fn to_json(&self) -> String {
        let mut object = Map::new();
        object.insert("basePath".into(), self.base_path.clone().into());
        object.insert("shareId".into(), self.share_id.clone().into());
        object.insert("sessionId".into(), self.session_id.clone().into());
        let timeout =
            serde_json::Number::from_f64(self.read_timeout_ms).map_or(Value::Null, Value::Number);
        object.insert("readTimeoutMs".into(), timeout);
        super::js_json::stringify_plain(&Value::Object(object))
    }
}

/// `installViewerCarrier.toString()` of the built package at the pinned commit (`lib/index.js`,
/// recorded by `tests/rust-port/record-carrier.mjs` under plain Node), so the served page carries
/// the carrier the host serves.
pub const INSTALL_VIEWER_CARRIER_SOURCE: &str = include_str!("viewer_carrier_install.js");

/// `viewerCarrierScript(options)` with the pinned installer.
pub fn pinned_viewer_carrier_script(options: &ViewerCarrierOptions) -> String {
    viewer_carrier_script(INSTALL_VIEWER_CARRIER_SOURCE, options)
}

/// `(<carrier source>)(<options JSON with '<' escaped>);` for a given installer source.
pub fn viewer_carrier_script(carrier_source: &str, options: &ViewerCarrierOptions) -> String {
    let argument = options.to_json().replace('<', "\\u003c");
    format!("({carrier_source})({argument});")
}
