#!/bin/sh
DSH_FACTORY=$(cd "$(dirname "$0")/../.." && pwd -P)  # parent folder of dsh-rust-port and dsh-rust-port-checks
# Symlink farm of the shared runtime. Real files: plugins/web/ (this worker's),
# plugins/mod.rs (copied, patched to mount `web`), Cargo.toml (+ html5ever, approved for this check crate).
C=$DSH_FACTORY/dsh-rust-port-checks/core-web; R=$DSH_FACTORY/dsh-rust-port
mkdir -p $C/runtime/src/plugins $C/runtime/src/experimental
for e in $R/runtime/*; do n=$(basename $e); [ "$n" = src -o "$n" = target -o "$n" = Cargo.toml -o "$n" = Cargo.lock ] && continue; ln -sfn $e $C/runtime/$n; done
for e in $R/runtime/src/*; do n=$(basename $e); [ "$n" = plugins -o "$n" = experimental ] && continue; ln -sfn $e $C/runtime/src/$n; done
for e in $R/runtime/src/plugins/*; do n=$(basename $e); [ "$n" = mod.rs -o "$n" = web ] && continue; ln -sfn $e $C/runtime/src/plugins/$n; done
for f in $C/runtime/src/* $C/runtime/src/plugins/*; do [ -L "$f" ] && [ ! -e "$f" ] && rm "$f"; done
cp $R/runtime/src/plugins/mod.rs $C/runtime/src/plugins/mod.rs
grep -q "^pub mod web;" $C/runtime/src/plugins/mod.rs || perl -0pi -e 's/pub mod session_persistence_jsonl;/pub mod session_persistence_jsonl;\npub mod web;/; s/(    if let Some\(plugin\) = interim::plugin\(name\))/    if let Some(plugin) = web::plugin(name) {\n        return Some(plugin);\n    }\n$1/' $C/runtime/src/plugins/mod.rs
cp $R/runtime/Cargo.toml $R/runtime/Cargo.lock $C/runtime/
grep -q '^html5ever' $C/runtime/Cargo.toml || perl -pi -e 's/^(url = "2")$/$1\nhtml5ever = "=0.40.1"/' $C/runtime/Cargo.toml
mkdir -p $C/tools; for e in $R/tools/*; do ln -sfn $e $C/tools/$(basename $e); done
rm -f $C/tools/raster-native.mjs; cp $R/tools/raster-native.mjs $C/tools/
for n in node_modules package.json package-lock.json; do ln -sfn $R/$n $C/$n; done
rm -rf $C/runtime/src/experimental; mkdir -p $C/runtime/src/experimental
for e in $R/runtime/src/experimental/*; do ln -sfn $e $C/runtime/src/experimental/$(basename $e); done
