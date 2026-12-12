# Experimental agent C: what remains (handoff, 2026-12-11)

Stopped because the user moved capacity to the core runtime. The Codex c5 blockers and should-fixes are fixed (2026-12-12); see "c5 fixes" below.

## Done (verified, not integrated)
These are in `runtime/src/experimental/`: environment, environment-local, environment-ssh, environment-ssh-config, hook-protocol, hooks-claude-code, hooks-codex. The c4 blockers and should-fixes are also done in webhook and worktree (ported by the earlier worker).

Known gaps in the finished packages:
- **environment.** These parts are not ported:
  - `RpcPeer`: request ids, `part` reassembly, the pending/cancel bookkeeping, and the timeouts.
  - The daemon's `serveConnection` loop, including the auth deadline and the worker pool.
  - A JavaScript engine for `DefinitionRunner`.

  The seams are there: `js_value.rs` (node:v8 codec), `daemon.rs` (`execute`, `RunScope`, `LocalDaemonSpawner`), `FrameReader`, `validate_frame`.
- **hook-protocol `js_regexp`.** It targets Node 24.22.3. Long corpus rows 10, 11, 13, 17 and 18 are V8 refusals (stack overflow or SIGABRT), and the port answers them instead; the test asserts exactly these rows differ. Node 26 differs from Node 24 in 85 corpus rows plus 4 long rows (`exp-scripts/tmp/n24/node24-vs-26.txt`).
- **worktree.** `restore_checkout` needs a host for `RestoreHost`: running git under the sandbox policy, and `PREPARE_DIRECTORY` (a Rust version, `prepare_directory`, exists). Windows code is compiled out on this Mac and has never run on Windows.

## Integrate-ready (Codex c10 verdict: integrate, 2026-12-12)
**Modules to integrate.** These are all under `runtime/src/experimental/`; their lines in `experimental/mod.rs` are already there.
- Reviewed in rounds c5 to c10: `environment` (mod.rs, daemon.rs, js_value.rs, tests.rs, v8_fixtures.json), `hook_protocol` (js_regexp.rs and js_regexp_corpus.json for Node 24.22.3), `webhook_github` (handler.rs), `environment_ssh` (home-path join).
- Ported or fixed earlier in the same track, last reviewed in c4: `environment_local`, `environment_ssh_config`, `hooks_claude_code`, `hooks_codex`, `webhook`, `worktree`.
- The check crate (`exp-host-check`) also builds and tests `forge`, `forge_github`, `forge_gitlab`, `forge_session`, `llm_mock` and `skill_badge`. These were not part of the c5 to c10 reviews.

**Known differences, kept on purpose or out of reach.**
- `js_regexp` targets Node 24.22.3. Node 26 differs in 85 corpus rows plus 4 long rows.
  - Long rows 10, 11, 13, 17 and 18 are V8 refusals (stack overflow or abort) that the port answers instead. The test pins exactly these rows.
  - V8 picks the one-byte matcher by string storage; the port picks it by content (a Latin-1-only slice of a two-byte string differs).
  - Prefix factoring stops at 256 nested levels.
- `environment`:
  - Not ported: the `RpcPeer` request peer, the daemon's `serveConnection` loop and worker pool, and a JavaScript engine (`DefinitionRunner` is the seam).
  - A worker `exec` signal failure other than ESRCH exits the process with code 1, as the original's uncaught throw does. The printed text is shorter than Node's stack dump.
- `daemon` process tree:
  - The Linux `/proc` scan and the Linux `waitid` path were never compiled or run on Linux. The parser runs under `cfg(test)` on the Mac against recorded Node tables.
  - Windows paths (`taskkill`, `TerminateProcess`, `PeekNamedPipe`, `WaitForSingleObject`) are type-checked only.
- `js_value`: dense arrays are capped at V8's `FixedArray::kMaxLength` (134,217,728) as in Node 24; every varint is read as uint32, at most 5 bytes.
- `worktree`: `restore_checkout` needs a host for `RestoreHost`. Windows code has never run.
- c10 NIT (daemon.rs `)` skip): matched JS. After `)` the parser skips one UTF-16 unit, as `slice(close+2)` does; when that unit is the high half of a supplementary character, U+FFFD stands in for the orphan low surrogate, as Node prints it.

**c10 follow-ups done (2026-12-12).** The terminate test runs `terminate()` on a helper thread with a timeout; the Unix child announces readiness after its TERM trap and lives at most 30 s; the test asserts SIGKILL. Check crate: `cargo test experimental::` 175 passed, 0 failed; Windows `cargo check --lib --tests --target x86_64-pc-windows-msvc` clean; copied to the shared tree (only `environment/daemon.rs` and `environment/tests.rs` differed); shared `cargo check --lib --tests` OK.

**Windows checks for PC #3.** Run these from `runtime/` on the shared tree, offline, one cargo at a time:
1. `cargo test --offline --lib experimental::environment` covers:
   - the new `terminating_a_daemon_that_only_ends_when_terminated_completes`, which runs `cmd /c "echo ready& ping -n 30 127.0.0.1 >nul"` and expects a non-zero exit after `taskkill /F` within about 7 s;
   - daemon stderr draining with `PeekNamedPipe` and the final drain;
   - worker `exec` cancellation and output overflow through `TerminateProcess` on the direct child only.
2. `cargo test --offline --lib experimental::environment_ssh`: home paths joined with `path.win32`.
3. `cargo test --offline --lib experimental::worktree`: Windows path handling, never run so far.
4. `cargo test --offline --lib experimental::hook_protocol experimental::webhook_github`: these are platform-independent, so this is a sanity run.

Report any failure with the full output. The PC needs no Node for these tests.


- **js_regexp.** It now models V8 13.6 as it is: the disjunction rewrite (sort by ICU case folding, factoring of runs of 3 or more, merging of single characters into a class); `FilterOneByte` per node (it skips counted loop bodies and stops 100 nodes deep, which is approximated per instruction); and the `Analysis` walk order that decides which classes fold. Corpus: 5,564 patterns, 173,141 pairs.
- **js_value.** The codec is iterative, with no depth cap and no thread. It reads and writes resizable `ArrayBuffer` (`~`). `array_index` is canonical only.
- **ExecCancel.** It carries name, message and code (`WorkerFailure`). `on_cancel` checks and subscribes in one step and returns `Err(reason)`. `exec` fails with a `WorkerFailure`.
- **Process trees.** `escalate_tree` SIGKILLs the group until it is gone; Windows uses `taskkill /T /F`. The daemon's stderr collector stops at the wait boundary.
- **Other fixes.**
  - `validate_frame` requires `params`/`value` (Zod 4.6.6).
  - webhook-github checks losslessness on the parsed object.
  - environment-ssh `~/` uses `path.join`.

## c6 fixes (2026-12-12, last round; then stopped)
- **js_regexp.** `FilterOneByte` depth treats an alternation as one n-ary choice node: `Split.chained` marks the splits of one chain, and moving along the chain costs no depth. Prefix factoring recursion is capped at 256 nested levels (`MAX_FACTORING`). The corpus generator adds wide choices (10 to 400 alternatives). Corpus: 5,609 patterns, 175,751 pairs.
- **Known difference (kept).** V8 picks the one-byte matcher by string storage; the port picks it by content. A Latin-1-only slice of a two-byte string can differ. This is documented at `JsRegExp::test`.
- **js_value.** A dense array no longer reserves its declared length; it grows as elements arrive. The length must be a uint32 no larger than the bytes left and no larger than `FixedArray::kMaxLength` (134,217,726).
- **daemon `execute`.** A cancellation found at subscription arms the half-grace stop, the same as a later one.
- **Daemon process tree (`TreeOwner`, after subprocess-local `fallbackOwner`).**
  - Absence is latched once observed.
  - On Linux, a group with only zombies left counts as gone once the direct child settled (`/proc`).
  - `terminate()` is gated on the group being alive, not on the outcome. It sends SIGTERM, then one SIGKILL after the grace unless the exit was observed first.
  - Windows: alive while the direct child runs, and `taskkill /T /F` only then.
  - The stderr collector polls on Windows too (`PeekNamedPipe`) and drops the pipe at settlement.
- **Worker exec (`ExecTarget`, after daemon.ts `signalTree`).** POSIX: one signal to the group, and one SIGKILL after the grace. Windows: only the direct child, through its process handle (`TerminateProcess`). The old `escalate_tree` loop is removed.
- **webhook-github.** The syntax check runs on the raw body first (serde `IgnoredAny`, which accepts `1e400` like `JSON.parse`), then the number rewrite.
- **Checks.**
  - Check crate: 173/173 tests pass.
  - Product `--lib --no-run`: OK.
  - Windows: `cargo check --target x86_64-pc-windows-msvc` on the check crate is clean. It uses a `node_path` stub, and the crate now has a `cfg(windows)` windows-sys dependency.
- **Not verified here.** The Windows paths (`PeekNamedPipe`, `TerminateProcess`, `taskkill`) were type-checked only, never run. Linux `/proc` zombie detection was never compiled or run on this Mac.

## c7 fixes (2026-12-12, last round; then stopped)
- **Linux `/proc` (`linux_group_live_member`).**
  - It follows `linuxProcessGroupLiveMember`: a known member is read first, then `/proc` is scanned.
  - A scan with no matching readable entry is Unknown, and the signal-0 answer is kept.
  - `stat` is read lossily, the way Node reads it as UTF-8. The `parseProcStat` checks are kept, and Z, X and x count as dead.
  - The parser table was recorded with Node 24 (`exp-scripts/tmp/c6/stat7.mjs`, run with `--experimental-transform-types`). It is compiled under `cfg(test)` on the Mac too, but the real Linux scan has still not run.
- **TreeOwner.** One mutex covers each probe, each signal (check plus kill) and the latching of absence.
  - A failed group signal falls back to the direct child while it has not settled (`signalTree`).
  - EPERM counts as alive and ESRCH as gone.
- **Worker exec signals.** A failure other than ESRCH (`kill EPERM`, with its code) fails the exec ahead of any other outcome. Known difference: in the original, the throw ends the worker instead.
- **Daemon stderr.** The waiter drains what is in the pipe (bounded) before sealing. The collector waits for data without holding the pipe lock, so there is no loss window when the grace is shorter than the poll.
- **js_value.**
  - `MAX_ARRAY_LENGTH` is now 134,217,728, and only larger lengths are refused.
  - Every varint is read as V8's `uint32_t`, so `ff0f418080808010240000` decodes as `[]`. Both cases were checked with Node 24 (`tmp/c6/probe7.mjs`).
- **Checks.**
  - Check crate: 174/174 tests pass.
  - Shared `check --lib --tests`: OK.
  - Windows type check of the check crate: clean.
- **Rule from the coordinator.** Files are copied to the shared tree only after they compile in the check crate (see the c8 section for how).

## c8 fixes (2026-12-12, last round; then stopped)
- **Check crate uses private copies.** `exp-host-check/src/lib.rs` mounts `exp-host-check/shared/...`, never the shared tree.
  - `exp-host-check/sync.sh in|diff|out`: `in` copies the shared files in (it overwrites private edits, so run `diff` first). `out` copies this worker's experimental modules back, and only after `cargo-q.sh test` passes here.
- **Linux `/proc`.**
  - The whole listing is collected first; any enumeration error gives Unknown.
  - `parse_proc_stat` uses `Number()`'s grammar (`js_number`, e.g. `1e2`, `0x10`) plus `Number.isSafeInteger`. The 16 rows were recorded with Node 24 (`tmp/c6/stat8.mjs`).
- **Direct-child fallback.** The waiter waits for exit with `waitid(WNOWAIT)`, then reaps and sets `direct_settled` under the owner's lock, which every signal holds. A signal sent with the flag clear therefore reaches an unreaped child, whose PID cannot be recycled. On Windows, the child handle is closed under that lock too.
- **Worker exec signal failure (not ESRCH).** `uncaught()` prints `Error: kill EPERM` with its code and exits the process with code 1 at once, from whichever thread met it. This matches the original, where the throw is uncaught on the daemon main thread. Because the exit is immediate, TERM EPERM schedules no escalation, as in the original.
- **Checks.**
  - Check crate, from the private copies: 174/174 tests pass.
  - Windows type check: clean.
  - Shared `check --lib --tests` after `sync.sh out`: OK.
- **Other fixes.**
  - Varints are read as V8 does: at most 5 bytes, so `ff0f418080808080240000` gives `[]`, checked with Node.
  - POSIX readiness needs `poll() > 0`.
  - The final stderr drain reads exactly the bytes waiting at the boundary (`FIONREAD` or `PeekNamedPipe`), so the tail is kept.

## c9 fixes (2026-12-12)
- **Daemon waiter (`exited_unreaped`).** The exit is awaited outside the owner's lock: `waitid(WNOWAIT)` on POSIX, `WaitForSingleObject` on the process handle on Windows.
  - Only a proven exit lets the reap run under the lock. Otherwise the reap is polled with `try_wait`, releasing the lock between tries.
  - The child, and its handle, lives until the outcome is published.
  - New test `terminating_a_daemon_that_only_ends_when_terminated_completes`: Windows uses `ping -n 30`, POSIX a daemon that ignores SIGTERM.
- **parseProcStat separators.** I chose to match JavaScript rather than record a difference: `js_space` is Unicode `White_Space` without U+0085, plus U+FEFF. After `)`, one character is skipped, like JavaScript's `slice(close + 2)`. Six rows were recorded with Node 24 (`tmp/c6/stat9.mjs`).
- **Checks.**
  - Check crate: 175/175 tests pass.
  - Windows `check --lib --tests`: OK. The only warning in my files is the old Windows-only unused `frame_bytes` test helper.
  - Shared `check --lib --tests` after `sync.sh out`: OK.

## Not started or unfinished, in the original order
1. **claude-code-mods** (14 source files, 3,818 lines). Started only: `runtime/src/experimental/claude_code_mods/mod.rs` exists. It is **not registered** in `experimental/mod.rs`, and the submodules it declares (api, chain, elements, engine, host, module, surfaces) do not exist. Either delete the folder or finish it.
   - Design so far: hooks are closures run on threads; the budget clock races a result slot; `Next::start`/`call` run the chain beneath; OpDenied is `Thrown::Error{name:"OpDenied"}`; `SurfaceTable` coalesces tickets.
   - Not planned for porting: the Cordis service, the `createHostOps` table, and `testing.ts`.
2. **The remaining runtime packages** (source file count / line count):

   | Package | Files | Lines |
   |---|---|---|
   | im | 19 | 6,876 |
   | im-session-commands | 4 | 600 |
   | subagent-oar | 3 | 456 |
   | tool-subagent-oar | 1 | 103 |
   | tool-ralph | 2 | 525 |
   | tool-terminal | 3 | 623 |
   | terminal-panel | 5 | 755 |
   | tool-session-query | 6 | 1,414 |
   | session-search | 1 | 2 |
   | sandbox-policy-git | 2 | 221 |
   | auto-review | 2 | 876 |
   | deepseek-chat-import (runtime files only) | 14 | 2,654 |
   | translator | 6 | 825 |
   | speech-to-text | 4 | 468 |
   | speech-to-text-deepseek | 5 | 372 |
   | speech-to-text-sensevoice | 10 | 922 |
   | api-speech-to-text | 2 | 137 |
   | text-to-speech | 3 | 337 |
   | text-to-speech-deepseek | 4 | 337 |
   | read-aloud | 6 | 622 |
   | session-title-all-prompts-llm | 1 | 175 |

   Network-facing packages (speech, tts, translator, im) must be tested only with the original tests' fixtures.
3. **Bundles** (profile data only, under `runtime/src/experimental/bundles/`, one minimal line in `bundles/mod.rs`): forge-bundle, im-bundle, ralph-bundle, terminal-bundle, read-aloud-bundle, voice-input-bundle, cot-translation-bundle, badge-skill-bundle, plugin-market-bundle, session-titles-bundle. None were started.

## Scratch
- Fast check crate: `/Volumes/Backup/dsh-rust-port-checks/exp-host-check`. Run `integrator/cargo-q.sh test --offline <module>` (the machine-wide queue).
- Recorders:
  - `exp-scripts/regexp/gen-corpus.mjs`
  - `exp-scripts/environment/v8-fixtures.mjs`
  - `exp-scripts/worktree/win32-resolve.mjs`
  - `exp-scripts/tmp/globd/rec.mjs`
- Node 24.22.3 binary: `~/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/bin/node`.

## Terminal family (2026-12-12, resumed worker)
- In the shared tree but not registered in plugins/mod.rs, which is the integrator's file:
  - `plugins/subprocess_terminal.rs`: forkpty PTY with no threads, plus shell-activity hooks.
  - `plugins/terminal/`: the TerminalSessionService.
  - `plugins/terminal_controller/`: types, shells, stream, retention, screen, the emulator, `terminal.rs` (BrowserTerminal), `controller.rs` (index.ts) and `remote.rs` (route table).
  - `experimental/tool_terminal/`: also unregistered; it needs `plugins::fs` to be mounted.
- Farm: expC-term, with `farm.sh snapshot|diff|out`. `out` no longer edits mod.rs.
- Tests: `cargo-q.sh test --offline --manifest-path runtime/Cargo.toml --lib -- terminal` gives 50 passed. Seven batched mutations were each caught; mut/mutate.py applies and restores them.
- Not done yet:
  - ConPTY on Windows (the spawn returns "terminals are unavailable").
  - `terminal/terminal-bash` (the bash backend).
  - `experimental/terminal-panel`.
  - Moving tool_terminal to spine's new tools pipeline.
  - The Linux `inputWaiting` scan.
  - Codex review (step E).
- `schedule/deliveryLimits` is done and in the shared tree. I re-applied it onto desktop-host's new `schedule_history.rs`.
- 2026-12-12 evening:
  - expc1 BLOCKER and SHOULD-FIXes done; the review's shell_activity=false item is not a defect (original subprocess-local index.ts:367-374).
  - `terminal-bash` ported as `plugins/terminal/bash/`.
  - tool_terminal moved to `ToolOutcome` value/error info plus `finalize_content`. It compiles and passes its 71-call corpus in the farm against a farm-only fs subset (schema.rs + paths.rs and two shims). It stays unregistered until fs is mounted.
- Next: Windows ConPTY, then `experimental/terminal-panel`.
