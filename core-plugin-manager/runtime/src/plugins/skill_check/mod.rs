//! Check-crate mount of the skill area's registry and bundled providers only
//! (the shared `plugins/skill` is not mounted yet; filesystem/tool/watch need
//! context, fs and agentflow). Not copied to the shared tree.
#[path = "../skill/bundled.rs"]
pub mod bundled;
#[path = "../skill/registry.rs"]
pub mod registry;
