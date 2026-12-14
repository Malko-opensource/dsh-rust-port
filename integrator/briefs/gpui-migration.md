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
