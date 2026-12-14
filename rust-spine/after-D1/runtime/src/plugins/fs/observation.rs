//! `@deepseek-ai/dsh-fs-observation-policy` (packages/fs/fs-observation-policy):
//! event-only observed-state policy. It registers no service; four `fs/*`
//! listeners record every authoritative presence/absence observation per
//! owner and derive the write/edit/delete guards from it.
//!
//! Design note (original 841f76d → Rust): the owner is `actor.agent.session`,
//! an object held weakly. Here it is the agent handle's allocation (the agent
//! loop hands every tool call of one agent the same `Arc`), held as a `Weak`
//! so a dropped agent frees its state like a collected session.
use super::service::*;
use crate::plugin_host::registries::AgentRef;
use crate::plugin_host::Context;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, Weak};

type Owner = Weak<dyn crate::plugin_host::registries::AgentHandle>;

#[derive(Default)]
pub struct ObservedStateGate {
    observed: Mutex<Vec<(Owner, HashMap<String, FsObservation>)>>,
}

fn same_owner(weak: &Owner, agent: &AgentRef) -> bool {
    std::ptr::addr_eq(weak.as_ptr(), Arc::as_ptr(agent))
}

impl ObservedStateGate {
    fn get(&self, owner: &AgentRef, target_key: &str) -> Option<FsObservation> {
        let observed = self.observed.lock().unwrap_or_else(|e| e.into_inner());
        observed
            .iter()
            .find(|(weak, _)| weak.strong_count() > 0 && same_owner(weak, owner))
            .and_then(|(_, by_target)| by_target.get(target_key).cloned())
    }

    fn set(&self, owner: &AgentRef, target_key: &str, observation: FsObservation) {
        let mut observed = self.observed.lock().unwrap_or_else(|e| e.into_inner());
        observed.retain(|(weak, _)| weak.strong_count() > 0);
        if let Some((_, by_target)) = observed.iter_mut().find(|(weak, _)| same_owner(weak, owner)) {
            by_target.insert(target_key.to_owned(), observation);
            return;
        }
        let mut by_target = HashMap::new();
        by_target.insert(target_key.to_owned(), observation);
        observed.push((Arc::downgrade(owner), by_target));
    }

    /// Drop all recorded state.
    pub fn clear(&self) {
        self.observed.lock().unwrap_or_else(|e| e.into_inner()).clear();
    }

    /// Unseen or confirmed absent ⇒ `createIfAbsent`; present ⇒ `replaceIfVersion`.
    pub fn write_intent(&self, target: &FsTarget, actor: &FsActor) -> FsWriteIntent {
        let prior = actor.agent.as_ref().and_then(|owner| self.get(owner, &target.target_key));
        match prior {
            Some(FsObservation::Present(version)) => FsWriteIntent::ReplaceIfVersion(version),
            _ => FsWriteIntent::CreateIfAbsent,
        }
    }

    pub fn edit_intent(&self, target: &FsTarget, actor: &FsActor) -> Result<FsVersion, FsError> {
        self.require_present(target, actor, "edit")
    }

    pub fn delete_intent(&self, target: &FsTarget, actor: &FsActor) -> Result<FsVersion, FsError> {
        self.require_present(target, actor, "delete")
    }

    fn require_present(&self, target: &FsTarget, actor: &FsActor, verb: &str) -> Result<FsVersion, FsError> {
        let prior = actor.agent.as_ref().and_then(|owner| self.get(owner, &target.target_key));
        match prior {
            None => Err(FsError::new(
                format!("{verb} requires reading \"{}\" first", target.display_path),
                FsErrorCode::NotObserved,
            )),
            Some(FsObservation::Absent) => Err(FsError::new(
                format!("cannot {verb} \"{}\": not found", target.display_path),
                FsErrorCode::NotFound,
            )),
            Some(FsObservation::Present(version)) => Ok(version),
        }
    }

    pub fn observe(&self, target: &FsTarget, observation: &FsObservation, actor: &FsActor) {
        if let Some(owner) = &actor.agent {
            self.set(owner, &target.target_key, observation.clone());
        }
    }
}

/// `apply(ctx)`.
pub fn apply(ctx: &Context, _config: serde_json::Value) -> Result<(), String> {
    let gate = Arc::new(ObservedStateGate::default());
    let teardown = gate.clone();
    ctx.effect(move || teardown.clear())?;
    // The policy owns each decision (it never calls `next`).
    let write = gate.clone();
    ctx.on::<WriteIntentEvent>(Arc::new(move |target: FsTarget, actor: FsActor, _next: Next<FsWriteIntent>| {
        let intent = write.write_intent(&target, &actor);
        Box::pin(async move { Ok(Some(intent)) }) as IntentFuture<FsWriteIntent>
    }))?;
    let edit = gate.clone();
    ctx.on::<EditIntentEvent>(Arc::new(move |target: FsTarget, actor: FsActor, _next: Next<FsVersion>| {
        let intent = edit.edit_intent(&target, &actor).map(Some);
        Box::pin(async move { intent }) as IntentFuture<FsVersion>
    }))?;
    let delete = gate.clone();
    ctx.on::<DeleteIntentEvent>(Arc::new(move |target: FsTarget, actor: FsActor, _next: Next<FsVersion>| {
        let intent = delete.delete_intent(&target, &actor).map(Some);
        Box::pin(async move { intent }) as IntentFuture<FsVersion>
    }))?;
    let observed = gate;
    ctx.on::<ObservedEvent>(Arc::new(move |target: &FsTarget, observation: &FsObservation, actor: &FsActor| {
        observed.observe(target, observation, actor);
        Ok(())
    }))?;
    Ok(())
}
