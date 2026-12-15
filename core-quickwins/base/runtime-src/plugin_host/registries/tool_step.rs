//! Root registries and model steps (packages/core/tools: `registry.ts`
//! `ToolRegistry`, `step.ts` `ToolStep`, `index.ts` `setRoot`).
//!
//! A root registry offers the entries an agent calls directly. Without a
//! selected root the `tools` service's own registrations are the entries (the
//! native root); a PTC root offers one program entry and binds the
//! registrations in programs. A [`ToolStep`] captures the entries one model
//! step declares: its calls run only those exact entries, and a PTC root pins
//! the program bindings it declared for the step.
use super::tools::{ToolDefinition, ToolHandler};
use indexmap::IndexMap;
use std::any::Any;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

static NEXT_ENTRY: AtomicU64 = AtomicU64::new(1);

/// One directly callable entry: its definition, its handler and the identity
/// a step compares (`declares` is the original's object identity).
#[derive(Clone)]
pub struct ToolEntry {
    id: u64,
    pub definition: ToolDefinition,
    /// `None`: advertised without a native implementation.
    pub handler: Option<Arc<dyn ToolHandler>>,
}

impl ToolEntry {
    /// A new entry with its own identity.
    pub fn new(definition: ToolDefinition, handler: Option<Arc<dyn ToolHandler>>) -> Self {
        Self {
            id: NEXT_ENTRY.fetch_add(1, Ordering::Relaxed),
            definition,
            handler,
        }
    }

    pub(crate) fn with_id(id: u64, definition: ToolDefinition, handler: Option<Arc<dyn ToolHandler>>) -> Self {
        Self { id, definition, handler }
    }

    pub(crate) fn mint() -> u64 {
        NEXT_ENTRY.fetch_add(1, Ordering::Relaxed)
    }

    /// The identity of this registration.
    pub fn id(&self) -> u64 {
        self.id
    }

    /// The same registration (not merely an equal definition).
    pub fn same(&self, other: &ToolEntry) -> bool {
        self.id == other.id
    }
}

impl std::fmt::Debug for ToolEntry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ToolEntry").field("id", &self.id).field("name", &self.definition.name).finish()
    }
}

/// A root registry (`ToolRegistry` as `ctx.tools.setRoot()` selects it).
/// It receives the registrations through [`super::tools::Tools::registrations`]
/// and must not call back into the root lookups of the `tools` service.
/// Roots are host state: they live on the runtime thread (thread policy
/// layer C) and are held as `Rc`.
pub trait ToolRoot {
    /// `getAll(scope)`: the entries the root offers the viewing agent
    /// (`None`: the unscoped view), in registration order.
    fn entries(&self, agent: Option<&str>) -> Vec<ToolEntry>;
    /// `get(name, scope)`.
    fn entry(&self, name: &str, agent: Option<&str>) -> Option<ToolEntry> {
        self.entries(agent).into_iter().find(|entry| entry.definition.name == name)
    }
}

/// `ToolRegistryUnavailableError`.
pub const TOOL_REGISTRY_UNAVAILABLE: &str = "The selected tool registry is unavailable. Load a native or PTC tool registry in this composition before running the agent.";

/// `resolveToolList`: each name once; one entry listed twice is named once,
/// several different entries under one name fail (`ToolCompositionError`).
pub fn resolve_tool_list(entries: Vec<ToolEntry>) -> Result<Vec<ToolEntry>, String> {
    let mut by_name: IndexMap<String, Vec<ToolEntry>> = IndexMap::new();
    for entry in entries {
        let candidates = by_name.entry(entry.definition.name.clone()).or_default();
        if !candidates.iter().any(|candidate| candidate.same(&entry)) {
            candidates.push(entry);
        }
    }
    by_name
        .into_iter()
        .map(|(name, mut candidates)| {
            if candidates.len() == 1 {
                return Ok(candidates.remove(0));
            }
            let described = candidates
                .iter()
                .map(|candidate| serde_json::Value::from(summary_line(&candidate.definition.description)).to_string())
                .collect::<Vec<_>>()
                .join(", ");
            Err(format!(
                "tool \"{name}\" has several definitions in the scope that decides it (described as {described}); register or include one definition per name"
            ))
        })
        .collect()
}

fn summary_line(description: &str) -> String {
    let line = description.split('\n').next().unwrap_or_default();
    // JavaScript `length`/`slice` count UTF-16 units.
    let units: Vec<u16> = line.encode_utf16().collect();
    if units.len() > 80 {
        format!("{}…", String::from_utf16_lossy(&units[..79]))
    } else {
        line.to_owned()
    }
}

/// The root entries one model step declares to its model. Calls from that
/// step execute only the exact declared entries; additions and replacements
/// made while the model responds take effect in the next step, and a
/// declared entry that is removed or replaced fails the step's unstarted
/// calls as `UNKNOWN_TOOL`.
pub struct ToolStep {
    id: u64,
    agent: String,
    entries: IndexMap<String, ToolEntry>,
}

thread_local! {
    /// Per-registry data pinned to a step (the PTC registry's declared
    /// bindings, the original's `WeakMap<ToolStep, …>`), by step and
    /// registry key. Host state: the runtime thread only; a step's pins go
    /// with the step.
    static PINS: RefCell<HashMap<(u64, u64), Rc<dyn Any>>> = RefCell::new(HashMap::new());
}

impl Drop for ToolStep {
    fn drop(&mut self) {
        let id = self.id;
        let _ = PINS.try_with(|pins| {
            if let Ok(mut pins) = pins.try_borrow_mut() {
                pins.retain(|(step, _), _| *step != id);
            }
        });
    }
}

impl ToolStep {
    pub(crate) fn new(agent: &str, declarations: Vec<ToolEntry>) -> Arc<Self> {
        Arc::new(Self {
            id: ToolEntry::mint(),
            agent: agent.to_owned(),
            entries: declarations
                .into_iter()
                .map(|entry| (entry.definition.name.clone(), entry))
                .collect(),
        })
    }

    /// The agent whose model step this is.
    pub fn agent(&self) -> &str {
        &self.agent
    }

    /// Declared root entries in declaration order.
    pub fn declarations(&self) -> Vec<ToolEntry> {
        self.entries.values().cloned().collect()
    }

    /// The declared definitions, in declaration order.
    pub fn definitions(&self) -> Vec<ToolDefinition> {
        self.entries.values().map(|entry| entry.definition.clone()).collect()
    }

    /// Whether this step declared exactly this entry under its name.
    pub fn declares(&self, entry: &ToolEntry) -> bool {
        self.entries
            .get(&entry.definition.name)
            .is_some_and(|declared| declared.same(entry))
    }

    /// The data `key` pinned to this step, created by `init` at the first
    /// query (later queries return the same value). Runtime thread only.
    pub fn pinned<T: Any>(&self, key: u64, init: impl FnOnce() -> T) -> Rc<T> {
        crate::debug_assert_host_thread!();
        let found = PINS.with(|pins| pins.borrow().get(&(self.id, key)).cloned());
        if let Some(found) = found.and_then(|pin| pin.downcast::<T>().ok()) {
            return found;
        }
        // `init` may read registries; no borrow is held while it runs.
        let value = Rc::new(init());
        PINS.with(|pins| pins.borrow_mut().insert((self.id, key), value.clone() as Rc<dyn Any>));
        value
    }
}

thread_local! {
    static ASSEMBLING: RefCell<Option<Arc<ToolStep>>> = const { RefCell::new(None) };
}

/// Run a (synchronous) system prompt assembly for `step`: prompt section
/// providers read it through [`assembling_step`] (the original's
/// `AssembleContext.toolStep`).
pub fn assemble_for_step<T>(step: Option<Arc<ToolStep>>, assemble: impl FnOnce() -> T) -> T {
    struct Restore(Option<Arc<ToolStep>>);
    impl Drop for Restore {
        fn drop(&mut self) {
            let previous = self.0.take();
            ASSEMBLING.with(|slot| *slot.borrow_mut() = previous);
        }
    }
    let previous = ASSEMBLING.with(|slot| std::mem::replace(&mut *slot.borrow_mut(), step));
    let _restore = Restore(previous);
    assemble()
}

/// The model step whose system prompt is being assembled on this thread;
/// `None` outside a model step (an inspection).
pub fn assembling_step() -> Option<Arc<ToolStep>> {
    ASSEMBLING.with(|slot| slot.borrow().clone())
}
