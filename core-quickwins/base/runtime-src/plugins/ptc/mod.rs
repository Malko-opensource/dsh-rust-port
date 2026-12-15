//! Programmatic tool calling and workflows (original packages
//! `ptc-runtime/ptc-runtime`, `ptc-runtime/ptc-runtime-node`,
//! `core/tool-registry-ptc`, `workflow/workflow`, `workflow/workflow-ptc`,
//! `workflow/tool-workflow`).
//!
//! Model-written programs (PTC and workflows) run in a Node child process
//! exactly as the original runs them (user decision E-171); this module
//! ports the host side. Node is `$DSH_NODE` or `node` until the desktop
//! bundles it.
pub mod node;
pub mod registry;
pub mod seam;
pub mod workflow;

use crate::plugin_host::fiber::Plugin;
use std::sync::Arc;

/// The packages of this area that have a runtime here.
pub fn plugin(name: &str) -> Option<Arc<dyn Plugin>> {
    match name {
        "@deepseek-ai/dsh-ptc-runtime-node" => Some(Arc::new(node::NodePtcRuntimePlugin)),
        "@deepseek-ai/dsh-workflow-ptc" => Some(Arc::new(workflow::engine::WorkflowPtcPlugin)),
        "@deepseek-ai/dsh-tool-workflow" => Some(Arc::new(workflow::tool::ToolWorkflowPlugin)),
        "@deepseek-ai/dsh-tool-registry-ptc" => Some(Arc::new(registry::ToolRegistryPtcPlugin)),
        _ => None,
    }
}
