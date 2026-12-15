# Round E (2026-12-15)

The integrator collected these items from the cycle 14/15 reports: handoff/schedule.md, handoff/ci.md, the spine-D report, and the bottom of integration-todo.md.

Rules: briefs/resume-newmac.md, which builds on resume-common.md. Base everything on the shared tree as of cycle 15, which includes wincompile.patch and schedule.patch.

Each worker delivers one patch, `integrator/<name>.patch`. It must use `diff -uN` with a/ and b/ labels, and `git apply --check -p1` must be clean on shared. Before you report, run a GPT review with `integrator/gpt-review.sh <name>`.

Testing rules:
- Never put `plugins::agentflow::tests::host` in a test filter without `--skip external_change_is_never_stranded_on_release`. It hangs forever.
- Also skip `deep_text_is_read_and_written_without_recursion`.
- After every test run, check `pgrep -fl dsh-ptc-runtime-node`. If any are yours, stop them by pid and say so in your report. Never stop processes you did not start.

## spine-E (farm: rust-spine)
1. **Tool invocations get a real AbortSignal** that aborts synchronously, like `AbortSignal::any` after D3. Alternatively, bridge it synchronously into PTC.
   - Goal: the replay scenario `ptc-cancel-scoped` ends with the original's "…preserved" text.
   - Check the scenario against `snapshots/sdk` with `tools/original-replay.mjs`.
2. **PTC tests leave no orphans.** The `ptc/node` and `ptc/workflow` tests must kill the node child's whole process tree on drop, timeout and panic. On 2026-12-14 a test left a node child running at 100% CPU for 2h43m.
   - Fix it in the test harness and, if the cause is there, in `process.rs` too: kill the process group on drop.
   - Prove it: run a test that times out or panics, then show that `pgrep` finds nothing.
3. **Thread policy in schedule delivery.** `destination.rs` `binding()` opens or creates session writers (host state) inside `spawn_blocking`, which trips `debug_assert_host_thread!` in debug desktop and SDK delivery.
   - Move the writer resolution onto the host. Use `offthread::blocking` only for real I/O.
   - The ratchet must stay at or under 216: `node tools/thread-policy.mjs`.
4. **`storageDomain` service on plugin_host**, shaped like the original's, for the schedule ask in handoff/schedule.md. Then switch the schedule plugin's non-desktop roots from `<home>/storages` to it.
5. **`agentPresets.composedPreset`.** If porting the agent-preset roster is small, do it here. If not, report its size and what it needs, and leave the schedule tool rosterless.

## winbugs (farm: wincheck2, build dir ~/dsh-build/gpui-core, which you share with the gpui worker)
The Windows failures from CI run 49239728322 are listed in `wincheck2/ci/win-fail-summary.txt` and `handoff/ci.md`. The schedule_activity "newtype struct" failures are fixed in cycle 15.

Fix the likely real Windows bugs, the same way the original behaves on Windows:
- sqlite_sessions "invalid SQLite Session header" (21 tests, plus session_fork)
- inspector shutdown timeouts and the slow-reader check (6)
- hmr `\\?\` paths and URL scheme (5)
- `startup_entry_audit` "disabled must be a boolean"
- `fs::intent_listeners_are_awaited_before_the_mutation`
- desktop-core `backend::tests::quit_inspection_belongs_to_the_published_host_generation`

Gate the tests that assume Unix with `#[cfg(unix)]` or an ignore that gives the reason. Never weaken what a test asserts on Unix.

Use the local cross check in handoff/ci.md first.

CI limits: at most 3 runs this round, `workflow_dispatch` only, on the throwaway branch `ci/winbugs`.
- Report minutes per job.
- Afterwards delete the branch and its Actions caches.
- No secrets in CI.

## ask-cordis (new check crate core-ask-cordis, build dir ~/dsh-build/core-ask-cordis)
Port `@deepseek-ai/dsh-tool-ask-user` (`ask_user_question`) and the tool-cordis package (`cordis_inspect`) onto plugin_host. Use the original at `original-841f76d`.
- After schedule, the replay headers of command-identity, permission-switch and desktop-context differ only by these two tools.
- Goal: those scenarios pass header 1, or fail later for reasons you name.
- Registration lines for `plugins/mod.rs` go in your report.
