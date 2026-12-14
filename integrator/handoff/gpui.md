# GPUI shell handoff

## 2026-12-14 (new Mac) — step 0 spike (go/no-go)

Brief: integrator/briefs/gpui-migration.md (the spike report is section 10 there). Decisions E-172 (GPUI), E-173 (webview for some web screens), Linux in scope.

### Where things are
- Crate: `dsh-rust-port-checks/gpui-spike` (own `[workspace]`, path dependency `../../dsh-rust-port/runtime`; the shared tree is untouched). Target: `gpui-spike/target -> ~/dsh-build/gpui-spike` (keep it for step 1; 8.7 GB with debug + release).
- `rust-toolchain.toml` = `stable` (the installed 1.100.1): gpui-macros 0.3.0 calls `str::trim_prefix`, not stable in the port's default 1.99.1.
- `Cargo.lock` (803 packages) started from `desktop/Cargo.lock`, so runtime and wry versions are the desktop's; `cargo fetch` (the approved one-time fetch) added gpui's tree for all targets. Builds since then are `--offline`.
- Sources: `src/host.rs` (toolkit-free: dsh-host thread, mount, calls), `src/model.rs` (toolkit-free view models + unit tests), `src/ui.rs` (GPUI Shell), `src/composer.rs` (IME text input, adapted from GPUI's `examples/input.rs`), `src/island.rs` + `island.html` (wry island), `src/timing.rs`, `src/main.rs`.
- Tests: `tests/shell_headless.rs` (2 GPUI flows), `tests/frames_probe.rs` (prints real follow frames; development aid), model unit tests (2). `work/mutants/run.py [M1 ..]` applies one mutant, runs the tests, restores byte for byte.
- App bundle for screenshots/computer use: `~/dsh-build/gpui-spike/GpuiSpike.app` (bundle id `dev.dsh.gpui-spike`, binary copied from `release/`). `gpui-spike --home DIR --prompt TEXT --no-island --exit-when-ready`.

### How the two executors meet (thread policy)
- `SpikeHost::start` = desktop/src/host_thread.rs: one `dsh-host` OS thread, tokio current_thread + `LocalSet`, the runtime `Mailbox` loop; `host_thread::enter()` there. Host state (root, DesktopSessions, SessionHost, stores) is an `Rc<Mounted>` in `HostCx`, so it cannot leave that thread.
- GPUI owns the main thread and its foreground executor. A view calls `SpikeHost::{call, create_session, prompt, follow}`; each posts a mailbox job (`request_async`) and returns the mailbox `Reply`, a runtime-agnostic future the view awaits inside `cx.spawn`, then `this.update(..)`. GPUI code never polls tokio timers/IO; host code never touches GPUI.
- Live frames: `follow` opens `session/follow` (assistantStream) on the host thread and a `spawn_local` pump sends each frame into a tokio unbounded channel; the GPUI task `recv().await`s it (works on any executor). The pump `select!`s on `sender.closed()`, so deselecting a Session (dropping the task and receiver) ends it.
- The island: wry's IPC handler runs on the main thread and only queues the text; a GPUI task serves it through `SpikeHost::call` and answers with `evaluate_script` on the main thread.

### Results (commands from gpui-spike/, all through cargo-q.sh, --offline)
- `cargo-q.sh test --offline --lib --test shell_headless`: lib 2/0, shell_headless 2/0 (0.9 s), run 4x without a failure. `--test frames_probe` 1/0.
- Mutants: 8 tried, 7 caught (Enter ignored while composing, runtime-context shown as user, assistant stream dropped, preedit not marked, selection not exposed to AX, second create not held back, replayed events re-added); survived: "no settle re-list" (the immediate list after the commit often already sees the Agent idle; see GPT round 2).
- Live run on this Mac (release, Retina 2x): window, list, Korean text (system fallback font), live transcript, island all render; screenshot checked. macOS accessibility sees `AXButton "New session"` and `AXTextField "Prompt"` (AccessKit → NSAccessibility).
- Island: page load self-check over the JSON gateway — `session/list ok`, `session/rename` refused by the island allow-list (work/island-run.log).
- Measurements: see section 10 of the brief.
- GPT: gpui0 round 1 (1 BLOCKER partial root, 4 SF) all fixed; round 2 "no BLOCKER", 3 SF left (below).

### Open (for step 1 / step 3)
- GPT round 2 SF: (a) prompts queued before the first Session are sent as separate tasks (order holds through the mailbox FIFO and DesktopSessions' admission lock, not by awaiting each); (b) `shutdown` does not wait for in-flight host jobs (`Mailbox::tasks_settled` would hang on parked follow pumps: close the pumps first, then settle); (c) the list should follow `session/control` deltas instead of re-listing after each turn (that also kills the surviving mutant).
- Real keyboard IME not run (no live Korean input session in this run); see the brief section 10 for the manual check.
- `runtime_shaders`: no Metal Toolchain on this Mac (`xcodebuild -downloadComponent MetalToolchain` needs a download); release builds should precompile shaders.
- Windows/Linux: not compiled here (no 1.100 std for msvc/linux targets installed; `rustup target add` needs a network fetch).
