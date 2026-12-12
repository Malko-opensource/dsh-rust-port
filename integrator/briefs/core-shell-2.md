# Core worker: shell, round 2 (fresh worker; the previous shell worker's context ran out)

Read core-common.md, resume-common.md, thread-policy.md and the latest sections of spine-asks.md first. Then read integrator/handoff/shell.md if present, and the previous worker's last reports summarised in integrator/integration-todo.md (search "shell"). Your check crate is /Volumes/Backup/dsh-rust-port-checks/core-shell (round.sh, sync.sh, mutation/, overrides/). Files: runtime/src/plugins/shell/ (16 files in shared, undeclared there).

## Do, in order
1. Grok review shell6 — integrator/reviews/shell6.out: fix its BLOCKER/SHOULD-FIX items (tests + mutations).
2. Preset ancestry (old shell5 blocker): spine ask 2 has landed as `Context::scope_chain()` (plugin_host/context.rs). Make jobs.rs `ReceiverScopes::of` serve descendant agents by ancestry as the original does, with a mounted test.
3. Drop core-shell/overrides/permissions/user_approval.rs: the shared permissions file now matches the spine's `ToolApproval::request -> Result` (radio #84). Re-sync and rebuild.
4. tool-bash-persistent and tool-pwsh-persistent (original ≈490 lines each, tools.spec 785 lines, loader-composition spec 204 lines) on expC's TerminalSessionService (`plugins/terminal/`, surface on radio #47: spawn / start_send / read / signal / kill, OwnerHooks). Port the specs; mutation-check.

Build only through integrator/cargo-q.sh (2 slots, FIFO, 16 GB RAM — batch cargo runs). Copy back only compiling files inside plugins/shell/. Radio name: `shell`; keep a `wait` watcher armed. Report per resume-common.md after each numbered item that lands.
