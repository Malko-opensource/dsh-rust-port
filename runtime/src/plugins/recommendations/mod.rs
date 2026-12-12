//! `@deepseek-ai/dsh-plugin-recommendations` and
//! `@deepseek-ai/dsh-creation-recommendations` (packages/extensions,
//! pinned 841f76d): the bundled `official-plugins` and `personalized-pages`
//! skills behind the action-card switch, the `enable_official_plugin` card
//! kind and its `describe` Remote.
//!
//! The `create_personalized_page` kind runs its Creator through the
//! [`creation_kind::Creator`] seam; the original's `tools.guard` has no port.
pub mod creation;
pub mod creation_kind;
pub mod generated_bundle;
pub mod official;

use crate::plugin_host::fiber::Plugin;
use std::sync::Arc;

pub fn plugin(name: &str) -> Option<Arc<dyn Plugin>> {
    match name {
        official::PACKAGE => Some(Arc::new(official::PluginRecommendationsPlugin)),
        creation::PACKAGE => Some(Arc::new(creation::CreationRecommendationsPlugin)),
        _ => None,
    }
}
