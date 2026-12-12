#!/bin/sh
DSH_FACTORY=$(cd "$(dirname "$0")/../.." && pwd -P)  # parent folder of dsh-rust-port and dsh-rust-port-checks
# Re-sync the check crate with the shared crate: symlink every shared entry except lib.rs and plugins/mod.rs,
# copy those two, and add this area's `pub mod mcp;` to the copied plugins/mod.rs. The mcp module itself is a
# REAL directory of this check crate (never written through a symlink).
P=$DSH_FACTORY/dsh-rust-port; C=$DSH_FACTORY/dsh-rust-port-checks/core-mcp
mkdir -p $C/runtime/src/plugins
for f in Cargo.lock Cargo.toml build.rs licenses native resources; do [ -e $C/runtime/$f ] || ln -sfn $P/runtime/$f $C/runtime/$f; done
cd $P/runtime/src
for f in *; do [ "$f" = lib.rs -o "$f" = plugins ] && continue; [ -e $C/runtime/src/$f ] || ln -sfn $P/runtime/src/$f $C/runtime/src/$f; done
for f in $C/runtime/src/*; do [ -L "$f" ] && [ ! -e "$f" ] && rm "$f"; done
cp lib.rs $C/runtime/src/lib.rs
cd plugins; for f in *; do [ "$f" = mod.rs ] && continue; [ "$f" = mcp ] && continue; [ "$f" = credentials ] && continue; [ -e $C/runtime/src/plugins/$f ] || ln -sfn $P/runtime/src/plugins/$f $C/runtime/src/plugins/$f; done
for f in $C/runtime/src/plugins/*; do [ -L "$f" ] && [ ! -e "$f" ] && rm "$f"; done
if [ -L $C/runtime/src/plugins/mcp ]; then echo "ERROR: mcp is a symlink"; exit 1; fi
mkdir -p $C/runtime/src/plugins/mcp $C/runtime/src/plugins/credentials
if [ -L $C/runtime/src/plugins/credentials ]; then echo "ERROR: credentials is a symlink"; exit 1; fi
sed 's/^pub mod llm_replay;$/pub mod llm_replay;\npub mod mcp;\npub mod credentials;/' mod.rs > $C/runtime/src/plugins/mod.rs
grep -q '^pub mod mcp;' $C/runtime/src/plugins/mod.rs || echo "WARN: mcp mod line not inserted"
# Mount the ported packages in native() ahead of the captured fallback.
perl -0pi -e 's/\n    captured::plugin\(name\)\n/\n    if let Some(plugin) = credentials::plugin(name) {\n        return Some(plugin);\n    }\n    if let Some(plugin) = mcp::plugin(name) {\n        return Some(plugin);\n    }\n    captured::plugin(name)\n/' $C/runtime/src/plugins/mod.rs
# The build script reads the workspace root (tools/, node_modules/, package-lock.json).
for f in node_modules package-lock.json package.json; do ln -sfn $DSH_FACTORY/dsh-rust-port/$f $DSH_FACTORY/dsh-rust-port-checks/core-mcp/$f; done
# tools/ as a directory of links, with the raster generator copied (it resolves paths from its own location).
C=$DSH_FACTORY/dsh-rust-port-checks/core-mcp; R=$DSH_FACTORY/dsh-rust-port
[ -L $C/tools ] && rm $C/tools; mkdir -p $C/tools; for e in $R/tools/*; do ln -sfn $e $C/tools/$(basename $e); done
rm -f $C/tools/raster-native.mjs; cp $R/tools/raster-native.mjs $C/tools/
