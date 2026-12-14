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

## 2026-12-14 (new Mac) — step 1: toolchain 1.100.1, desktop-core, cross checks

Farm: `dsh-rust-port-checks/gpui-core` (copies of shared runtime/desktop/tools/inventory/app/work + new desktop-core; re-synced with shared after spike-B10b/B9 landed). Build dir `~/dsh-build/gpui-core` (runtime, desktop, desktop-core; `bins/dsh-1.100`). Notes/logs/scripts: `gpui-core/work/gpui-core/` (full.sh, verify.sh, cross.sh, mkpatch.sh, mut/run.py + core.json/tc.json + logs, cross/*.log).

### toolchain-1.100.patch (3 files)
- `rust-toolchain.toml` at the repo root: channel 1.100.1, clippy+rustfmt, targets x86_64-pc-windows-msvc, x86_64-unknown-linux-gnu, aarch64-unknown-linux-gnu. rustup's parent search covers runtime/, desktop/, desktop-core/. A machine missing a listed target/component makes rustup fetch it (GPT SF: comment says so; keep, the user asked for the targets in the file).
- Cargo 1.100 changed the build-dir layout: OUT_DIR is `<profile>/build/<pkg>/<hash>/out`, and `cargo test` runs unit-test binaries from that `out/` (not `deps/`). runtime/build.rs delivered the raster codec to `nth(3)` (now `<profile>/build`), and raster/codec.rs only knew deps/ and examples/, so `plugins::fs::tests::read_image_cases::commits_and_renders_the_image` failed under 1.100 (dlopen ENOENT). Fixed: build.rs uses the nearest ancestor named `build`; `location_for(exe)` also maps `<profile>/build/<pkg>/<hash>/out/<exe>`; new unit test `raster::codec::location_tests`.
- Lints: runtime `check --lib --tests` lint-code counts identical under 1.99.1 and 1.100.1 (no new categories). Desktop: 24-25 warnings, same kinds as before.
- Results: lib suite (skip agentflow `external_change_is_never_stranded_on_release`, hangs in baseline) 2374 passed / the same 11 failed as rust-spine tmpE/base.results; after the shared re-sync 2395 / same 11 (new ptc/shell tests). The session_host timing flake did not show; `plugins::spill::tests::private_root_is_a_stable_absolute_directory` (in the 11) passed once, then failed again: flaky. Desktop (toolchain only): 80 passed / 7 ignored. SDK replay `inventory/replay/gpui-1.100.json` (farm): 5/48, all 48 statuses identical to spine-B10af.
- Mutants: T1 out/ arm dropped, T2 any `out` dir taken as a unit, T3 build.rs back to nth(3) (with the profile codec removed): all caught.
- GPT `reviews/toolchain-1.100.out`: no BLOCKER; SF toolchain-file fetch (comment fixed), NIT build.rs regression test (not added: build scripts have no test harness).
- For the integrator: `ssd-sweep.sh` deletes `deps/*.o`; under 1.100 rustc's codegen objects sit in `build/<pkg>/<hash>/out/*.rcgu.o` (add `find "$d" -path '*/build/*/out/*.rcgu.o' -type f -delete`). `cargo-q.sh +1.99.1 ...` does not work (the `--config` args come first); use `RUSTUP_TOOLCHAIN=1.99.1`. Other check crates outside the shared tree keep rustup's default (1.99.1) until `rustup default 1.100.1`.

### desktop-core.patch (33 files)
- New crate `desktop-core/` (own Cargo.lock from runtime's; build.rs sets DSH_CLIENT_VERSION from `../desktop/client-build-version.txt` — moves when desktop/ retires; GPT SF): backend (Paths, Host, mount + helpers, HostUse/HostRef/ui_round_trip, NativeHost, Backend, new `BackendShell` trait), host_thread (+tests), native_session (command bodies as `async fn(access: impl FnOnce() -> Result<HostUse, String>, ..)`), native_upload (Uploads + begin/chunk/end bodies), quit (inspection, decision_row), startup (Readiness/Delivery), client_metadata, main_failure (+ generated contract). No tauri/GPUI type.
- Backend: `Backend::new(Arc<dyn BackendShell>, tokio::runtime::Handle, Paths)`; `acquire()`, `state()`. `BackendShell::{backend_state, reset_requests}` replace the AppHandle callbacks. `HostUse::blocking` → `runtime.spawn(offthread::blocking(..))` (eager, Err on panic, worker marked foreign); same for reset and profile prepare. `HostUse::runtime()`.
- desktop/: backend.rs = TauriShell + `new(app, paths)` + `access`/`close`; native_session/native_upload = thin Tauri commands (trusted check first, then core body with `|| backend::access(&webview)`); quit/renderer_startup re-use core; main.rs `use desktop_core::{main_failure, client_metadata}`. native_documents' trust check and startup_recovery (Windows dialogs) stay.
- tools: thread-policy.mjs scans desktop-core/src (count 213 → 210: the three backend.rs spawn_blocking sites are now offthread; baseline untouched); desktop-main-failure.mjs targets desktop-core/src/main_failure_contract.rs; electron-cleanup.mjs pins `crate::file_drag::reset(&self.0);`.
- Tests: desktop-core 16 passed / 5 ignored (Windows-only lifecycle comparisons); desktop 68/2; before the move desktop 80/7 with the same names. New: native_session_tests (command order without a Host: validation before admission vs admission first, uploads), backend `the_shell_hears_state_changes_and_resets_requests_on_teardown`. port.test 571 pass / 0 fail; thread-policy 210 (≤ 216).
- Mutants (core): M1 fork admits before parsing, M2 no reset, M3 no state report, M5 close keeps shell, M6 chunk admits before validating, M7 cancel calls access twice: all caught (M4 lazy blocking dropped: not expressible with a JoinHandle).
- GPT `reviews/desktop-core.out`: no BLOCKER; SF version file location (commented). Windows-only desktop code not compiled here (see cross checks).
- Shared+both patches = farm byte for byte (checked in a scratch copy); both `git apply --check -p1` clean on shared after spike-B10b/B9.
- adapter-map.json (integrator): entries naming desktop/src/{backend,native_session,native_upload,quit,renderer_startup,main_failure,main_failure_contract,host_thread,client_metadata}.rs now partly live in desktop-core/src/ (same file names); port.test does not check them.

### gpui-spike on desktop-core
- `src/host.rs`: SpikeHost now owns a 2-worker tokio runtime and a `desktop_core::Backend` (real profile prepare + mount, as Tauri); call/create/prompt go through `desktop_core::native_session`; follow = `HostUse::spawn` + local pump; shutdown = `Backend::close` then runtime shutdown. `--home` sets DSH_HOME (plugins read it from the process env, as in Tauri); the headless fixtures serialize on a lock and set it.
- Cargo.toml: `desktop-core`/`ported-runtime` from `../gpui-core/...` until desktop-core lands; then `../../dsh-rust-port/{desktop-core,runtime}` (Cargo.lock does not change: path deps). Note port-ci builds gpui-spike with `--locked` from the checks branch: switch the paths before running CI. rust-toolchain.toml = the product's file; tokio gains rt-multi-thread.
- Found: teardown drains admissions, and a GPUI task parked mid-request keeps its HostUse; a shutdown that blocks the GPUI thread hangs. Tests now shut down on another thread while GPUI keeps running. Step 2 must do the same for quit: GPUI waits only `SHUTDOWN_TIMEOUT` (200 ms) for `on_app_quit` futures, so quit must close the Backend first (own quit action) and then `cx.quit()`.
- Results: lib 2/0, shell_headless 2/0 (3 runs), frames_probe 1/0 (real turn, 안녕 hello, list).

### Cross checks (1.100.1, `--keep-going`, logs `gpui-core/work/gpui-core/cross/`)
- No Rust compile error in any crate that was reached, for either target. All stops are build scripts needing a C/C++ toolchain, SDK or sysroot:
  - Windows msvc (runtime, desktop-core, spike): libsqlite3-sys, zstd-sys, aws-lc-sys (cl.exe), ported-runtime build.rs (MSVC C++ raster codec); spike also `gpui` (embed-resource needs rc.exe for its manifest), so gpui_platform_windows / gpui_renderer_d3d11 / the spike itself are not reached. Checked: windows, windows-sys, webview2-com, accesskit_windows, gpui_* utility crates, ~180-350 units.
  - Linux gnu (runtime, desktop-core): same three C libs + ported-runtime (no x86_64-linux-gnu-g++); spike also the GTK/WebKit -sys crates (glib, gio, gobject, gdk, gdk-pixbuf, atk, pango, cairo, javascriptcore, soup3: pkg-config). gpui_platform_linux and gpui_platform checked.
  - desktop-core itself, runtime and gpui-spike are therefore not type-checked for those targets here; PC #3 (msvc) and a Linux machine/CI (port-ci.yml) are the places.
- Wayland webview islands: options and recommendation in gpui-migration.md §11 (XWayland mode for inline islands; detached top-level windows on Wayland-only; WPE offscreen later).
