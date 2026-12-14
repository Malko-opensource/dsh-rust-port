//! `readiness.ts` (`addWhenRouteReady`): which agents a web tool is
//! offered to, from the readiness of the provider its route would select.
//!
//! Interim (spine ask 24): the original adds the tool to a per-agent
//! registry. Here the decision is kept per agent (`offered`), the guidance
//! sections follow it, and the tool itself is registered for every agent.
//! Known difference: no `credentials/*` events exist in the Rust host yet,
//! so only model, request, preset and provider changes trigger a re-check.
use crate::plugin_host::registries::agents::{AgentCreated, SessionEvent};
use crate::plugin_host::registries::AgentRef;
use crate::plugin_host::{BoxFuture, Context};
use crate::plugins::agent_loop::Agents;
use crate::plugins::web::interim_host;
use crate::plugins::web::runtime::WebProvidersChanged;
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

pub type ReadyCheck = dyn Fn(Option<String>) -> BoxFuture<'static, Result<bool, String>> + Send + Sync;

/// Identity of an agent object (the original's `WeakMap<Agent, ..>` key).
fn key(agent: &AgentRef) -> usize {
    Arc::as_ptr(agent) as *const () as usize
}

pub struct Readiness {
    ctx: Context,
    tool: &'static str,
    ready: Arc<ReadyCheck>,
    /// The latest check per agent: its generation and the provider asked.
    checks: Mutex<HashMap<usize, (u64, Option<String>)>>,
    /// `registry.set(agent, available ? [tool] : [])`.
    offered: Mutex<HashMap<usize, bool>>,
    failing: Mutex<HashSet<Option<String>>>,
    closed: AtomicBool,
    generation: AtomicU64,
    /// Warnings reported (tests read them; the host logs to stderr).
    #[cfg(test)]
    pub reported: Mutex<Vec<String>>,
}

impl Readiness {
    /// `addWhenRouteReady(ctx, tool, ready)`: install the listeners and
    /// check every existing agent.
    pub fn install(ctx: &Context, tool: &'static str, ready: Arc<ReadyCheck>) -> Result<Arc<Self>, String> {
        let readiness = Arc::new(Self {
            ctx: ctx.clone(),
            tool,
            ready,
            checks: Mutex::default(),
            offered: Mutex::default(),
            failing: Mutex::default(),
            closed: AtomicBool::new(false),
            generation: AtomicU64::new(0),
            #[cfg(test)]
            reported: Mutex::default(),
        });
        let weak = Arc::downgrade(&readiness);
        ctx.effect(move || {
            if let Some(readiness) = weak.upgrade() {
                readiness.closed.store(true, Ordering::SeqCst);
            }
        })?;
        let weak = Arc::downgrade(&readiness);
        ctx.on::<AgentCreated>(Arc::new(move |agent: AgentRef| {
            let readiness = weak.upgrade();
            Box::pin(async move {
                if let Some(readiness) = readiness {
                    readiness.check(agent).await;
                }
                Ok(())
            }) as BoxFuture<'static, Result<(), String>>
        }))?;
        let weak = Arc::downgrade(&readiness);
        ctx.on::<SessionEvent>(Arc::new(move |agent: &AgentRef, event: &Value| {
            let Some(readiness) = weak.upgrade() else { return };
            let kind = event["type"].as_str().unwrap_or_default();
            if !matches!(kind, "model/selection" | "request/header" | "agent-preset/selected") {
                return;
            }
            // `ctx.agents.get(session.id)`: only a registered agent.
            let registered = readiness
                .ctx
                .get::<Agents>("agents")
                .and_then(|agents| agents.get(&agent.id()))
                .is_some_and(|live| Arc::as_ptr(&live) as *const () as usize == key(agent));
            if !registered {
                return;
            }
            if kind != "agent-preset/selected" {
                let checked = readiness.checks.lock().unwrap().get(&key(agent)).map(|(_, p)| p.clone());
                if checked == Some(interim_host::model_provider(agent)) {
                    return;
                }
            }
            readiness.check_in_background(agent.clone());
        }))?;
        let weak = Arc::downgrade(&readiness);
        ctx.on::<WebProvidersChanged>(Arc::new(move || {
            if let Some(readiness) = weak.upgrade() {
                readiness.check_all();
            }
            Ok(())
        }))?;
        readiness.check_all();
        Ok(readiness)
    }

    /// `tools.get(tool, scope) !== undefined`: without a scope the
    /// registered tool; for an agent, only once a check added it.
    pub fn offered(&self, agent: Option<&AgentRef>) -> bool {
        match agent {
            None => true,
            Some(agent) => self
                .offered
                .lock()
                .unwrap()
                .get(&key(agent))
                .copied()
                .unwrap_or(false),
        }
    }

    fn report(&self, message: String, error: &str) {
        if !self.closed.load(Ordering::SeqCst) {
            #[cfg(test)]
            self.reported.lock().unwrap().push(format!("{message}: {error}"));
            self.ctx.warn(format!("{message}: {error}"));
        }
    }

    /// `check(agent)`: ask the provider for the agent's model route; the
    /// newest check per agent wins.
    pub async fn check(self: Arc<Self>, agent: AgentRef) {
        let provider = interim_host::model_provider(&agent);
        let generation = self.generation.fetch_add(1, Ordering::SeqCst) + 1;
        self.checks
            .lock()
            .unwrap()
            .insert(key(&agent), (generation, provider.clone()));
        let available = match (self.ready)(provider.clone()).await {
            Ok(available) => {
                self.failing.lock().unwrap().remove(&provider);
                available
            }
            Err(error) => {
                if self.failing.lock().unwrap().insert(provider.clone()) {
                    let shown = provider
                        .as_ref()
                        .map(|provider| Value::String(provider.clone()).to_string())
                        .unwrap_or_else(|| "undefined".into());
                    self.report(
                        format!(
                            "tool-web: cannot check whether {} is available on provider {shown} (Session {}); Agents on that provider do not see it until a later check succeeds. Check that provider's Web credentials and settings",
                            self.tool,
                            agent.id()
                        ),
                        &error,
                    );
                }
                false
            }
        };
        let latest = self
            .checks
            .lock()
            .unwrap()
            .get(&key(&agent))
            .is_some_and(|(current, _)| *current == generation);
        if !self.closed.load(Ordering::SeqCst) && latest {
            self.offered.lock().unwrap().insert(key(&agent), available);
        }
    }

    fn check_in_background(self: &Arc<Self>, agent: AgentRef) {
        let readiness = self.clone();
        tokio::spawn(async move { readiness.check(agent).await });
    }

    fn check_all(self: &Arc<Self>) {
        let Some(agents) = self.ctx.get::<Agents>("agents") else { return };
        for agent in agents.list() {
            self.check_in_background(agent);
        }
    }
}
