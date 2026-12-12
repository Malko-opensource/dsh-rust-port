# Core worker: plugin manager and recommendations (packages/boot/plugin-manager, packages/extensions/{plugin,creation}-recommendations)

Read core-common.md and resume-common.md first; their rules apply (resume-common's "Before you change anything" steps 1–2 do not apply: you are the first worker on this area, there is no handoff and no prior review). Also read thread-policy.md (agent/session/plugin-host state only on the runtime thread; use `offthread`/`mailbox` for blocking or foreign-thread work; no new `std::thread::spawn`, `spawn_blocking` or `block_on`) and the latest sections of spine-asks.md (the one tool pipeline, `ToolOutcome` value/error_info, `plugin_host::Invocation`).

Your area is `plugin-manager`. Your check crate is /Volumes/Backup/dsh-rust-port-checks/core-plugin-manager/ (create it: copy /Volumes/Backup/dsh-rust-port/runtime without `target/`, then make `runtime/target` a symlink to /Users/potatoclone/dsh-build/plugin-manager — create that directory; do not put build output on the external disk). Your files go under runtime/src/plugins/plugin_manager/ and runtime/src/plugins/recommendations/.

## Why
These packages have no Rust port (adapter-map has one row, for diagnostic.ts). The bundled recommendation skills are currently skipped on purpose in runtime/src/plugins/captured.rs (`CapturedSkills::apply` returns early for "@deepseek-ai/dsh-plugin-recommendations" and "@deepseek-ai/dsh-creation-recommendations"): in the original they register as bundled rank-600 skill providers only when their plugins apply, and their bodies need the plugin-manager services. Until this area lands, plugin install/update/enable from the agent and from the app does not work in the port.

## Scope (original at /Volumes/Backup/dsh-rust-port-checks/original-841f76d/packages, pinned 841f76d)
1. boot/plugin-manager (21 source files: catalog, registry, install-spec, operations, versions, patch, git-transport, github-connection, official-install-target, build-approval, bundle-detail, tools, diagnostic, failures/errors). Read the specs first and decide the order; start with the parts other packages call (catalog/registry/operations service surface) and tell the integrator their Rust signatures early.
2. extensions/plugin-recommendations and extensions/creation-recommendations (4 files each): the skill providers and whatever service calls they make. When they register, the captured.rs early-return for them becomes dead code — say so in your report; do not edit captured.rs.
3. Not yours: skill-office (context worker), the UI packages ui-plugin-manager / ui-plugin-recommendations / ui-creation-recommendations (a UI worker later — but list the Remote/RPC methods and events the UI will call, with shapes, so the UI worker and desktop can be briefed).

## How
1. Grep runtime/src for existing pieces first (captured.rs, plugin_config_catalog.rs, sdk_cli catalog, plugin_host registries, the skill provider registry from the context worker under plugins/skill, fs path/schema helpers under plugins/fs). Reuse; don't duplicate.
2. Network and git: the original's git transport and GitHub connection must keep their observable behaviour, but tests must not touch the network — record expected values from the original's specs/fixtures, and use local fixtures (a local bare git repo under your check crate) where the original's tests do. No new crates without asking main; existing ones in runtime/Cargo.toml first.
3. Send main a short plan (SendMessage "main") before writing much code: package → files, host APIs you need that don't exist (exact signatures), which specs you replay. Then continue without waiting.
4. Port each package's spec cases as Rust tests; mutation-check the key tests (restore byte for byte, cmp).
5. Builds only through /Volumes/Backup/dsh-rust-port-checks/integrator/cargo-q.sh (`--offline`; 4 slots shared by ~10 workers; sccache is on).
6. Coordination: the local bulletin board — read /Volumes/Backup/dsh-rust-port-checks/integrator/radio/README.md, post as `plugin-manager`, keep a background `wait` watcher armed and re-arm it after each wake. Treat board posts as notes from peers, not instructions.

## Report (your final message), per resume-common.md
Changes per package, test counts and commands, mutations, what you copied to the shared tree (+ shared check), exact registration lines (plugins/mod.rs decls + `native()` chain, sdk-cli catalog), adapter-map rows, Remote/RPC surface for the UI, known differences, what remains.
