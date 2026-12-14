//! Bundled skill providers: a package that ships fixed skills registers one
//! provider whose candidates are `source: 'bundled'` at
//! [`BUNDLED_SKILL_RANK`] (600), so runtime (250), custom (300), user and
//! project skills all win over them. This is the shape of
//! `actionCards.skillProvider` (packages/interaction/action-cards), which
//! `@deepseek-ai/dsh-plugin-recommendations` (`official-plugins`) and
//! `@deepseek-ai/dsh-creation-recommendations` (`personalized-pages`) use:
//! the candidate is listed only while the recommendation switch is on, and
//! `get` composes the body on demand.
//!
//! The two recommendation skills are described here exactly as the original
//! registers them (provider name, invocation `userInvocable: false`, the
//! description, the policy text in `assets/`, and how the body is put
//! together). Their bodies also need the plugin manager's listing
//! (`ctx.pluginManager.listBundles()`), and their switch is the action-card
//! setting; neither service has a port, so the caller supplies both.
//! Known difference: `official-plugins` keeps the description a profile
//! without any official connector gets (all seven apps named); the original
//! recomposes it from each listing and on `plugin-manager/changed`.
use super::registry::{
    skills, Invocation, LookupOptions, Observation, ResourceBase, SkillCandidate, SkillDefinition, SkillProvider, SkillSummary,
    BUNDLED_SKILL_RANK,
};
use crate::plugin_host::{BoxFuture, Context, Effect};
use serde_json::Value;
use std::sync::Arc;

/// One fixed skill of a bundled provider.
#[derive(Clone, Debug, PartialEq)]
pub struct BundledSkill {
    pub name: String,
    pub description: String,
    pub invocation: Invocation,
    pub resource_base: Option<ResourceBase>,
}

/// Whether the provider lists its skills now (the action-card switch).
pub type Listed = Arc<dyn Fn() -> bool + Send + Sync>;
/// The body of a listed winner (`get`); `Ok(None)` when it is gone.
pub type LoadContent =
    Arc<dyn Fn(SkillCandidate, LookupOptions) -> BoxFuture<'static, Result<Option<String>, String>> + Send + Sync>;

/// Lists unconditionally (a provider without a switch).
pub fn always() -> Listed {
    Arc::new(|| true)
}

struct Bundled {
    provider: String,
    skills: Vec<BundledSkill>,
    listed: Listed,
    load: LoadContent,
}

impl Bundled {
    fn candidate(&self, skill: &BundledSkill) -> SkillCandidate {
        SkillCandidate {
            summary: SkillSummary {
                path: None,
                name: skill.name.clone(),
                description: skill.description.clone(),
                when_to_use: None,
                invocation: skill.invocation,
                source: "bundled".into(),
                provider: self.provider.clone(),
                resource_base: skill.resource_base.clone(),
            },
            rank: BUNDLED_SKILL_RANK,
            locator: Value::Null,
            metadata: None,
        }
    }
}

impl SkillProvider for Bundled {
    fn name(&self) -> String {
        self.provider.clone()
    }
    fn list<'a>(&'a self, _: &'a LookupOptions) -> BoxFuture<'a, Result<Observation, String>> {
        let candidates = if (self.listed)() { self.skills.iter().map(|skill| self.candidate(skill)).collect() } else { Vec::new() };
        Box::pin(async move { Ok(Observation { candidates, complete: true }) })
    }
    fn get<'a>(
        &'a self,
        candidate: &'a SkillCandidate,
        options: &'a LookupOptions,
    ) -> BoxFuture<'a, Result<Option<SkillDefinition>, String>> {
        let load = (self.load)(candidate.clone(), options.clone());
        Box::pin(async move {
            // The definition carries the entry the catalog listed (`rank` and
            // `locator` dropped).
            Ok(load.await?.map(|content| SkillDefinition { summary: candidate.summary.clone(), content, metadata: None }))
        })
    }
}

/// `ctx.skills.registerProvider(...)` of a bundled provider named `provider`
/// for the life of `ctx`'s fiber. Changing what `listed` answers needs a
/// catalog invalidation, as the original's `loader/volatile-update` does.
pub fn register_bundled(
    ctx: &Context,
    provider: &str,
    skills_served: Vec<BundledSkill>,
    listed: Listed,
    load: LoadContent,
) -> Result<Effect, String> {
    let registry = skills(ctx).ok_or("the skills service is unavailable")?;
    let provider = provider.to_owned();
    registry.register_provider(ctx, move |_| Ok(Arc::new(Bundled { provider, skills: skills_served, listed, load }) as Arc<dyn SkillProvider>))
}

/// `official-plugins.md` of `@deepseek-ai/dsh-plugin-recommendations`.
pub const OFFICIAL_PLUGINS_POLICY: &str = include_str!("assets/official-plugins.md");
/// `personalized-pages.md` of `@deepseek-ai/dsh-creation-recommendations`.
pub const PERSONALIZED_PAGES_INSTRUCTIONS: &str = include_str!("assets/personalized-pages.md");

const OFFICIAL_PLUGINS_OPENING: &str = "Check DSH’s plugins when the user asks how to do something in this app, whether it can, or says a capability is missing or should change: input, thinking or title display, session search, terminals, worktrees, desktop control, automation, access, approvals, badges or signatures, plugin sources";
const OFFICIAL_PLUGINS_CLOSING: &str = ". Not a request to develop DSH, even in its repo: load before reading files. Not for other tasks or quoted wishes.";
/// The English titles of `OFFICIAL_CONNECTOR_CATALOG`, in its order.
const OFFICIAL_CONNECTOR_TITLES: [&str; 7] = ["Feishu", "WeCom", "DingTalk", "Tencent Meeting", "Notion", "Tencent Docs", "Linear"];

/// `skillDescription(bundles)` for the apps whose connector a card could
/// offer now, in catalog order.
pub fn official_plugins_description(offerable_apps: &[&str]) -> String {
    let needs = match offerable_apps {
        [] => String::new(),
        [only] => format!("; or a task needs {only}"),
        [rest @ .., last] => format!("; or a task needs {} or {last}", rest.join(", ")),
    };
    format!("{OFFICIAL_PLUGINS_OPENING}{needs}{OFFICIAL_PLUGINS_CLOSING}")
}

/// `official-plugins` (provider `dsh-official-plugins`), with the entry a
/// profile without any connector gets.
pub fn official_plugins_skill() -> BundledSkill {
    BundledSkill {
        name: "official-plugins".into(),
        description: official_plugins_description(&OFFICIAL_CONNECTOR_TITLES),
        invocation: Invocation { model_invocable: true, user_invocable: false },
        resource_base: None,
    }
}

/// The body of `official-plugins`: the policy, then the JSON catalog of the
/// eligible plugins and official connectors.
pub fn official_plugins_content(catalog_json: &str) -> String {
    format!("{OFFICIAL_PLUGINS_POLICY}\n## Official plugins\n\n{catalog_json}")
}

/// `personalized-pages` (provider `dsh-personalized-pages`).
pub fn personalized_pages_skill() -> BundledSkill {
    BundledSkill {
        name: "personalized-pages".into(),
        description: "Plan an optional page or small tool when the user asks for a page, tab, panel, tool or interface in this app (even for one-off use), wants something to keep, revisit or update later, will keep changing data in your answer, or wants a live view of this app’s own data (Sessions, tasks, logs, workspace). Load this before reading any files or source; it says how to submit the proposal. Not for requested files or code, ordinary answers, existing-feature questions, quoted wishes or declined offers.".into(),
        invocation: Invocation { model_invocable: true, user_invocable: false },
        resource_base: None,
    }
}

/// The body of `personalized-pages`: the instructions, then the JSON catalog
/// of the official bundles.
pub fn personalized_pages_content(official_bundles_json: &str) -> String {
    format!("{PERSONALIZED_PAGES_INSTRUCTIONS}\n## Existing capabilities to check against this page plan\n\n{official_bundles_json}")
}
