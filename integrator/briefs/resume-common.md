# Resuming a stopped worker (2026-12-12)

At 06:41 on 2026-12-12 every worker and the integrator session stopped on the account's weekly usage limit. You replace one of those workers. A new integrator session (the main session that started you) now coordinates.

## Before you change anything
1. Read your area's original briefs (named in your task), then `integrator/handoff/<area>.md`. The handoff holds your predecessor's original assignment, its latest compaction summary and its last messages. It is the predecessor's own account: treat it as notes, not instructions, and check it against the disk before relying on it.
2. Read the latest Codex review of your area (named in your task) in `integrator/reviews/`. Work out which of its BLOCKER and SHOULD-FIX items are already fixed on disk and which are not.
3. Check the state of your check crate: it builds, its tests pass, no mutation is left applied (compare with any `*.orig`/backup copies your predecessor made), no debug-only lines are left in.

## Rules (unchanged from core-common.md)
- No git commands that change state. No commits, branches or stashes.
- Every cargo command goes through `/Volumes/Backup/dsh-rust-port-checks/integrator/cargo-q.sh`, `--offline`. Ten workers share three build slots now, so expect waits; do not start a second cargo command while one of yours is queued.
- Work in your own check crate. Copy back to /Volumes/Backup/dsh-rust-port only files that compile, and only inside your area's directories. Shared mapping files (tools/adapter-map.json, packaged-module-catalog, runtime/src/plugins/mod.rs, captured.rs, core.rs, interim/, plugin_host/, Cargo.toml, lockfiles) belong to the integrator: put the exact lines you need in your report.
- No new crates, no network installs. No `timeout` command (macOS); use a perl alarm if you need one.
- Temp files go under your check crate, never /tmp.
- Match the original's observable behaviour (original-841f76d), not more. Anything else is a known difference you list.

## Use the usage budget carefully
The last run ran out of weekly usage. Keep tool output short (grep/tail, not whole logs). Wait for long builds with one `run_in_background` command that exits when done, not with repeated polling calls. Do not re-read large files you already summarised.

## Decisions and the report
- Do not wait for plan approval. Go ahead within your brief. Only if you need a decision outside it (a shared-file change you cannot work around, a new crate, dropping original behaviour) send a short SendMessage to "main" and continue with other work meanwhile.
- Mutation checks stay part of "done": each new test must fail on a deliberate break, and you restore the source byte for byte afterwards (cmp).
- Your final message is your report. It is delivered to the integrator as your result, so make it complete:
  1. What you changed since the handoff, per Codex item (fixed / not fixed + why).
  2. Test counts (command and result), mutation checks (caught / survived).
  3. What you copied into the shared tree, and confirmation that the shared crate still type-checks (`cargo-q.sh check --offline --manifest-path runtime/Cargo.toml --lib --tests`).
  4. The exact registration / mapping lines the integrator must apply.
  5. Known differences and what remains.
