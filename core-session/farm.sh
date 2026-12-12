#!/bin/sh
DSH_FACTORY=$(cd "$(dirname "$0")/../.." && pwd -P)  # parent folder of dsh-rust-port and dsh-rust-port-checks
# Symlink farm of the shared runtime with plugins/mod.rs patched to mount session (and fs, which working-directory injects).
C=$DSH_FACTORY/dsh-rust-port-checks/core-session; R=$DSH_FACTORY/dsh-rust-port
for e in $R/runtime/*; do n=$(basename $e); [ "$n" = src -o "$n" = target -o "$n" = Cargo.toml -o "$n" = Cargo.lock ] && continue; ln -sfn $e $C/runtime/$n; done
for e in $R/runtime/src/*; do n=$(basename $e); [ "$n" = plugins -o "$n" = experimental ] && continue; ln -sfn $e $C/runtime/src/$n; done
for e in $R/runtime/src/plugins/*; do n=$(basename $e); [ "$n" = mod.rs ] && continue; ln -sfn $e $C/runtime/src/plugins/$n; done
for f in $C/runtime/src/* $C/runtime/src/plugins/*; do [ -L "$f" ] && [ ! -e "$f" ] && rm "$f"; done
perl -0pe 's/pub mod agent_loop;/pub mod agent_loop;\npub mod fs;\npub mod session;/; s/(    if let Some\(plugin\) = interim::plugin\(name\))/    if let Some(plugin) = fs::plugin(name) {\n        return Some(plugin);\n    }\n    if let Some(plugin) = session::plugin(name) {\n        return Some(plugin);\n    }\n$1/' $R/runtime/src/plugins/mod.rs > $C/runtime/src/plugins/mod.rs
# fs uses the permissions worker's module, not yet in the shared crate (as core-fs/farm.sh does).
grep -q "^pub mod permissions;" $C/runtime/src/plugins/mod.rs || perl -0pi -e 's/pub mod fs;/pub mod fs;\n#[path = "\/Volumes\/Backup\/dsh-rust-port-checks\/core-permissions\/runtime\/src\/plugins\/permissions\/mod.rs"]\npub mod permissions;/' $C/runtime/src/plugins/mod.rs
# Cargo manifest from core-fs: its fs needs crates (notify) the shared manifest lacks yet.
cp $DSH_FACTORY/dsh-rust-port-checks/core-fs/runtime/Cargo.toml $DSH_FACTORY/dsh-rust-port-checks/core-fs/runtime/Cargo.lock $C/runtime/
grep -q '^pub mod session;' $C/runtime/src/plugins/mod.rs || echo "WARN: session mod line not inserted"
grep -q 'session::plugin(name)' $C/runtime/src/plugins/mod.rs || echo "WARN: session chain entry not inserted"
# build.rs reads ../tools, ../node_modules and ../package-lock.json.
mkdir -p $C/tools; for e in $R/tools/*; do ln -sfn $e $C/tools/$(basename $e); done
# raster-native.mjs resolves its root from its own (real) path: it must be a copy.
rm -f $C/tools/raster-native.mjs; cp $R/tools/raster-native.mjs $C/tools/
for n in node_modules package.json package-lock.json; do ln -sfn $R/$n $C/$n; done
# Other workers' in-progress test modules that do not compile yet are replaced by
# empty files here (check crate only): experimental/inspector/tests.rs and ingest_tests.rs.
rm -f $C/runtime/src/experimental; mkdir -p $C/runtime/src/experimental/inspector
for e in $R/runtime/src/experimental/*; do n=$(basename $e); [ "$n" = inspector ] && continue; ln -sfn $e $C/runtime/src/experimental/$n; done
for e in $R/runtime/src/experimental/inspector/*; do ln -sfn $e $C/runtime/src/experimental/inspector/$(basename $e); done
for t in tests.rs ingest_tests.rs; do rm -f $C/runtime/src/experimental/inspector/$t; : > $C/runtime/src/experimental/inspector/$t; done
# fs now uses the shell worker's module too (as core-fs does).
grep -q "^pub mod shell;" $C/runtime/src/plugins/mod.rs || perl -0pi -e 's/pub mod fs;/pub mod fs;\n#[path = "\/Volumes\/Backup\/dsh-rust-port-checks\/core-shell\/runtime\/src\/plugins\/shell\/mod.rs"]\npub mod shell;/' $C/runtime/src/plugins/mod.rs
sh $C/farm-mod.sh
