//! creation-recommendations/src/skill.ts: the `personalized-pages` skill
//! (provider `dsh-personalized-pages`), listed while cards are enabled; its
//! body is the instructions and the English catalog of official bundles.
use crate::plugin_host::fiber::{Inject, Plugin};
use crate::plugin_host::Context;
use crate::plugins::action_cards::ActionCards;
use crate::plugins::plugin_manager::catalog::bundle_catalog_entry;
use crate::plugins::plugin_manager::remote::ManagerService;
use crate::plugins::skill::bundled::{personalized_pages_content, personalized_pages_skill, register_bundled};
use serde_json::Value;
use std::sync::Arc;

pub const PACKAGE: &str = "@deepseek-ai/dsh-creation-recommendations";

/// The skill body for one listing: instructions, then the official bundles.
pub fn content(bundles: &[Value]) -> String {
    let official: Vec<Value> = bundles.iter().filter(|b| b["official"] == true).map(bundle_catalog_entry).collect();
    personalized_pages_content(&Value::Array(official).to_string())
}

pub struct CreationRecommendationsPlugin;

impl Plugin for CreationRecommendationsPlugin {
    fn name(&self) -> &str {
        PACKAGE
    }
    fn inject(&self) -> Inject {
        Inject::required(&["tools", "pluginManager", "agents", "subagents", "profileContext", "skills", "actionCards"])
    }
    fn apply(&self, ctx: &Context, _config: Value) -> Result<(), String> {
        let cards = ctx.get::<ActionCards>("actionCards").ok_or("the actionCards service is unavailable")?;
        let manager = ctx.get::<ManagerService>("pluginManager").ok_or("the pluginManager service is unavailable")?.0.clone();
        let pages = (cards.clone(), manager.clone());
        let listed = cards.clone();
        register_bundled(
            ctx,
            "dsh-personalized-pages",
            vec![personalized_pages_skill()],
            Arc::new(move || listed.enabled()),
            Arc::new(move |_candidate, options| {
                let manager = manager.clone();
                Box::pin(async move {
                    let bundles = manager.list_bundles().map_err(|e| e.message())?;
                    if options.signal.as_ref().is_some_and(|s| *s.borrow()) {
                        return Err("This operation was aborted".into());
                    }
                    Ok(Some(content(&bundles)))
                })
            }),
        )?;
        let (cards, manager) = pages;
        let (dir, cwd) = (manager.profile_dir().to_path_buf(), manager.profile_cwd().to_owned());
        super::creation_kind::start(ctx, cards, manager, dir, cwd)?;
        Ok(())
    }
}
