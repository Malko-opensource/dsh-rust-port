//! `@deepseek-ai/dsh-agent-instructions` (packages/context/agent-instructions):
//! AGENTS.md-compatible workspace instructions.
//!
//! The baseline enters durable context on the first entering step, and every
//! entering step reconciles visible instruction state against the `ctx.fs`
//! provider. Without a provider the plugin mounts as a no-op.
//!
//! Host gaps (recorded known differences, integrator asks):
//! - `tools/result` (spine ask 21) is not available, so file touches by
//!   `read`/`write`/`edit` do not project nested instructions yet; nested
//!   scopes join only through visible state.
//! - The agent inbox has no list/remove/replace API on `AgentHandle` (spine
//!   ask 39), so `syncInbox` is not ported: a rejected or empty first step
//!   queues nothing. A queued copy could never be replaced or withdrawn and
//!   would go stale; instead the next entering step composes the same
//!   context and inserts it after its claimed messages (the original's
//!   prepended inbox copy would be claimed ahead of them).
//! - The visible surface is read through `AgentHandle::messages()`.
//! - Version caches and baseline preparations are keyed by agent id and
//!   dropped on `agent/disposed` (the original's per-session weak maps); a
//!   reconciliation works on its own agent's entry, outside the shared lock.
pub mod files;
pub mod render;
pub mod state;

use crate::plugin_host::registries::agents::{AgentDisposed, AgentPreStep, PreStep, PreStepDecision, PreStepNext};
use crate::plugin_host::registries::working_directory::working_directory;
use crate::plugin_host::registries::{AgentRef, Signal};
use crate::plugin_host::Context;
use crate::plugins::fs::service::{FileSystem, FsService};
use files::{find_project_root, load_baseline_instruction_set, trimmed_digest, ResolvedConfig};
use render::{instruction_candidate_group, instruction_scope_key, scope_for_display_path, AgentInstructionChange, ChangeAction};
use serde_json::Value;
use state::{apply_version_updates, baseline_state, reconcile, source, source_changes, ReconcileOptions, VersionCache, NAME};
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};

#[derive(Clone)]
struct Preparation {
    identity: String,
    excluded: HashSet<String>,
}

/// Plugin state shared by the listener.
pub struct AgentInstructions {
    pub config: ResolvedConfig,
    versions: Mutex<VersionCache>,
    preparations: Mutex<HashMap<String, Preparation>>,
}

fn same_payload(left: &Value, right: &Value) -> bool {
    left["content"] == right["content"] && left["source"] == right["source"]
}

fn visible_baseline(surface: &[Value], authority: &[Value]) -> Option<Value> {
    authority
        .iter()
        .rev()
        .chain(surface.iter().rev())
        .map(|message| &message["source"])
        .find(|source| source["kind"] == NAME && source["baseline"] == Value::Bool(true))
        .cloned()
}

impl AgentInstructions {
    pub fn new(config: ResolvedConfig) -> Self {
        Self {
            config,
            versions: Mutex::default(),
            preparations: Mutex::default(),
        }
    }

    /// `compose`: the desired instructions context for this step.
    pub fn compose(
        &self,
        session: &str,
        fs: &dyn FileSystem,
        cwd: &str,
        surface: &[Value],
        claimed: &[Value],
        signal: Option<&Signal>,
    ) -> Result<Option<Value>, String> {
        if signal.is_some_and(|signal| *signal.borrow()) {
            return Err(files::ABORTED.into());
        }
        let config = &self.config;
        if config.max_bytes <= 0.0 || !config.max_bytes.is_finite() {
            return Ok(None);
        }
        let mut content: Vec<Value> = Vec::new();
        let mut changes: Vec<AgentInstructionChange> = Vec::new();
        let mut desired_baseline = false;
        let mut authority: Vec<Value> = claimed.to_vec();
        let project_root = find_project_root(cwd, &config.project_root_markers, Some(fs), signal)?;
        let identity = config.baseline_identity(cwd, &project_root);
        let visible = visible_baseline(surface, &authority);
        let present = visible.is_some();
        let keep = visible.as_ref().is_some_and(|source| source["baselineIdentity"] == Value::String(identity.clone()));
        let prepared = self.preparations.lock().unwrap().get(session).cloned();
        let mut excluded: Option<HashSet<String>> = match prepared {
            Some(prepared) if keep && prepared.identity == identity => Some(prepared.excluded),
            _ => None,
        };
        let mut next_preparation: Option<Preparation> = None;
        if !present || !keep || excluded.is_none() {
            let replace = present && !keep;
            let instructions =
                load_baseline_instruction_set(config, cwd, Some(&project_root), Some(replace), Some(fs), signal)?;
            let included = instructions.as_ref().map(|set| set.included.clone()).unwrap_or_default();
            let observed = instructions.as_ref().map(|set| set.observed.clone()).unwrap_or_default();
            let (baseline_changes, baseline_versions) = baseline_state(&included);
            let (observed_changes, _) = baseline_state(&observed);
            let mut included_digests: HashMap<String, HashSet<String>> = HashMap::new();
            for file in &included {
                let group = instruction_candidate_group(&scope_for_display_path(&file.display_path));
                included_digests.entry(group).or_default().insert(trimmed_digest(&file.content));
            }
            let mut scopes: HashSet<String> = observed_changes.iter().map(|(scope, _)| scope.clone()).collect();
            for (scope, _) in &baseline_changes {
                scopes.remove(scope);
            }
            for file in instructions.as_ref().map(|set| set.deduped.as_slice()).unwrap_or_default() {
                let group = instruction_candidate_group(&scope_for_display_path(&file.display_path));
                if included_digests.get(&group).is_some_and(|digests| digests.contains(&trimmed_digest(&file.content))) {
                    scopes.remove(&instruction_scope_key(&file.display_path));
                }
            }
            excluded = Some(scopes.clone());
            next_preparation = Some(Preparation {
                identity: identity.clone(),
                excluded: scopes,
            });
            if !baseline_versions.is_empty() {
                let mut cache = self.versions.lock().unwrap();
                let states = cache.entry(session.to_owned()).or_default();
                for (scope, state) in baseline_versions {
                    states.insert(scope, state);
                }
            }
            if let Some(set) = instructions.filter(|set| !keep && !set.rendered.text.is_empty()) {
                let block = serde_json::json!({"type": "text", "text": set.rendered.text});
                content.push(block.clone());
                let replacement: Vec<&str> = baseline_changes.iter().map(|(scope, _)| scope.as_str()).collect();
                let mut all: Vec<AgentInstructionChange> = Vec::new();
                if replace {
                    let previous = visible.as_ref().map(source_changes).unwrap_or_default();
                    for change in previous {
                        if change.action == ChangeAction::Remove || replacement.contains(&change.scope.as_str()) {
                            continue;
                        }
                        all.push(AgentInstructionChange {
                            action: ChangeAction::Remove,
                            scope: change.scope,
                            path: change.path,
                            digest: None,
                        });
                    }
                }
                all.extend(baseline_changes.into_iter().map(|(_, change)| change));
                changes.extend(all.iter().cloned());
                authority.push(render::instructions_message(&set.rendered.text, source(Some(&identity), &all)));
                desired_baseline = true;
            }
        }
        let update = {
            // Only this agent's entry, and no lock across the filesystem probes.
            let mut scratch = VersionCache::new();
            if let Some(entry) = self.versions.lock().unwrap().get(session) {
                scratch.insert(session.to_owned(), entry.clone());
            }
            let result = reconcile(
                session,
                config,
                &mut scratch,
                fs,
                ReconcileOptions {
                    cwd,
                    surface,
                    authority: &authority,
                    scope_messages: &[],
                    touched_paths: &[],
                    include_baseline_scopes: keep,
                    excluded_baseline_scopes: if keep { excluded.as_ref() } else { None },
                    project_root: &project_root,
                    signal,
                },
            )?;
            let mut cache = self.versions.lock().unwrap();
            match scratch.remove(session) {
                Some(entry) => cache.insert(session.to_owned(), entry),
                None => cache.remove(session),
            };
            result
        };
        if let Some(update) = update {
            content.extend(update.context["content"].as_array().cloned().unwrap_or_default());
            changes.extend(source_changes(&update.context["source"]));
            apply_version_updates(session, &update.version_updates, &mut self.versions.lock().unwrap());
        }
        if let Some(preparation) = next_preparation {
            self.preparations.lock().unwrap().insert(session.to_owned(), preparation);
        }
        if content.is_empty() {
            return Ok(None);
        }
        Ok(Some(crate::plugins::agentflow::user_message(
            content,
            source(desired_baseline.then_some(identity.as_str()), &changes),
        )))
    }

    /// `agent/disposed`: forget the agent's caches.
    pub fn forget(&self, session: &str) {
        self.versions.lock().unwrap().remove(session);
        self.preparations.lock().unwrap().remove(session);
    }

    /// The agents with cached state (tests).
    pub fn tracked(&self) -> Vec<String> {
        let mut ids: HashSet<String> = self.versions.lock().unwrap().keys().cloned().collect();
        ids.extend(self.preparations.lock().unwrap().keys().cloned());
        let mut ids: Vec<String> = ids.into_iter().collect();
        ids.sort();
        ids
    }


    /// The `agent/pre-step` waterfall listener body.
    pub async fn pre_step(
        self: Arc<Self>,
        ctx: Context,
        input: Arc<PreStep>,
        next: PreStepNext,
    ) -> Result<PreStepDecision, String> {
        let decision = next().await?;
        let Some(fs) = ctx.get::<FsService>("fs") else {
            return Ok(decision);
        };
        let agent = input.agent.clone();
        let signal = input.signal.clone();
        let cwd = match working_directory(&ctx) {
            Some(service) => service.ensure(&agent, Some(signal.clone())).await?,
            None => agent.cwd(),
        };
        let surface = agent.messages().unwrap_or_default();
        let desired = self.compose(&agent.id(), &**fs, &cwd, &surface, &input.messages, Some(&signal))?;
        if *signal.borrow() {
            return Err(files::ABORTED.into());
        }
        let messages = match decision {
            // `syncInbox` (not ported, see the module note).
            PreStepDecision::Reject => return Ok(PreStepDecision::Reject),
            PreStepDecision::Enter { messages } if input.step == 1 && messages.is_empty() => {
                return Ok(PreStepDecision::Enter { messages });
            }
            PreStepDecision::Enter { messages } => messages,
        };
        let Some(desired) = desired else {
            return Ok(PreStepDecision::Enter { messages });
        };
        if messages.iter().any(|message| same_payload(message, &desired)) {
            return Ok(PreStepDecision::Enter { messages });
        }
        let last_claimed = messages.iter().rposition(|message| input.messages.contains(message));
        let mut entered = messages;
        entered.insert(last_claimed.map_or(0, |index| index + 1), desired);
        Ok(PreStepDecision::Enter { messages: entered })
    }
}

/// `apply` with explicit process facts (test seam).
pub fn mount(ctx: &Context, config: &Value, env: &HashMap<String, String>, os_home: &str) -> Result<Arc<AgentInstructions>, String> {
    let resolved = ResolvedConfig::parse(config, env, os_home)?;
    let plugin = Arc::new(AgentInstructions::new(resolved));
    let listener = plugin.clone();
    let owner = ctx.clone();
    ctx.on::<AgentPreStep>(Arc::new(move |input: Arc<PreStep>, next: PreStepNext| {
        Box::pin(listener.clone().pre_step(owner.clone(), input, next))
    }))?;
    let forget = Arc::downgrade(&plugin);
    ctx.on::<AgentDisposed>(Arc::new(move |agent: &AgentRef| {
        if let Some(plugin) = forget.upgrade() {
            plugin.forget(&agent.id());
        }
    }))?;
    Ok(plugin)
}

/// `apply` of `@deepseek-ai/dsh-agent-instructions`.
pub fn apply(ctx: &Context, config: Value) -> Result<(), String> {
    let facts = ctx.facts();
    let home = facts.env.get("HOME").cloned().unwrap_or_else(crate::plugins::fs::paths::homedir);
    mount(ctx, &config, &facts.env.clone(), &home).map(|_| ())
}


#[cfg(test)]
mod tests;
