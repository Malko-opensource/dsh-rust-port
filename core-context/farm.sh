#!/bin/sh
DSH_FACTORY=$(cd "$(dirname "$0")/../.." && pwd -P)  # parent folder of dsh-rust-port and dsh-rust-port-checks
# Re-sync the core-context check crate with the shared crate: symlink every shared entry, keep this
# area's REAL directories (spill, context, skill) and mount agentflow, fs, permissions (tests left out)
# and this area's modules in a copied plugins/mod.rs. Never writes through a symlink.
C=$DSH_FACTORY/dsh-rust-port-checks/core-context; R=$DSH_FACTORY/dsh-rust-port
for e in $R/runtime/*; do n=$(basename $e); [ "$n" = src -o "$n" = target -o "$n" = Cargo.toml -o "$n" = Cargo.lock ] && continue; ln -sfn $e $C/runtime/$n; done
for e in $R/runtime/src/*; do n=$(basename $e); [ "$n" = plugins ] && continue; ln -sfn $e $C/runtime/src/$n; done
for e in $R/runtime/src/plugins/*; do n=$(basename $e); case $n in mod.rs|spill|context|skill|permissions) continue;; esac; ln -sfn $e $C/runtime/src/plugins/$n; done
for f in $C/runtime/src/* $C/runtime/src/plugins/*; do [ -L "$f" ] && [ ! -e "$f" ] && rm "$f"; done
M=$C/runtime/src/plugins/permissions_check
if [ -L "$M" ]; then echo "ERROR: $M is a symlink"; exit 1; fi
mkdir -p "$M"
for f in $R/runtime/src/plugins/permissions/*.rs; do b=$(basename $f); [ $b = mod.rs -o $b = tests.rs ] && continue; ln -sfn $f "$M/$b"; done
grep -v '^mod tests;$' $R/runtime/src/plugins/permissions/mod.rs | grep -v '^#\[cfg(test)\]$' > "$M/mod.rs"
P=$C/runtime/src/plugins/mod.rs
grep -v '^pub mod permissions;$' $R/runtime/src/plugins/mod.rs > $P
for m in agentflow fs spill context skill; do grep -q "^pub mod $m;" $P || perl -0pi -e "s/pub mod agent_loop;/pub mod agent_loop;\npub mod $m;/" $P; done
printf '\n#[path = "'"$DSH_FACTORY"'/dsh-rust-port-checks/core-shell/runtime/src/plugins/shell/mod.rs"]\npub mod shell;\n' >> $P
printf '\n#[path = "permissions_check/mod.rs"]\npub mod permissions;\n' >> $P
rm -f $C/runtime/Cargo.toml $C/runtime/Cargo.lock; cp $R/runtime/Cargo.toml $R/runtime/Cargo.lock $C/runtime/
# build.rs reads ../node_modules, ../package-lock.json and ../tools/raster-native.mjs (copied: it
# resolves its root from its own location).
for n in node_modules package.json package-lock.json; do ln -sfn $R/$n $C/$n; done
mkdir -p $C/tools
for f in $R/tools/*; do n=$(basename $f); [ "$n" = raster-native.mjs ] && continue; ln -sfn $f $C/tools/$n; done
cp $R/tools/raster-native.mjs $C/tools/raster-native.mjs
