#!/bin/bash
# diff -uN of the changed files, shared -> farm, with a/ b/ labels.
S=~/factory/dsh-rust-port; F=~/factory/dsh-rust-port-checks/desktop-spine
OUT=~/factory/dsh-rust-port-checks/integrator/desktop-spine.patch
: > $OUT
for f in desktop/src/bin/dsh.rs desktop/src/main.rs desktop/src/backend.rs desktop/src/native_session.rs desktop/src/host_thread.rs desktop/src/host_thread_tests.rs desktop/src/backend_lifecycle_tests.rs \
  runtime/src/lib.rs runtime/src/desktop_root.rs runtime/src/desktop_root_tests.rs runtime/src/desktop_profile.rs runtime/src/sdk_cli/profile.rs runtime/src/plugins/session_persistence_jsonl.rs runtime/src/launch_environment.rs runtime/src/plugins/session_host/search.rs \
  app/src/host-stream.js app/src/host-stream-iterator.js; do
  a=$S/$f; [ -e "$a" ] || a=/dev/null
  diff -uN --label a/$f --label b/$f "$a" "$F/$f" >> $OUT
done
# Every other file must equal shared.
for d in runtime/src desktop/src app/src; do diff -rq -x target "$S/$d" "$F/$d"; done | grep -v -E "desktop/src/(bin/dsh|main|backend|native_session|host_thread|host_thread_tests|backend_lifecycle_tests)\.rs|runtime/src/(lib|desktop_root|desktop_root_tests|desktop_profile|launch_environment)\.rs|sdk_cli/profile.rs|session_host/search.rs|session_persistence_jsonl.rs|app/src/host-stream" 
cd $S && git apply --check -p1 $OUT && echo "apply --check clean"; grep -c "^+++ " $OUT
