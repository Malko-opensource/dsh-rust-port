#!/bin/sh
DSH_FACTORY=$(cd "$(dirname "$0")/../.." && pwd -P)  # parent folder of dsh-rust-port and dsh-rust-port-checks
# Symlink farm of the shared runtime. Real files: sdk_cli/server.rs and sdk_cli/server/ (this worker's),
# plugins/mod.rs (patched to mount fs + session + permissions, as core-session's farm does).
C=$DSH_FACTORY/dsh-rust-port-checks/core-sdk-server; R=$DSH_FACTORY/dsh-rust-port
for e in $R/runtime/*; do n=$(basename $e); [ "$n" = src -o "$n" = target -o "$n" = Cargo.toml -o "$n" = Cargo.lock ] && continue; ln -sfn $e $C/runtime/$n; done
for e in $R/runtime/src/*; do n=$(basename $e); [ "$n" = plugins -o "$n" = experimental -o "$n" = sdk_cli ] && continue; ln -sfn $e $C/runtime/src/$n; done
for e in $R/runtime/src/plugins/*; do n=$(basename $e); [ "$n" = mod.rs ] && continue; ln -sfn $e $C/runtime/src/plugins/$n; done
for e in $R/runtime/src/sdk_cli/*; do n=$(basename $e); [ "$n" = server.rs -o "$n" = server ] && continue; ln -sfn $e $C/runtime/src/sdk_cli/$n; done
for f in $C/runtime/src/* $C/runtime/src/plugins/* $C/runtime/src/sdk_cli/*; do [ -L "$f" ] && [ ! -e "$f" ] && rm "$f"; done
cp $R/runtime/src/plugins/mod.rs $C/runtime/src/plugins/mod.rs
if [ -n "$WITH_SESSION" ]; then
grep -q "^pub mod session;" $C/runtime/src/plugins/mod.rs || perl -0pi -e 's/pub mod agent_loop;/pub mod agent_loop;\npub mod fs;\npub mod session;/; s/(    if let Some\(plugin\) = interim::plugin\(name\))/    if let Some(plugin) = fs::plugin(name) {\n        return Some(plugin);\n    }\n    if let Some(plugin) = session::plugin(name) {\n        return Some(plugin);\n    }\n$1/' $C/runtime/src/plugins/mod.rs
P=$R/runtime/src/plugins/permissions
mkdir -p $C/stubs/permissions; for e in $P/*; do ln -sfn $e $C/stubs/permissions/$(basename $e); done
rm -f $C/stubs/permissions/tests.rs; : > $C/stubs/permissions/tests.rs
grep -q "^pub mod permissions;" $C/runtime/src/plugins/mod.rs || perl -0pi -e 's/pub mod fs;/pub mod fs;\n#[path = "\/Volumes\/Backup\/dsh-rust-port-checks\/core-sdk-server\/stubs\/permissions\/mod.rs"]\npub mod permissions;/' $C/runtime/src/plugins/mod.rs
fi
cp $R/runtime/Cargo.toml $R/runtime/Cargo.lock $C/runtime/
mkdir -p $C/tools; for e in $R/tools/*; do ln -sfn $e $C/tools/$(basename $e); done
rm -f $C/tools/raster-native.mjs; cp $R/tools/raster-native.mjs $C/tools/
for n in node_modules package.json package-lock.json; do ln -sfn $R/$n $C/$n; done
rm -rf $C/runtime/src/experimental; mkdir -p $C/runtime/src/experimental
for e in $R/runtime/src/experimental/*; do ln -sfn $e $C/runtime/src/experimental/$(basename $e); done
