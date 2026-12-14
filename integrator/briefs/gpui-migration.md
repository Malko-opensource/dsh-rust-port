# Desktop shell: Tauri + Svelte → GPUI (plan)

User decision (2026-12-14, E-200, final — do not ask again): the desktop UI shell moves from Tauri 2 + Svelte (WebView) to GPUI, the Rust GPU UI library of the Zed editor. Some plugin UIs may still attach as JS in a webview. This replaces design decision S-06 (Tauri 2 + system WebView2, Svelte 5).

## 1. What stays (reused as is)

- `runtime/` entirely: plugin_host, the registries, agent_loop, every ported plugin, session host, desktop_root, desktop_sessions, desktop_account, llm routes, PTC/workflow (Node child), thread policy (host thread + mailbox).
- The gateway layer: plugin_host/gateway.rs (Remote routes), session_host routes (list / page / events / projections / search / observe / control), host_stream (frame sources, projection frames). Today the Svelte app reaches them through Tauri commands and host-stream.js; GPUI calls the same Rust functions directly (no IPC serialisation needed for in-process views; keep the JSON frame contracts for webview islands and tests).
- Platform logic in `desktop/src` that is not window-toolkit specific: backend.rs mount/teardown, host_thread, native_session/native_upload/native_documents, quit roster, schedule, update feed/eligibility/journal/signature/download, operation reports, welcome credentials, client metadata, device info, startup recovery. Move these into a toolkit-free crate (`desktop-core`) before the GPUI shell grows, so both shells can link it during the transition.

## 2. What is replaced

- `desktop/` Tauri pieces: main.rs window/app setup, tauri commands (`native_session::*` command wrappers, `plugin_remote_request`), shell_window / shell_caption / shell_theme / shell_tray / shell_navigation / shell_protocol / shortcut_host / shortcut_ipc, welcome_window and mandatory_update_window, renderer_boot/startup/diagnostics, main_context_menu, file_drag*, the *.js preload/boot files, tauri plugins (single-instance, deep-link) → GPUI equivalents or small platform crates (single instance, deep link, tray: check what GPUI offers; otherwise platform code under desktop-core).
- `app/` (≈1,088 Svelte files, ≈184k lines JS/Svelte): the main shell, sidebar/dock/tabs, session transcript and composer, slots/outlets, guides, workspace picker, settings, every ported client UI package (ui-chat, ui-conversation, ui-tool, action cards, agent team, approval, schedule, …). These are rebuilt as GPUI views, area by area, from the ORIGINAL's React sources (the pinned original stays the reference, as for every other port), using the Svelte port only as a second reference for already-solved behaviour.

## 3. GPUI version pinning

- GPUI is not in the offline cargo cache. Fetching it needs a network install: ask the user once at step 0 (one approval for gpui and its dependency tree).
- Pin: if a usable crates.io release of `gpui` exists, pin it with `=x.y.z`; otherwise a git dependency on the zed repository with `rev = "<commit>"` (never a branch), plus a committed Cargo.lock. Record the commit and the reason in this file. After the first fetch, builds stay `--offline` as now.
- Component layer: decide at step 0 between Zed's own `ui` crate (pulled from the same zed commit) and a third-party component set (e.g. gpui-component, which also wraps wry for webviews). Pin the same way.
- Upgrades are deliberate integrator rounds (bump rev, rebuild, run the UI test suite), never automatic.

## 4. Web-based features: native or webview island

Webview islands use `wry` (0.58.2 is already in the offline cache because Tauri uses it), embedded as a child view in the GPUI window.

| feature | decision | reason |
|---|---|---|
| Built-in browser (desktop/src/browser_*, WebView2 guests, popups, keyboard, failures) | webview island (wry) | it is a browser; the existing guest policy/contracts move over |
| PDF viewing (pdf.js) | webview island first; native later only if needed | pdf.js fidelity, forms, text layer; low value in rewriting |
| Spreadsheet (exceljs / xlsx, the spreadsheet raw-import worker) | data side native Rust where already ported; grid view as webview island first | the editing grid is large; revisit after step 3 |
| Code highlighting (shiki) | native (tree-sitter, as Zed does) | GPUI's text system + tree-sitter is the natural path; shiki needs JS per render |
| Markdown in transcripts | native (pulldown-cmark → GPUI elements) | transcript is the hottest view; must be native for scrolling/selection/IME |
| JS plugin UIs (client plugins, experimental client-ui-*) | webview island with the existing JSON gateway/stream contract | the user's premise; keeps third-party UI possible |
| Office/document previews, forge/office frame forwarding | webview island | same as PDF |

## 5. Platform checks (verify at step 0, then in every step)

- Korean IME: composition (preedit) in the composer and every text input, candidate window position, commit on Enter/Space, no double input, backspace inside composition, macOS (NSTextInputClient) and Windows (TSF/IMM). Zed has had Korean IME bugs before: test early.
- High DPI: mixed-DPI monitors, window move between monitors, text crispness, webview island scaling in sync with GPUI.
- Accessibility: GPUI's screen-reader support (UIA on Windows, NSAccessibility on macOS) is limited or missing. The original Electron app gets accessibility from the browser. This is a known regression risk: measure at step 0 and record as a known difference unless GPUI or an AccessKit bridge covers it.
- Windows: GPUI on Windows (DirectX renderer) — build with the msvc target on PC #3; caption/title bar, snap layouts, tray, single instance, deep links, file drag in and out, clipboard, WebView2 for islands.
- macOS: menu bar, traffic lights, fullscreen, Metal renderer.
- Linux (in scope, user 2026-12-14): Wayland and X11, Korean IME through fcitx5 and ibus (preedit, candidate position, commit), HiDPI scaling (fractional on Wayland), webview islands through WebKitGTK (wry's Linux backend), tray/single instance/deep links (desktop entry + xdg), clipboard (both selections), file drag. Build and test on a Linux machine or VM in step 0 if available, otherwise in step 2 at the latest.

## 6. Steps

0. **Spike (go/no-go)**: a GPUI window in a new `desktop-gpui` crate that mounts the existing runtime/desktop root (backend::mount equivalent), lists Sessions through the session host, shows one Session's transcript (live via the projection/host stream frames) and a composer that sends a prompt through desktop_sessions (loopback model in tests); plus one wry webview island (e.g. the built-in browser page or a JS plugin UI) inside the window. Measure: Korean IME in the composer, HiDPI, accessibility status, Windows build, binary size, cold start. Output: a short report + the pinned versions. User approval for the network fetch is needed first.
1. Extract `desktop-core` (toolkit-free platform logic) from desktop/, keep Tauri building on top of it.
2. Shell frame: window, sidebar, dock/tabs, workspace picker, welcome/onboarding, settings shell, tray/single instance/deep links, update/mandatory update, quit.
3. Conversation: transcript (markdown, tool calls, reasoning, attachments), composer (input triggers, references, model picker, permission presets), approvals, queue edits.
4. Remaining client UI packages area by area (action cards, agent team, schedule, deliverables, plugin manager, …), each with its tests.
5. Webview islands: browser, PDF, spreadsheet, office previews, JS plugin UIs.
6. Parity sweep, Windows PC #3 verification, then retire `desktop/` (Tauri) and `app/` (keep app/ sources archived as reference until the sweep is done).

## 7. Test strategy (replacing the Svelte/vitest UI suites)

- Put every piece of UI logic (state machines, view models, formatting, slot/registration rules, submit machine, input triggers) in plain Rust modules without GPUI types, tested with `cargo test` against values recorded from the ORIGINAL (the same differential method as the runtime ports; the existing ui2-core / primitives parity cases are the case list to port).
- GPUI views: GPUI's test contexts (headless TestAppContext / VisualTestContext) for event-driven tests (click, type, IME composition events, focus), asserting on view-model state and element structure.
- Rendering: a small screenshot set per area compared within tolerance (macOS and Windows separately), only for layout-critical views.
- End to end: the existing desktop backend tests (loopback model) stay; add GPUI-driven flows (create session → prompt → transcript shows reply) headless.
- Webview islands: keep the JSON contract tests; the island's JS keeps its vitest tests.
- The impeccable live screen inspection that S-06 relied on (DevTools/debugging port) does not exist for GPUI: design reviews use screenshots and the GPUI inspector instead.

## 8. When to stop Svelte work

- Now: no new Svelte UI work. Pending Svelte-only integration items (client UI catalog rows, slot-bindings patch, ui2 follow-ups, the 32 unported client/ui-* packages) are frozen and re-planned as GPUI work.
- The existing Svelte app keeps working as the shipped UI until GPUI step 3 reaches parity for the conversation; it is not deleted before step 6.
- Runtime/backend work (spine asks, PTC 10b, subprocess pipe 9, unowned runtime packages) is unaffected and continues when the user resumes it.

## 9. User answers (2026-12-14)

- Step 0 approved, including the one-time network fetch of gpui and its dependencies (then pinned, builds stay offline). A webview for some web screens is enough.
- Linux is in scope (section 5).

## 10. Step 0 spike report (2026-12-14)

Crate `dsh-rust-port-checks/gpui-spike` (path dependency on the shared `runtime/`, shared tree untouched); notes in `integrator/handoff/gpui.md`. Recommendation: **GO**, with the conditions at the end.

### Pinned versions (and why)
- `gpui = "=0.3.0"`, `gpui_platform = "=0.3.0"` (features `font-kit`, `runtime_shaders`) from crates.io — a real release of Zed's GPUI (repository zed-industries/gpui), so no git rev is needed. The 0.3 line splits platforms into `gpui_platform_{macos,windows,linux,...}` and renderers (`gpui_renderer_d3d11`, `gpui_renderer_wgpu` 31.0.1 on Linux); all at 0.3.0 in Cargo.lock. Without `font-kit` the macOS platform renders no text (it warns only in a log).
- No component layer yet. `gpui-component` 0.13.0 depends on a fork (`gpui-pre =0.3.16`), not on `gpui`; mixing would duplicate GPUI. Zed's own `ui` crate is not published (git only, pulls settings/theme). Decision for step 2: plain GPUI + our own small component set, revisit if gpui-component moves to upstream `gpui`.
- `wry = "=0.58.2"` (`os-webview`), `raw-window-handle 0.6.2` — the ones Tauri already uses.
- Toolchain: gpui-macros 0.3.0 needs Rust ≥ 1.100 (`str::trim_prefix`); the spike pins `stable` = 1.100.1 in `rust-toolchain.toml`. The shared runtime builds with 1.100.1 (new warnings only). Step 1 must move the port's toolchain to a named 1.100.x and install its msvc/linux std.
- Cargo.lock: started from desktop/Cargo.lock (runtime/wry versions unchanged), 803 packages; `cargo fetch` fetched every target's tree, so Windows/Linux checks can stay offline once their std is installed.

### What works
- Mount: `SpikeHost` (toolkit-free) mounts the desktop profile as backend::mount does — JSONL store + LiveSqliteSessions with signals, DesktopRoot over them, `ready()`, DesktopSessions + SpineSessionAgents + `sessionController`, SessionHost attached to the root; a partial root keeps owner Sessions off it (GPT round 1). Loopback model registered under `deepseek-official` (no network, no keys).
- Session list (`session/list` unary route), one Session's transcript live from `session/follow` frames (snapshot, events, assistant-stream deltas), composer → `desktop_sessions` create/prompt. Headless GPUI tests (TestAppContext + real host thread) cover the round trip, live deltas, list refresh, two prompts before the first Session exists, Korean composition, accessibility labels.
- Webview island: wry child WKWebView inside the GPUI window, positioned from a GPUI canvas prepaint; its JS calls the Session host through the same JSON packets (`{ok, value}`), read endpoints only. Verified live: `session/list` answered, `session/rename` refused.
- Live run on this Mac: window, Korean text, transcript, island render correctly at Retina 2x.

### Measurements (this Mac: Apple silicon, 10 cores, macOS 27.2)
| item | result |
|---|---|
| Korean IME (composer) | Headless through GPUI's `EntityInputHandler` (the path NSTextInputClient/TSF/text-input reach): 2-set jamo preedit (ㅎ→하→한), commit on next syllable, backspace inside composition, UTF-16 marked ranges, candidate-window anchor (`bounds_for_range`) non-empty, Enter with a still-marked syllable sends once, macOS order (insertText commit then Enter) sends once, no double input. **Not verified**: a real keyboard run with the macOS Korean input source (it is installed here; the live run was not done in this session — manual check: run `GpuiSpike.app`, switch to 두벌식, type 한글 + Enter in the composer and in the island's input, check candidate position and no doubled last syllable). **macOS live: confirmed by the user on a real keyboard with the Korean input source (2026-12-14, "한국어 잘되네").** Windows TSF and Linux fcitx/ibus still to confirm. |
| HiDPI | Retina 2x: crisp text (checked by screenshot); GPUI and the island both use logical pixels (`set_bounds` with LogicalPosition/Size) so they scale together. Mixed-DPI move between monitors not checked (one display). |
| Accessibility | GPUI 0.3.0 has AccessKit built in (`.role()`, `.aria_label/value/selected/placeholder`, `Window::debug_a11y_tree_json`). macOS sees our annotated nodes (AXButton "New session", AXTextField "Prompt"; the headless test asserts the Sessions list, Transcript, Prompt and New session labels, a transcript paragraph's text and the selected row in the AccessKit tree; the composer also sets aria value/placeholder). Only elements given a role are exposed: every view must annotate (a lint/test per area). The composer is a custom element: caret/selection/text-range AX attributes are not provided (VoiceOver can read the value, not navigate characters). Windows UIA via accesskit_windows 0.34 compiled in but not run. Electron-level coverage is NOT automatic: known difference to track per area. |
| Binary size | release `gpui-spike` 50.1 MB, stripped 39.4 MB (runtime + GPUI + wry, macOS arm64). |
| Cold start (release) | window requested 67–115 ms, first frame 114–313 ms (first run 313 ms incl. runtime shader compile), root mounted 156–410 ms, session list shown 160–424 ms after process start. |
| Build time | cold release, no sccache, 418 crates: 2 min 42 s wall (878 s CPU). Incremental release rebuild of the spike crate: ~4 s. Headless tests: < 1 s per run. |
| Windows | Not compiled: the 1.100 toolchain here has no msvc std (`rustup target add x86_64-pc-windows-msvc --toolchain stable` needs a download; 1.99.1's msvc std cannot build gpui-macros). Dependencies are fetched (gpui_platform_windows, gpui_renderer_d3d11, accesskit_windows, webview2 via wry). Check on PC #3 in step 1. |
| Linux | Not compiled (no linux std installed). From sources: GPUI's Linux backends (Wayland + X11, wgpu renderer) are fetched; **wry `build_as_child` supports X11 only — on Wayland a webview island needs `build_gtk` inside a GTK container, which a GPUI (non-GTK) window does not have**, and webkit2gtk needs `gtk::init` + pumping GTK's loop beside GPUI's. fcitx5/ibus preedit and fractional scaling not checked. This is the largest open platform risk. |
| macOS build prerequisite | `metal` shader compiler missing (Xcode present, Metal Toolchain component not downloaded): the spike uses `runtime_shaders`. Release builds should install the Metal Toolchain and drop the feature. |

### Risks
1. Linux webview islands on Wayland (above): options — run islands as separate top-level GTK windows on Wayland, an XWayland-only island mode, or a GTK-hosted overlay; decide before step 5.
2. Accessibility is opt-in per element and the custom text input lacks text-range AX; screen-reader parity with Electron needs explicit work in every area.
3. GPUI 0.x API churn (0.2 → 0.3 moved platforms into separate crates, `open_window` returns a Task); upgrades must stay deliberate rounds.
4. Toolchain bump to ≥ 1.100 for the whole port.
5. Real IME behaviour: macOS confirmed live by the user (2026-12-14); Windows TSF and fcitx/ibus still to be confirmed live.

### What step 1 must extract into `desktop-core` (toolkit-free)
- From backend.rs: `mount` and its helpers `mount_root`, `session_host`, `session_search`, `start_session_events`, `start_schedule_driver`, the `Host` struct and `Paths`; `HostUse`/`HostRef` minus `tauri::async_runtime` (`blocking` → `offthread::blocking`; the Backend's runtime handle → a plain tokio handle or none); `Backend::new/start` minus `AppHandle` (callbacks for `renderer_startup`/`startup_recovery`/`file_drag::reset`/`reset_workspace_requests` become a trait the shell implements); `access()` → a shell-provided accessor.
- host_thread.rs (HostThread, HostOnly, HostJobError) as is.
- From native_session.rs: the command bodies (prompt/create/cancel/select model/queue/fork/rename) as plain async functions over `HostUse` taking/returning the JSON wire types; the Tauri command wrappers stay in desktop/.
- native_upload (`Uploads`, Tauri-coupled in 5 places), native_documents' trust check (WebView-specific → per-shell), client_metadata, startup_recovery/renderer_startup reporting (Tauri-coupled), main_failure.
- The spike's `SpikeHost` API (call/create/prompt/follow/shutdown with mailbox replies and a frame channel) is the shape both shells can call; it is what the GPUI shell needs from desktop-core.

### GO conditions
Step 1 starts with: toolchain 1.100.x + msvc/linux std installed (one small fetch), Metal Toolchain (or keep runtime shaders), a Windows build on PC #3 and a Linux X11/Wayland run of the spike (to settle risk 1), and a live Korean IME pass on macOS.

## 11. Linux Wayland and webview islands (step 1 investigation, 2026-12-14)

Read from the offline sources (wry 0.58.2, gpui_platform_linux 0.3.0, gtk/gdk 0.19, webkit2gtk 3.1); nothing was run on Linux (no machine here).

### The problem, precisely
- wry on Linux is WebKitGTK. `build_as_child` makes an X11 child window (`XCreateSimpleWindow` under the parent's XID, wrapped with `gdk_x11_window_foreign_new_for_display`) and needs GDK's default display to be X11 (`downcast_ref::<X11Display>().unwrap()`, wry `webkitgtk/mod.rs`); its docs: "Only X11 is supported. This method won't work on Wayland." On Wayland wry only offers `build_gtk(container)`, a widget inside a GTK window.
- GPUI owns its Wayland connection and `wl_surface` (its own wayland-client queue, wgpu renderer). GTK opens a second connection. Wayland objects belong to one connection, so a GTK widget can never become a subsurface of GPUI's surface, and a Wayland client cannot place one toplevel relative to another (no global coordinates). Inline embedding across the two toolkits is impossible as they are built today.
- WebKitGTK also needs `gtk::init()` and GLib's main context pumped on the thread that created the webview. GPUI's Linux loop is calloop with no public hook for foreign event sources, so the shell must pump GLib itself (a foreground timer task calling `glib::MainContext::default().iteration(false)` until it returns false, ~every frame while an island exists). This applies to X11 too.
- GPUI 0.3 can choose its backend in code: `gpui_platform_linux::linux_platform(WindowingModes)` / `Application::with_windowing` ("starts windowed in the process's own environment, or headless"; Wayland first, then X11).

### Options
| option | inline island | cost | risks |
|---|---|---|---|
| A. XWayland mode: start GPUI on its X11 backend (`WindowingModes::X11`) when islands are needed and `DISPLAY` is set; GTK forced to X11 too (`gdk::set_allowed_backends("x11")` before `gtk::init`, else wry's X11 downcast panics) | yes, same `build_as_child` + `set_bounds` path as macOS/Windows | small: a startup switch, the GLib pump | no fractional scaling (XWayland integer scale, `GPUI_X11_SCALE_FACTOR`; blurry on 1.25/1.5x), IME through XIM instead of text-input-v3 (fcitx5 XIM is fine; ibus XIM preedit is weaker), no XWayland on some locked-down sessions |
| B. Separate top-level island windows on native Wayland (`build_gtk` in a GTK window, parented to the GPUI window via xdg-foreign `set_parent_of`) | no: a floating window the compositor places | medium: window life tied to the view, focus hand-off, no position sync | fine for the built-in browser and PDF/office previews ("open in window"), poor for panels and JS plugin UIs inside the layout; xdg-foreign support varies (GNOME, KDE yes; some wlroots builds no) |
| C. GTK-hosted island (GPUI inside a GTK window, or GTK widget as subsurface) | would be | not possible without patching GPUI's Wayland platform to render into a GTK-owned surface | a fork of `gpui_platform_linux`; upgrades become merges |
| D. Offscreen web rendering drawn by GPUI: WPE WebKit (`libwpe` + `wpebackend-fdo`, frames exported as dmabuf/EGLImage or SHM) as a texture in the GPUI scene, input/IME forwarded | yes, on Wayland and X11 alike | large: new native deps and bindings (none in the offline cache: a network approval), input, focus, IME, cursor, accessibility forwarding by hand | WebKitGTK itself has no supported offscreen API (`get_snapshot` is a still image); WPE packaging per distro; a11y of the web content lost unless bridged |
| E. No islands on Linux: native renderers per feature (pdfium/mupdf for PDF, browser opens the system browser) | n/a | per feature | JS plugin UIs (the premise for islands) are not covered |

### Recommendation
1. Step 5 ships **A** as the Linux island mode: at startup, if `WAYLAND_DISPLAY` and `DISPLAY` are both set and web islands are enabled (default on), GPUI starts with `WindowingModes::X11` and GTK with the X11 backend; on plain X11 nothing changes. One island implementation for all three OSes. Record the scaling and IME differences as known differences; a setting "Prefer native Wayland (web views open in separate windows)" switches to B.
2. **B** is the fallback on Wayland-only sessions (no XWayland) and under that setting; the island component gets a "detached" presentation for it (the browser and document previews already work as windows).
3. Revisit **D** after the step-6 parity sweep if fractional-scaling blur or XIM quality is reported; it needs a network approval for WPE bindings and is the only route to inline islands on native Wayland. C is rejected (fork of GPUI's platform).
4. Step 2 work that this implies now: the GLib pump in the shell's Linux platform code, the backend choice before `Application::run`, and an island trait with `inline` and `detached` presentations, so the browser/PDF code does not care which one it got.
5. Verify on a real Linux machine (GNOME Wayland with XWayland, KDE, sway; fcitx5 and ibus) before step 5 starts: island bounds and DPI under XWayland, XIM preedit/candidate position, and B's xdg-foreign parenting.
