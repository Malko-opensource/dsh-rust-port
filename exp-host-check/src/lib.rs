//! Fast compile check of experimental modules of /Volumes/Backup/dsh-rust-port, mounted at the
//! same `crate::experimental::*` paths as in the product crate.
#[path = "/Volumes/Backup/dsh-rust-port-checks/exp-host-check/shared/scalar_ops.rs"]
pub mod scalar_ops;
#[path = "/Volumes/Backup/dsh-rust-port-checks/exp-host-check/shared/js_text.rs"]
pub mod js_text;
#[path = "/Volumes/Backup/dsh-rust-port-checks/exp-host-check/shared/npm_semver.rs"]
pub mod npm_semver;
#[path = "/Volumes/Backup/dsh-rust-port-checks/exp-host-check/shared/profile_contracts.rs"]
pub mod profile_contracts;
#[path = "/Volumes/Backup/dsh-rust-port-checks/exp-host-check/shared/scalar_pattern.rs"]
pub mod scalar_pattern;
/// Stub of the product's `profile_compatibility::Issue` for `profile_contracts`.
pub mod profile_compatibility {
    pub struct Issue {
        pub name: String,
        pub version: String,
        pub runtime_version: String,
        pub requirements: serde_json::Map<String, serde_json::Value>,
        pub exempted: bool,
    }
}
/// Windows type-check stub of the product's `node_path` (signature only).
#[cfg(windows)]
pub mod node_path {
    #[derive(Clone, Copy)]
    pub enum Flavor {
        Windows,
    }
    impl Flavor {
        pub fn join(self, _args: &[&[u16]]) -> Vec<u16> {
            unimplemented!()
        }
    }
}
pub mod experimental {
    #[path = "/Volumes/Backup/dsh-rust-port-checks/exp-host-check/shared/experimental/environment/mod.rs"]
    pub mod environment;
    #[path = "/Volumes/Backup/dsh-rust-port-checks/exp-host-check/shared/experimental/environment_local/mod.rs"]
    pub mod environment_local;
    #[path = "/Volumes/Backup/dsh-rust-port-checks/exp-host-check/shared/experimental/environment_ssh/mod.rs"]
    pub mod environment_ssh;
    #[path = "/Volumes/Backup/dsh-rust-port-checks/exp-host-check/shared/experimental/environment_ssh_config/mod.rs"]
    pub mod environment_ssh_config;
    #[path = "/Volumes/Backup/dsh-rust-port-checks/exp-host-check/shared/experimental/forge/mod.rs"]
    pub mod forge;
    #[path = "/Volumes/Backup/dsh-rust-port-checks/exp-host-check/shared/experimental/forge_github/mod.rs"]
    pub mod forge_github;
    #[path = "/Volumes/Backup/dsh-rust-port-checks/exp-host-check/shared/experimental/forge_gitlab/mod.rs"]
    pub mod forge_gitlab;
    #[path = "/Volumes/Backup/dsh-rust-port-checks/exp-host-check/shared/experimental/forge_session/mod.rs"]
    pub mod forge_session;
    #[path = "/Volumes/Backup/dsh-rust-port-checks/exp-host-check/shared/experimental/webhook_github/mod.rs"]
    pub mod webhook_github;
    #[path = "/Volumes/Backup/dsh-rust-port-checks/exp-host-check/shared/experimental/webhook/mod.rs"]
    pub mod webhook;
    #[path = "/Volumes/Backup/dsh-rust-port-checks/exp-host-check/shared/experimental/worktree/mod.rs"]
    pub mod worktree;
    #[path = "/Volumes/Backup/dsh-rust-port-checks/exp-host-check/shared/experimental/hook_protocol/mod.rs"]
    pub mod hook_protocol;
    #[path = "/Volumes/Backup/dsh-rust-port-checks/exp-host-check/shared/experimental/hooks_claude_code/mod.rs"]
    pub mod hooks_claude_code;
    #[path = "/Volumes/Backup/dsh-rust-port-checks/exp-host-check/shared/experimental/hooks_codex/mod.rs"]
    pub mod hooks_codex;
    #[path = "/Volumes/Backup/dsh-rust-port-checks/exp-host-check/shared/experimental/llm_mock/mod.rs"]
    pub mod llm_mock;
    #[path = "/Volumes/Backup/dsh-rust-port-checks/exp-host-check/shared/experimental/skill_badge/mod.rs"]
    pub mod skill_badge;
}
