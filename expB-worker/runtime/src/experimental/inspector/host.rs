//! The product entry (`host/plugin.ts` apply): one call the host makes at startup, holding the
//! returned handle until shutdown. It parses the plugin config with the original schema,
//! installs the application admission and the client bridge before the listener accepts a
//! connection, serves the built frontend from the host's asset directory, installs the capture
//! and console hooks, and publishes the first Host Cordis tree. Dropping (or `close`-ing) the
//! handle stops capture, closes every socket and waits up to `stopTimeoutMs`.

use super::admission::InspectorAdmission;
use super::client_bridge::ClientCdpBridge;
use super::config::plugin_options;
use super::cordis::FiberRecord;
use super::server::{launch, InspectorEndpoint, InspectorHandle};
use serde_json::Value;
use std::path::PathBuf;
use std::sync::Arc;

/// What the host application supplies.
pub trait InspectorHost: Send + Sync {
    /// The `experimental-inspector` plugin config object (`Value::Null` for defaults).
    fn config(&self) -> Value;
    /// Directory holding the built DevTools frontend (`lib/devtools`); `None` serves 404s.
    fn devtools_assets_dir(&self) -> Option<PathBuf>;
    /// Application admission for `/inspector/devtools*` (authenticate peer and origin; the hub
    /// adds the owner check).
    fn admission(&self) -> Arc<dyn InspectorAdmission>;
    /// Windows WebView2 bridge; `None` on macOS and Linux.
    fn client_bridge(&self) -> Option<Arc<dyn ClientCdpBridge>> {
        None
    }
    /// The plugin fibers for the Host Cordis tree; empty when the host has none to report.
    fn fibers(&self) -> Vec<FiberRecord> {
        Vec::new()
    }
    /// Readiness; the original printed `dsh inspector: <devtoolsFrontendUrl>`.
    fn ready(&self, endpoint: &InspectorEndpoint) {
        eprintln!("dsh inspector: {}", endpoint.devtools_frontend_url);
    }
}

/// Start the inspector for `host`.
pub fn start_inspector(host: &dyn InspectorHost) -> Result<InspectorHandle, String> {
    let mut options = plugin_options(&host.config())?;
    options.devtools_assets_dir = host.devtools_assets_dir();
    let handle = launch(&options, Some(host.admission()), host.client_bridge())?;
    handle.service().publish_fibers(&host.fibers())?;
    host.ready(&handle.endpoint);
    Ok(handle)
}
