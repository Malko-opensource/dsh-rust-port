#!/bin/sh
DSH_FACTORY=$(cd "$(dirname "$0")/../.." && pwd -P)  # parent folder of dsh-rust-port and dsh-rust-port-checks
# Symlink farm of the shared runtime; plugins/mod.rs patched to mount session_host,
# host_stream/ replaced by this worker's copy (work in progress).
C=$DSH_FACTORY/dsh-rust-port-checks/core-session-host; R=$DSH_FACTORY/dsh-rust-port
for e in $R/runtime/*; do n=$(basename $e); [ "$n" = src -o "$n" = target -o "$n" = Cargo.toml -o "$n" = Cargo.lock ] && continue; ln -sfn $e $C/runtime/$n; done
for e in $R/runtime/src/*; do n=$(basename $e); [ "$n" = plugins ] && continue
  # A real directory here holds overrides: add missing shared entries instead of nesting a link inside it.
  if [ -d $C/runtime/src/$n ] && [ ! -L $C/runtime/src/$n ]; then for s in $e/*; do [ -e $C/runtime/src/$n/$(basename $s) ] || ln -sfn $s $C/runtime/src/$n/$(basename $s); done; continue; fi
  ln -sfn $e $C/runtime/src/$n; done
for e in $R/runtime/src/plugins/*; do n=$(basename $e); [ "$n" = mod.rs -o "$n" = session_host ] && continue; ln -sfn $e $C/runtime/src/plugins/$n; done
for f in $C/runtime/src/* $C/runtime/src/plugins/*; do [ -L "$f" ] && [ ! -e "$f" ] && rm "$f"; done
ln -sfn $C/session_host_src $C/runtime/src/plugins/session_host
perl -0pe 's/pub mod agent_loop;/pub mod agent_loop;\npub mod session_host;/' $R/runtime/src/plugins/mod.rs > $C/runtime/src/plugins/mod.rs
cp $R/runtime/Cargo.toml $R/runtime/Cargo.lock $C/runtime/
mkdir -p $C/tools; for e in $R/tools/*; do ln -sfn $e $C/tools/$(basename $e); done
rm -f $C/tools/raster-native.mjs; cp $R/tools/raster-native.mjs $C/tools/
for n in node_modules package.json package-lock.json; do ln -sfn $R/$n $C/$n; done
# Shared-file overrides under overrides/runtime/src/<path> (edited here, applied to the shared crate when green).
# Each parent directory becomes a real directory of symlinks.
cd $C/overrides 2>/dev/null && find runtime -type f | while read rel; do
  dir=$(dirname $rel); cur=$C; part=""
  for seg in $(echo $dir | tr '/' ' '); do
    part="$part/$seg"
    if [ -L "$C$part" ]; then t=$(cd "$C$part" && pwd -P); rm "$C$part"; mkdir -p "$C$part"; for e in $t/*; do ln -sfn $e "$C$part/$(basename $e)"; done; fi
  done
  ln -sfn $C/overrides/$rel $C/$rel
done
