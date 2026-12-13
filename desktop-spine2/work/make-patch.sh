#!/bin/bash
# diff -uN of the changed files, shared -> farm, with a/ b/ labels.
S=~/factory/dsh-rust-port; F=~/factory/dsh-rust-port-checks/desktop-spine2
OUT=~/factory/dsh-rust-port-checks/integrator/desktop-spine2.patch
: > $OUT
FILES="runtime/src/desktop_account.rs runtime/src/desktop_account_tests.rs runtime/src/desktop_root.rs runtime/src/desktop_root_tests.rs
 runtime/src/desktop_sessions.rs runtime/src/desktop_sessions_tests.rs runtime/src/lib.rs
 runtime/src/live_agents.rs runtime/src/live_agents/owner_prompt.rs runtime/src/live_agents/session_create.rs runtime/src/live_agents/uploaded_files.rs
 runtime/src/plugins/credentials/local.rs runtime/src/plugins/mod.rs
 runtime/src/plugins/session_host/commands.rs runtime/src/plugins/session_host/list.rs runtime/src/plugins/session_host/live_tests.rs runtime/src/plugins/session_host/mod.rs
 runtime/src/sqlite_sessions/buffer.rs runtime/src/schedule_activity/management.rs runtime/src/schedule_activity/destination.rs runtime/src/schedule_activity/delivery.rs runtime/src/schedule_activity/driver.rs
 desktop/src/backend.rs desktop/src/backend_lifecycle_tests.rs desktop/src/native_session.rs desktop/src/native_upload.rs desktop/src/renderer_startup.rs"
for f in $FILES; do
  a=$S/$f; [ -e "$a" ] || a=/dev/null
  diff -uN --label a/$f --label b/$f "$a" "$F/$f" >> $OUT
done
# Every other file must equal shared.
for d in runtime/src desktop/src app/src; do diff -rq -x target -x '*.mutbak' "$S/$d" "$F/$d"; done | while read -r line; do
  hit=0; for f in $FILES; do case "$line" in *"$f"*|*"$(basename $f)"*) hit=1;; esac; done; [ $hit = 0 ] && echo "UNLISTED: $line"; done
cd $S && git apply --check -p1 $OUT && echo "apply --check clean"; grep -c "^+++ " $OUT
