//! Leaf packages (worker "leaves2"): `dsh-chunked-list`, `dsh-session-stats`,
//! `dsh-session-checkpoint-policy`, `dsh-deliverable-file-references`,
//! `dsh-tool-present`, `dsh-session-title-llm` (a library: no plugin) and
//! `dsh-session-title-first-prompt-llm`, and `dsh-tool-session-control`. The two title modules build on
//! `plugins::session` (the `sessionTitle` seam).
pub mod checkpoint_policy;
pub mod chunked_list;
pub mod deliverable_file_references;
pub mod session_stats;
pub mod title_first_prompt_llm;
pub mod title_llm;
pub mod tool_present;
pub mod tool_session_control;

use crate::plugin_host::fiber::Plugin;
use std::sync::Arc;

/// The native plugins of this area by package name.
pub(crate) fn plugin(name: &str) -> Option<Arc<dyn Plugin>> {
    match name {
        session_stats::PACKAGE => Some(session_stats::plugin()),
        checkpoint_policy::PACKAGE => Some(checkpoint_policy::plugin()),
        deliverable_file_references::PACKAGE => Some(deliverable_file_references::plugin()),
        tool_present::PACKAGE => Some(tool_present::plugin()),
        title_first_prompt_llm::PACKAGE => Some(title_first_prompt_llm::plugin()),
        tool_session_control::PACKAGE => Some(tool_session_control::plugin()),
        _ => None,
    }
}
