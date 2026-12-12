#!/bin/sh
DSH_FACTORY=$(cd "$(dirname "$0")/../.." && pwd -P)  # parent folder of dsh-rust-port and dsh-rust-port-checks
# Symlink farm of the shared runtime for the thread-policy worker.
# Private files (private/*.rs, clippy.toml) are copied on top; lib.rs and sdk_cli.rs are
# patched copies of the shared ones. `./farm.sh spine` also copies the spine's files
# (plugin_host/, plugins/agent_loop.rs, plugins/session_persistence_jsonl.rs, sqlite_sessions/)
# and applies integrator/thread-policy/spine.patch to them.
C=$DSH_FACTORY/dsh-rust-port-checks/thread-policy; R=$DSH_FACTORY/dsh-rust-port
P=$DSH_FACTORY/dsh-rust-port-checks/integrator/thread-policy/spine.patch
for e in $R/runtime/*; do n=$(basename $e); [ "$n" = src -o "$n" = target -o "$n" = Cargo.toml -o "$n" = Cargo.lock -o "$n" = clippy.toml ] && continue; ln -sfn $e $C/runtime/$n; done
cp $R/runtime/Cargo.toml $R/runtime/Cargo.lock $C/runtime/
cp $R/tools/raster-native.mjs $C/tools/raster-native.mjs  # build.rs runs it; a symlink fails its main-module check
cp $C/private/clippy.toml $C/runtime/clippy.toml
for d in plugin_host sqlite_sessions plugins; do [ -d $C/runtime/src/$d ] && [ ! -L $C/runtime/src/$d ] && rm -rf $C/runtime/src/$d; done
for e in $R/runtime/src/*; do n=$(basename $e); case $n in lib.rs|sdk_cli.rs|host_thread.rs|mailbox.rs|offthread.rs) continue;; esac; ln -sfn $e $C/runtime/src/$n; done
for n in host_thread.rs mailbox.rs offthread.rs; do rm -f $C/runtime/src/$n; cp $C/private/$n $C/runtime/src/$n; done
for f in $C/runtime/src/*; do [ -L "$f" ] && [ ! -e "$f" ] && rm "$f"; done
cp $R/runtime/src/lib.rs $C/runtime/src/lib.rs
grep -q '^pub mod host_thread;' $C/runtime/src/lib.rs || printf 'pub mod host_thread;\npub mod mailbox;\npub mod offthread;\n' >> $C/runtime/src/lib.rs
cp $R/runtime/src/sdk_cli.rs $C/runtime/src/sdk_cli.rs
grep -q 'host_thread::enter' $C/runtime/src/sdk_cli.rs || perl -0pi -e 's/(    let runtime = tokio::runtime::Builder::new_current_thread\(\)\n(?:.*\n){2}.*\?;\n)/    \/\/ thread-policy: allow(runtime, block_on) the main runtime: its block_on is the single loop.\n$1    \/\/ Host state is touched only on this thread (thread policy, layer D).\n    crate::host_thread::enter();\n/' $C/runtime/src/sdk_cli.rs
grep -q 'host_thread::enter' $C/runtime/src/sdk_cli.rs || echo "WARN: enter() not inserted"
if [ "$1" = spine ]; then
  rm $C/runtime/src/plugin_host $C/runtime/src/sqlite_sessions $C/runtime/src/plugins
  cp -R $R/runtime/src/plugin_host $R/runtime/src/sqlite_sessions $C/runtime/src/
  mkdir $C/runtime/src/plugins
  for e in $R/runtime/src/plugins/*; do ln -sfn $e $C/runtime/src/plugins/$(basename $e); done
  for n in agent_loop.rs session_persistence_jsonl.rs; do rm $C/runtime/src/plugins/$n; cp $R/runtime/src/plugins/$n $C/runtime/src/plugins/; done
  (cd $C && patch -p1 --no-backup-if-mismatch < $P) || echo "WARN: spine patch failed"
fi
# The main runtime is the one sanctioned Builder::new_current_thread + Runtime::block_on (clippy.toml).
grep -q 'allow(clippy::disallowed_methods)' $C/runtime/src/sdk_cli.rs || perl -0pi -e 's/\nfn run\(\n/\n\/\/ thread-policy: the main current_thread runtime and its block_on (the single loop).\n#[allow(clippy::disallowed_methods)]\nfn run(\n/' $C/runtime/src/sdk_cli.rs
grep -q 'allow(clippy::disallowed_methods)' $C/runtime/src/sdk_cli.rs || echo "WARN: sdk_cli allow not inserted"
