#!/bin/bash
# Build integrator/wincompile.patch: diff -uN of the farm against the shared tree, a/ b/ labels.
S=$HOME/factory/dsh-rust-port; F=$HOME/factory/dsh-rust-port-checks/wincheck2
out=$HOME/factory/dsh-rust-port-checks/integrator/wincompile.patch; : > "$out"
for f in .github/workflows/port-ci.yml desktop/src/browser_webview2.rs runtime/src/plugins/hmr/urls.rs runtime/src/plugins/agent_loop.rs \
  runtime/src/plugins/ptc/node/process.rs runtime/src/plugins/ptc/node/rpc.rs runtime/src/plugins/ptc/node/tests.rs \
  runtime/src/plugins/ptc/node/worker.rs runtime/src/plugins/ptc/workflow/tests.rs \
  runtime/src/plugins/session_persistence_jsonl.rs runtime/src/session_files.rs runtime/src/startup_entry_audit.rs; do
  diff -uN --label "a/$f" --label "b/$f" "$S/$f" "$F/$f" >> "$out"
done
cd "$S" && git apply --check -p1 "$out" && echo "apply --check OK: $(grep -c '^+++ ' "$out") files, $(wc -l < "$out") lines"
