#!/bin/sh
DSH_FACTORY=$(cd "$(dirname "$0")/../.." && pwd -P)  # parent folder of dsh-rust-port and dsh-rust-port-checks
# Rebuild the symlink farm of the shared runtime with plugins/mod.rs patched to mount agentflow.
C=$DSH_FACTORY/dsh-rust-port-checks/core-agentflow; R=$DSH_FACTORY/dsh-rust-port
for e in $R/runtime/src/*; do n=$(basename $e); [ "$n" = plugins ] && continue; ln -sfn $e $C/runtime/src/$n; done
for e in $R/runtime/src/plugins/*; do n=$(basename $e); [ "$n" = mod.rs ] && continue; ln -sfn $e $C/runtime/src/plugins/$n; done
perl -0pe 's/pub mod agent_loop;/pub mod agent_loop;\npub mod agentflow;/; s/(    if let Some\(plugin\) = interim::plugin\(name\))/    if let Some(plugin) = agentflow::plugin(name) {\n        return Some(plugin);\n    }\n$1/' $R/runtime/src/plugins/mod.rs > $C/runtime/src/plugins/mod.rs
cp $R/runtime/Cargo.toml $R/runtime/Cargo.lock $C/runtime/
for f in $R/tools/*; do n=$(basename $f); [ "$n" = raster-native.mjs ] && continue; ln -sfn $f $C/tools/$n; done
cp $R/tools/raster-native.mjs $C/tools/raster-native.mjs
