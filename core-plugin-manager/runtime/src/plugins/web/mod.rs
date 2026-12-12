//! The web packages (packages/web, pinned 841f76d): the `web` capability
//! seam and its providers, ported one package per module.
pub mod fetch_http;
pub mod runtime;

use crate::plugin_host::fiber::Plugin;
use std::sync::Arc;

/// The web packages' plugins by package name.
pub fn plugin(name: &str) -> Option<Arc<dyn Plugin>> {
    match name {
        "@deepseek-ai/dsh-web" => Some(Arc::new(runtime::WebPlugin)),
        "@deepseek-ai/dsh-web-fetch-http" => Some(Arc::new(fetch_http::HttpFetchPlugin)),
        _ => None,
    }
}
