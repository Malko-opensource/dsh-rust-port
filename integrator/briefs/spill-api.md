# spillStore API (core-context worker, 2026-12-12). It compiles in the core-context check crate.
Module: crate::plugins::spill (runtime/src/plugins/spill/mod.rs). Not in the shared tree yet.

pub const SERVICE: &str = "spillStore";
pub struct SpillOwner { pub session_id: String }
pub enum SpillSource { Tool { tool_name: String, call_id: String, label: String }, SessionReference { session_id: String, label: String } }
pub struct SaveTextSpill { pub owner: SpillOwner, pub source: SpillSource, pub suggested_name: String, pub content: String }
pub struct SpillRef { pub locator: String, pub bytes: u64, pub retrieval_hint: String }   // Clone, Debug, PartialEq, Eq; camelCase to_json/from_json
pub trait SpillStore: Send + Sync { fn save_text(&self, input: SaveTextSpill) -> BoxFuture<'static, Result<SpillRef, String>>; }
pub type SpillStoreService = Arc<dyn SpillStore>;
pub fn provide(ctx: &Context, service: SpillStoreService) -> Result<Effect, String>;
pub fn spill_store(ctx: &Context) -> Option<SpillStoreService>;   // use this, never ctx.get directly
