//! `@deepseek-ai/dsh-tool-ask-user` (`ask_user_question`),
//! `@deepseek-ai/dsh-tool-cordis` (`cordis_inspect`) and the inspection
//! registry of `@deepseek-ai/dsh-cordis-host-runner` (`cordisInspect`),
//! original 841f76d.
pub mod ask_user;
pub mod catalog;
pub mod inspect;
#[cfg(test)]
mod tests;
pub mod tool;

use crate::plugin_host::fiber::Plugin;
use std::sync::Arc;

pub fn plugin(name: &str) -> Option<Arc<dyn Plugin>> {
    match name {
        ask_user::PACKAGE => Some(Arc::new(ask_user::ToolAskUserPlugin)),
        inspect::RUNNER_PACKAGE => Some(Arc::new(inspect::CordisHostRunnerPlugin)),
        tool::PACKAGE => Some(Arc::new(tool::ToolCordisPlugin)),
        _ => None,
    }
}
