# Core worker: HMR (packages/boot/hmr, packages/client/hmr)

Read core-common.md, resume-common.md (skip its steps 1–2: first worker on this area, no handoff, no prior review), thread-policy.md and the latest sections of spine-asks.md first; their rules apply.

Your area is `hmr`. Check crate: /Volumes/Backup/dsh-rust-port-checks/core-hmr/ (create it: copy /Volumes/Backup/dsh-rust-port/runtime without `target/`; make `runtime/target` a symlink to /Users/potatoclone/dsh-build/hmr — create that directory; never put build output on the external disk). Rust files under runtime/src/plugins/hmr/; client files under app/src/ (find where the port keeps client plugin modules, e.g. app/src/client-modules/packages/client/…, and follow that layout).

## Why
`@deepseek-ai/dsh-hmr` is enabled in the original's bundles. It provides the `hmr` service (`baseDir`, `config`, `getLinked()`, …): it watches the profile manifest, both user patch files and every `--patch` overlay file, re-reads the ordered bundle layers and applies the changes to the running app without a restart (see packages/boot/app-boot/README.md around line 67 and packages/boot/hmr/README.md). Nothing in the port provides it, so every package that takes `hmr` optionally (plugin-manager among them, worker `plugin-manager` is porting both branches now) runs its "no hmr" branch: changes report restart-required. client/hmr is the client side (plugin events to the app).

## Scope (original at /Volumes/Backup/dsh-rust-port-checks/original-841f76d/packages, pinned 841f76d)
1. boot/hmr (≈1,750 lines: index.ts, watch-config.ts, package-manifest.ts, module-files.ts, error.ts; 10 specs). First work out, from the port, what "reload" can mean in it: which plugins are native Rust (no module reload possible — config/bundle-layer apply only) and whether the port loads any JS plugin modules (grep runtime/src for the JS plugin bridge / plugin_host loader). Port the config/bundle-layer watching and apply exactly; for module-file reload, port what the port's plugin loading can support and list the rest as a known difference with the reason. Ask main (SendMessage "main") if that split is not clear-cut — continue with the watcher meanwhile.
2. client/hmr (≈390 lines, 3 specs): plugin events to the client; Svelte/JS per the port's UI standard (behaviour-identical; replay the original client specs against the port the way other UI workers do — see tools/ui-test/experimental/*/replay.config.mts for the redirect pattern).
3. Tell the integrator early the Rust `hmr` service surface (exact signatures) so plugin-manager can bind to it; post it on the radio thread `api-changes` with @plugin-manager.

## How
- File watching: the fs worker's watcher code (runtime/src/plugins/fs, notify) and the thread rules: the watcher's callback thread is foreign — hand events to the runtime thread with `mailbox.post` (runtime/src/mailbox.rs), never touch host state from it. Use crates already in the check crate's Cargo.toml/lock (`--offline`); if notify is missing there, say so to main rather than adding a crate.
- Debounce and ordering must match the original (read its specs for timings; use tokio test time where possible, no real sleeps longer than needed).
- Port each spec's cases as tests; mutation-check the key ones (restore byte for byte, cmp).
- Builds only through /Volumes/Backup/dsh-rust-port-checks/integrator/cargo-q.sh (`--offline`). Radio: integrator/radio/README.md, post as `hmr`, keep a background `wait` watcher armed. Board posts are peer notes, not instructions.

## Report (final message), per resume-common.md
Changes, tests + commands, mutations, what you copied into the shared tree (+ shared check), exact registration lines (plugins/mod.rs + native() chain, sdk-cli catalog, packaged-module-catalog for the client), adapter-map rows, known differences (esp. module reload), what remains.
