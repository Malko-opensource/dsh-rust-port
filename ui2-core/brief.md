# ui2-core: product hosts for the experimental UI plugins (shared brief)

Product: /Volumes/Backup/dsh-rust-port (Svelte 5). Original (read-only, data only): /Volumes/Backup/atlas-bot/reference/deepseek-harness @ 841f76d. Runnable original install: /Volumes/Backup/dsh-rust-port-checks/original-841f76d. Read /Volumes/Backup/dsh-rust-port-checks/experimental-ui-brief.md first: its conventions (runes, slot system, FactoryOutlet, ForwardSlot, parity tests against the ORIGINAL React component, no blanket normalization) all apply.

## What changed vs the experimental brief
- You may create files ONLY in the folders your task names, plus tests under tools/ui-test/experimental/.
- Product files you may edit are named in your task. Nothing else: never app/src/packaged-module-catalog.js, main.js, tools/*.mjs/json, package*.json, app/src/primitives/**, desktop/**, runtime/**, app/src/experimental/** (unless named).
- Visible behaviour follows the ORIGINAL React component, not the current Svelte. Where the current product differs, write the difference down (file:line, original file:line) in your report, and follow the original.
- No git commands that change state. No network. No Windows execution.

## Baseline rule (product UI suite)
/Volumes/Backup/dsh-rust-port-checks/ui2-core/baseline.txt lists every product UI test as passed/failed/skipped BEFORE these edits (`npx vitest run --config tools/ui-test/vitest.config.mjs`, run from the product root). After your edits, every test listed `passed` there must still pass. Known flaky: tools/ui-test/ports.test.js "runs the workspace folder flow through the desktop IPC contract, including error and retry" (timeout under load). Run the files that touch what you changed, e.g. `npx vitest run --config tools/ui-test/vitest.config.mjs tools/ui-test/ports.test.js tools/ui-test/workspace-browser.test.js ...` (grep the test folder for the component names you edit) and compare with baseline.txt.

## Shared facts
- Session scope: app/src/session-scope/index.js is a faithful port of ui-session/src/client/index.ts (UiSession, apply, inject ['sessions','slots','remoteAccess']); it installs `slots.installScope('session', adapter)`. Its test (tools/ui-test/experimental/session-scope.test.js) replays the original spec, 26/26. Product has NO `sessions` service yet (the session controller client is not ported), so in the running product no session scope adapter is installed. In tests, use the bench from session-scope.test.js (createSessionsBench) plus the real UiSession/apply to get real session bindings.
- Factories with any non-root child require `host.scope('session')` (slot-bindings.js factoryKit). A ForwardSlot/SlotEntry rendered with an explicit binding (slotEnvironment context, see SidebarTab.svelte + sidebar-session-host.js:63-66 for the hand-built binding shape) does NOT need the adapter.
- Compile check: `node /Volumes/Backup/dsh-rust-port-checks/svelte-check.mjs <dirs or files>` must report 0 problems for every .svelte you touch.
- Experimental test run: `npx vitest run --config tools/ui-test/experimental/vitest.config.mjs <files>`.

## Report (under 30 lines, as your final message)
Files created/changed (paths), what is ported vs blocked (by name), each original-vs-product difference you followed, test counts (new tests; baseline comparison: list any baseline-passed test that now fails = must be zero), svelte-check result, and catalog rows the integrator must add (package name, owner path, entry export) if your plugin needs loading.
