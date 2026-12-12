#!/bin/sh
# Re-sync the check crate with the shared crate: symlink new entries, refresh lib.rs and plugins/mod.rs
# (adding this area's `mod shell;` line to the copied plugins/mod.rs).
P=/Volumes/Backup/dsh-rust-port; C=/Volumes/Backup/dsh-rust-port-checks/core-shell
cd $P/runtime/src
for f in *; do [ "$f" = lib.rs -o "$f" = plugins ] && continue; [ -e $C/runtime/src/$f ] || ln -sfn $P/runtime/src/$f $C/runtime/src/$f; done
for f in $C/runtime/src/*; do [ -L "$f" ] && [ ! -e "$f" ] && rm "$f"; done
cp lib.rs $C/runtime/src/lib.rs
cd plugins; for f in *; do [ "$f" = mod.rs ] && continue; [ -e $C/runtime/src/plugins/$f ] || ln -sfn $P/runtime/src/plugins/$f $C/runtime/src/plugins/$f; done
for f in $C/runtime/src/plugins/*; do [ -L "$f" ] && [ ! -e "$f" ] && rm "$f"; done
# The permissions module: the shared crate's directory (symlinked above) is used as is, except
# that the check build leaves out its `#[cfg(test)] mod tests;` (their test stubs track the shared
# traits on their own schedule). The mirror lives in a REAL directory of this check crate only;
# never write through a symlinked path.
M=$C/runtime/src/plugins/permissions_check
if [ -L "$M" ]; then echo "ERROR: $M is a symlink; refusing to write"; exit 1; fi
mkdir -p "$M"
for f in $P/runtime/src/plugins/permissions/*.rs; do b=$(basename $f); [ $b = mod.rs -o $b = tests.rs ] && continue; ln -sfn $f "$M/$b"; done
# Check-crate overrides of shared permissions files that lag a shared API change (real files, never symlinks).
for f in $C/overrides/permissions/*.rs; do [ -e "$f" ] || continue; b=$(basename $f); rm -f "$M/$b"; cp "$f" "$M/$b"; done
grep -v '^mod tests;$' $P/runtime/src/plugins/permissions/mod.rs | grep -v '^#\[cfg(test)\]$' > "$M/mod.rs"
sed 's/^pub mod session_persistence_jsonl;$/pub mod session_persistence_jsonl;\npub mod shell;/' mod.rs | grep -v '^pub mod permissions;$' > $C/runtime/src/plugins/mod.rs
grep -q '^pub mod shell;' $C/runtime/src/plugins/mod.rs || echo "WARN: shell mod line not inserted"
printf '\n#[path = "permissions_check/mod.rs"]\npub mod permissions;\n' >> $C/runtime/src/plugins/mod.rs
# Interim: the shared tree references crate::plugins::fs (read_tool/native.rs) before its
# plugins/mod.rs declares it; this check copy declares a stub with only fs/service.rs.
if [ -d $P/runtime/src/plugins/fs ] && ! grep -q '^pub mod fs;' $C/runtime/src/plugins/mod.rs; then printf '\n#[path = "fs_check/mod.rs"]\npub mod fs;\n' >> $C/runtime/src/plugins/mod.rs; fi
