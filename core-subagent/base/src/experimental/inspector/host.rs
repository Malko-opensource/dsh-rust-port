//! The product entry (`host/plugin.ts` apply): one call the host makes at startup, holding the
//! returned handle until shutdown. It parses the plugin config with the original schema,
//! installs the application admission and the client bridge before the listener accepts a
//! connection, serves the built frontend from the host's asset directory, installs the capture
//! and console hooks, and publishes the first Host Cordis tree. Dropping (or `close`-ing) the
//! handle stops capture, closes every socket and waits up to `stopTimeoutMs`.

use super::admission::InspectorAdmission;
use super::client_bridge::ClientCdpBridge;
use super::config::plugin_options;
use super::fiber_hook::FiberSource;
use super::server::{launch, InspectorEndpoint, InspectorHandle};
use serde_json::Value;
use std::path::PathBuf;
use std::sync::{Arc, Weak};

/// What the host application supplies.
pub trait InspectorHost: Send + Sync {
    /// The `experimental-inspector` plugin config object (`Value::Null` for defaults).
    fn config(&self) -> Value;
    /// Directory holding the built DevTools frontend (`lib/devtools`); `None` serves 404s.
    fn devtools_assets_dir(&self) -> Option<PathBuf>;
    /// Application admission for `/inspector/devtools*` (authenticate peer and origin; the hub
    /// adds the owner check). `None` when the host has no principal model: those routes then
    /// answer 503, the original carrier's answer when no authorization listener admitted.
    fn admission(&self) -> Option<Arc<dyn InspectorAdmission>>;
    /// Windows WebView2 bridge; `None` on macOS and Linux.
    fn client_bridge(&self) -> Option<Arc<dyn ClientCdpBridge>> {
        None
    }
    /// The inspected plugin root for the Host Cordis tree. The inspector collects its records
    /// now and again on every [`super::fibers_changed`] from that root; `None` publishes an
    /// empty tree.
    fn fiber_source(&self) -> Option<Weak<dyn FiberSource>> {
        None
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
    let handle = launch(&options, host.admission(), host.client_bridge(), host.fiber_source())?;
    handle.publish_current_fibers()?;
    host.ready(&handle.endpoint);
    Ok(handle)
}
