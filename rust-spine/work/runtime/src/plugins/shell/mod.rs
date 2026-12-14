//! Shell execution, environment, and background jobs: the ports of
//! packages/shell/{shell,shell-env,bash-local,tool-bash,pwsh-local,tool-pwsh},
//! packages/shell/{bash-sandbox,pwsh-sandbox,tool-bash-persistent,tool-pwsh-persistent},
//! packages/jobs/{jobs,jobs-local,tool-jobs}, and the local subprocess
//! provider the executors run on.
pub mod bash_local;
pub mod collector;
pub mod jobs;
pub mod piped_spawn;
#[cfg(all(test, unix))]
mod mounted_tests;
pub mod pwsh_local;
pub mod sandbox_exec;
pub mod shell;
pub mod shell_env;
pub mod signal;
pub mod subprocess;
pub mod tool_bash;
pub mod tool_jobs;
pub mod tool_persistent;
pub mod tool_support;

use crate::plugin_host::Plugin;
use std::sync::Arc;

/// The native plugin for a package name, if this area ports it.
pub fn plugin(name: &str) -> Option<Arc<dyn Plugin>> {
    subprocess::plugin(name)
        .or_else(|| bash_local::plugin(name))
        .or_else(|| pwsh_local::plugin(name))
        .or_else(|| sandbox_exec::plugin(name))
        .or_else(|| shell_env::plugin(name))
        .or_else(|| jobs::plugin(name))
        .or_else(|| tool_bash::plugin(name))
        .or_else(|| tool_jobs::plugin(name))
        .or_else(|| tool_persistent::plugin(name))
}
