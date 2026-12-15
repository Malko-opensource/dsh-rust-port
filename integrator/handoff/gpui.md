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

## 2026-12-15 (new Mac) — step 2, first slice: desktop-gpui shell frame (gpui2)

Brief: integrator/briefs/round-f.md "gpui2"; plan gpui-migration.md §6 step 2, §7, §10, §11.
Farm: `dsh-rust-port-checks/gpui2/work` (runtime/, desktop-core/, desktop/, tools/ copied from shared a5baaaca; node_modules is a symlink to shared's, package.json copied, for runtime/build.rs). Build dir `~/dsh-build/gpui2` (keep for the next step-2 slices). Farm-only helpers (not in the patch): `gpui2/seed` (`gpui2-seed HOME` seeds a profile; `gpui2-shot HOME OUT` runs the real macOS app, saves frames with `Window::render_to_image`, then does a system-initiated quit and prints whether the Backend closed), `gpui2/linuxcheck` (type-checks platform/linux.rs's backend choice for x86_64-unknown-linux-gnu), `gpui2/mut/run.py` (mutants), `gpui2/mkpatch.sh`.

### What landed in integrator/gpui2.patch (desktop-gpui/ + port-ci.yml step)
- Toolkit-free: `host.rs` ShellHost over desktop_core::Backend (mount, session/list|create|prompt, `$events` / `session/control` / `session/follow` / Workspace feed pumped to tokio channels from host-thread local tasks, workspace/create, quit roster row, shutdown variants). Every request runs as a task on the shell's tokio runtime (`on_runtime`): GPUI only awaits the JoinHandle, so no UI task ever holds a Host admission. `model/`: sidebar (tree.ts deriveGroups + ordering + a live SessionList: list pull, api-session/added|removed|status|activity, control `title`/`sessionListMetadata`, pull replay log), workspaces feed fold, picker rules + path suffixes, text search (fuzzysort tier approximated), settings ledger/shell, dock tab ops, quit phase machine. `platform/`: single instance (lock + Unix socket, bounded readers; Windows stub), linux (§11 backend choice, XWayland mode, `init_gtk`, `GlibPump`).
- GPUI: `ui/app.rs` (QuitMode::Explicit; Quit → roster inspection → Windows confirm → windows removed → Backend closes on its own thread while GPUI runs → `cx.quit()`; close that cannot start → window restored; system-initiated quit → `on_app_quit` fallback closes in its future after GPUI dropped the windows, bounded 5 s; menus; single-instance activations; on_reopen), `ui/shell.rs` + `views.rs` (sidebar, dock, picker popover + native folder dialog + folder-error dialog, Settings modal; AccessKit roles/labels everywhere), `ui/text_input.rs` (spike composer generalised).
- port-ci.yml: step "desktop-gpui tests" (`cargo test --manifest-path desktop-gpui/Cargo.toml --locked --no-fail-fast`) and the debug binary in the artifacts. Not run.

### Results
- `cargo-q.sh test --offline` in desktop-gpui: lib 54 passed, shell_headless 4 passed (3 runs clean). desktop-core 16 passed / 5 ignored (unchanged crate).
- Mutants 14/14 caught (quit order, close failure, list main-view, blank-first sectioning, picker settle rule, dock neighbour, settings order, picker refocus, single-instance write/canonical path/complete line, pull replay).
- Live macOS: screenshots `gpui2/screenshots/gpui2-{main,picker,settings}.png`; single instance: second launch exits in 25 ms; system-initiated quit with a request in flight: Backend closed = true (false before the runtime-owned requests).
- Linux: crate cross-check stops at GTK/sqlite/zstd/aws-lc -sys build scripts (no pkg-config/sysroot), gpui + gpui_platform_linux checked; `application()` type-checked separately. `init_gtk`/`GlibPump` have no caller until islands land (step 5) — verify on Linux then.
- GPT gpui2: round 1 2 BLOCKER (quit after a close that never ran; blocking fallback deadlock) + 3 SF + NIT → fixed; round 2 BLOCKER (failed close counted as success) → CloseOutcome; failed-but-run teardown still quits (Tauri parity, accepted in round 3); round 3 "No BLOCKER", SF reader-slot leak fixed, SF Linux entry points left open.

### Known differences (this slice)
- Sidebar: no per-Session UI status (pending approval/question, unread/failed marks), no running-subagent counts, no search, no flat / nested-folder modes, no manual drag order or pin/archive actions (pins/archives shown from the registry). Titles come only from the `title` projection; with the loopback model they stay "Untitled".
- Workspace picker: native folder dialog instead of the composed directory-flow slot; no default-Workspace initialisation on first run (onboarding); subsequence-tier ranking differs from fuzzysort inside the tier.
- Settings: navigation only; section content placeholders; Account row only when signed in is modelled but not wired to account/watch; no onboarding coordinator, connection pill, update indicator.
- Dock: one pane, Session tabs only; no splits/floats/drag/undo; conversation placeholder (step 3).
- English copy only; quit confirmation copy shortened to "Quit?" + the original's detail lines (Windows only).

### What the deferred pieces need
- Tray: GPUI 0.3 has no tray API → platform code under desktop-core or a small crate per OS (macOS NSStatusItem via objc2, Windows Shell_NotifyIcon via windows-rs, Linux StatusNotifierItem/libayatana-appindicator); port shell_tray.rs/shell_tray_contract.rs menu semantics (language, show window, quit → the same QuitFlow); tray "quit" must go through `request_quit`.
- Deep links: macOS `cx.on_open_urls` (Info.plist CFBundleURLTypes in a real .app bundle), Windows registry + the single-instance pipe carrying argv (shell_protocol `activates_from_launch` / contract rules), Linux .desktop `x-scheme-handler` + argv through the same socket; the activation channel already carries argv (currently only activates).
- Updates: port the toolkit-free update feed/eligibility/journal/signature/download (desktop/src/update_*) into desktop-core, a GPUI update indicator + mandatory-update window, and quit-for-install through `Backend::stop_for_update` plus QuitFlow (journal QuitRequested as Tauri's begin_stop does).
- Onboarding: welcome window/flow (welcome_flow.rs, welcome_window), the `settings.onboarding` coordinator (one ordered step at a time while the main Session is blank), first-run default Workspace (`workspace_protocol::initialize_default`), credential entry (welcome credentials in desktop-core) — needs a GPUI modal layer and text inputs (TextInput exists).
- Also open: Windows single instance (named mutex + pipe), Windows build on PC #3 / CI run of the new step, a real .app bundle (identity, icon, Info.plist), Linux run (GlibPump, XWayland mode).

#### Integrator correction (2026-12-15): screenshots
In the gpui2 report, `gpui2-main.png`, `gpui2-picker.png` and `gpui2-settings.png` were all the same file: the empty first-start screen.
- The real picker and settings captures were `picker-small.png` and `settings-small.png`. Both now also sit under the gpui2-* names.
- `gpui2-main.png` still shows only the empty first start. Re-capture it with seeded Sessions in the next step-2 slice.

## 2026-12-15 (new Mac) — step 2, second slice: welcome, tray, deep links, updates, Windows single instance (gpui2b)

Brief: integrator/briefs/round-g.md "gpui2b". Farm `gpui2/work` re-synced from shared 705cf60b (runtime/, desktop-core/, desktop/, desktop-gpui/, tools/, port-ci.yml) before any change. Build dir `~/dsh-build/gpui2` (harness builds under `~/dsh-build/gpui2/seed`; keep both for the next slice). Farm-only helpers: `gpui2/mkpatch2b.sh`, `gpui2/mut/run2b.py` (+ `mut2b.log`), `gpui2/seed/src/shot2b.rs` (`gpui2b-shot main|welcome|updates HOME OUT`; it now forces `window.draw` before `render_to_image`: without it a window whose display link stopped returns its FIRST frame — that is why the gpui2 captures were all identical), seed now stores an API key so the seeded profile opens the workspace.

### integrator/gpui2b.patch (31 files, desktop-gpui/ only, `git apply --check -p1` clean on shared)
- Toolkit-free models: `model/welcome.rs` (WelcomePage: pages, key rules, attempt display, copy in DOM order — tested against the original's `tests/expected/welcome/*.expected.txt`), `model/update.rs` (DesktopUpdateState, failure kinds/summaries, presentation, `openUpdatePrompt` decisions, mandatory-update.js `render` as a pure function — tested against `mandatory-update-zh.json`), `model/tray.rs` (Open/separator/Quit in the locale, one-time background notice + marker), `model/deep_link.rs` (only `dsh://open(/)` focuses on open-url; any later launch focuses; focusPrimaryWindow order; Windows registry entries).
- `update/`: policy client (from desktop/src/mandatory_policy.rs; body capped 1 MiB, no redirects), feed check (generic provider, staging id, candidate; check only), eligibility + contracts copied from desktop/src (desktop/ retires), `fixture.rs` loopback responder, source resolution (resources/app-update.yml; policy from resources/package.json or, debug only, `DSH_DESKTOP_MANDATORY_UPDATE_CONFIG`).
- Platform: Windows single instance (named mutex `Local\dsh-gpui-<hash>` + overlapped named pipe, 2 s read bound, 8 readers, first-instance flag, local clients only), Windows tray (Shell_NotifyIconW on a hidden top-level window with its own loop thread, TaskbarCreated), Windows `dsh:` registration (HKCU, release builds or DSH_DESKTOP_DEV_APP=1), `macos/Info.plist` (CFBundleURLTypes dsh) + `macos/bundle.sh` (lost exec bit through diff: `chmod +x` after applying).
- GPUI: app start = mount → welcome facts → welcome window or workspace; locale from the preference/system; tray on Windows; update checks; `focus_primary`/`route`; macOS `on_open_urls` through a channel; menu "Check for Updates…"; main window close hides (Windows: HWND SW_HIDE after the one-time notice; macOS: app hide; Linux: closes, recreated on focus); welcome window (masked key input), update indicator in the sidebar footer, mandatory screen as an occluding overlay over the main/welcome window.
- Cargo.toml: reqwest =0.13.5, semver =1.0.28, yaml-rust2 =0.11.1, tempfile, sys-locale 0.3; Windows: windows-sys 0.61 (features listed in the file), raw-window-handle 0.6. All already in the lock/offline cache; Cargo.lock updated offline.

### Results
- desktop-gpui `cargo-q.sh test --offline`: lib 87 passed / 1 ignored (Windows-only eligibility comparison), flows_headless 4, shell_headless 4. desktop-core: 16 passed / 5 ignored (unchanged).
- Windows: `check --target x86_64-pc-windows-msvc --lib --tests` of desktop-gpui with the fake MSVC tools (wincheck2/.fakecc incl. llvm-rc) passes, 0 warnings from desktop-gpui — the first time gpui_platform_windows / d3d11 / desktop-gpui were reached. Not run on Windows (Windows single-instance test included for PC #3/CI).
- Mutants: 18 tried, 18 caught (N14 survived first; test now asserts one window after entering).
- Live macOS deep link (bundle-local): a test bundle declaring only the test scheme `dsh-gpui2b-test` was launched with `open -a`; `open -a DSH.app dsh://open` → open-url → Focus/Main, `dsh://other` → Ignore, a second launch with args handed over in 26 ms → Focus/Main (DSH_GPUI_TRACE log `gpui2/bundle-test/app.log`). LaunchServices never held a `dsh:` claim before, during or after; the test scheme was unregistered with `lsregister -u` and the bundle deleted.
- Screenshots (`gpui2/screenshots`): gpui2-main.png 0b58ec0e122e25d77e591aba11aa04f2 (seeded: 2 Workspaces, 3 Sessions), gpui2b-welcome.png 5debfe1a16075370ff051a3465506d73, gpui2b-welcome-key.png 6f8921e5d467c2d419bf38f552a77daf (rejected key error), gpui2b-update.png 658b61d76e89ef808424308f22fd76fd (indicator for 9.0.0 from the fixture feed), gpui2b-mandatory.png 91e99e8f2d0ea52342c725c891faf031 (blocking screen from the fixture policy). All distinct; viewed.
- GPT gpui2b: round 1 3 BLOCKER (close destroyed the window; stale policy answer could clear a block; pipe event not reset between reads) + SF (TaskbarCreated on a message-only window) → all fixed; round 2 "No BLOCKER", SF unbounded policy body + double main-window open → fixed, NIT comment → fixed.
- Runtime finding (not this area): saving an API key (`WelcomeHost::save`) makes `credentials::local`'s refresh thread call `notify_updated` → `Context::listeners` off the host thread; debug builds panic on `dsh-credentials-local` (plugin_host/events.rs:45 host-thread assert). The save itself completes.

### Known differences
- Sign-in: no account sign-in service (as the Tauri port) — Sign in shows the failure page with retry/API key; no session-expired notice; no first-run default Workspace.
- Updates: download/verify/install not ported (Download reports a download failure); no "Checking for updates…" box during a manual check (GPUI cannot dismiss a native box); policy checks are not coalesced (stale answers dropped instead); no test-environment (feishu) policy sign-in; no update journal/schedule; sources live under the profile's resources dir until packaging exists.
- Tray: Windows only (as the original); no tray icon asset yet (tray.ico next to the exe, else the system icon); menu not relabelled on a locale change (no locale switch in the shell yet).
- Close: Linux closes and recreates the main window (no hide in GPUI 0.3); macOS hides the app rather than one window.
- Deep links: Linux registration belongs to packaging (.desktop x-scheme-handler); Windows registration compiled, not run.
