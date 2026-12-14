//! The `skills` service (packages/skill/skill): skill providers register the
//! skills they serve; the catalog and the `skill` tool read the live set.
use crate::plugin_host::{Context, Effect};
use serde_json::Value;
use std::sync::{Arc, Mutex};

#[derive(Clone, Debug)]
pub struct Skill {
    pub name: String,
    pub description: String,
    /// Provider label (`dsh-skill-filesystem`, a plugin id, ...).
    pub provider: String,
    pub content: String,
    pub resource_base: Option<Value>,
    pub model_invocable: bool,
    pub user_invocable: bool,
}

#[derive(Default)]
pub struct Skills {
    entries: Mutex<Vec<(u64, Skill)>>,
    next: Mutex<u64>,
}

impl Skills {
    pub fn new() -> Arc<Self> {
        Arc::new(Self::default())
    }

    /// Serve `skill` while `ctx`'s fiber is active; the latest registration
    /// of a name wins.
    pub fn register(self: &Arc<Self>, ctx: &Context, skill: Skill) -> Result<Effect, String> {
        crate::debug_assert_host_thread!();
        let id = {
            let mut next = self.next.lock().unwrap();
            *next += 1;
            *next
        };
        self.entries.lock().unwrap().push((id, skill));
        let this = Arc::downgrade(self);
        ctx.effect(move || {
            if let Some(this) = this.upgrade() {
                this.entries
                    .lock()
                    .unwrap()
                    .retain(|(entry, _)| *entry != id);
            }
        })
    }

    /// Effective skills by name.
    pub fn snapshot(&self) -> Vec<Skill> {
        let mut out: Vec<Skill> = Vec::new();
        for (_, skill) in self.entries.lock().unwrap().iter() {
            out.retain(|known| known.name != skill.name);
            out.push(skill.clone());
        }
        out.sort_by(|a, b| a.name.cmp(&b.name));
        out
    }

    pub fn get(&self, name: &str) -> Option<Skill> {
        self.snapshot().into_iter().find(|skill| skill.name == name)
    }
}
