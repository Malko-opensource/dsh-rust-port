//! `@deepseek-ai/dsh-plugin-recommendations` and
//! `@deepseek-ai/dsh-creation-recommendations` (packages/extensions,
//! pinned 841f76d): the bundled `official-plugins` and `personalized-pages`
//! skills behind the action-card switch, the `enable_official_plugin` card
//! kind and its `describe` Remote.
//!
//! Not ported: the `create_personalized_page` card kind (its Creator
//! subagent jobs, generated-bundle validation and the `tools.guard`); a
//! page card is refused as `unavailable` while no kind is registered.
pub mod creation;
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
