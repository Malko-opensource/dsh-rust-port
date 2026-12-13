#!/bin/sh
DSH_FACTORY=$(cd "$(dirname "$0")/../.." && pwd -P)  # parent folder of dsh-rust-port and dsh-rust-port-checks
# Re-sync the check crate with the shared crate: symlink new entries, refresh lib.rs and plugins/mod.rs
# (adding this area's `mod shell;` line to the copied plugins/mod.rs).
P=$DSH_FACTORY/dsh-rust-port; C=$DSH_FACTORY/dsh-rust-port-checks/core-shell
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
# The persistent shell tools (plugins/shell/tool_persistent.rs) sit on expC's terminal service,
# which the shared tree carries undeclared: declare it and its two siblings in this check copy.
for m in subprocess_terminal terminal_controller; do
  if [ -e $P/runtime/src/plugins/$m ] || [ -e $P/runtime/src/plugins/$m.rs ]; then
    grep -q "^pub mod $m;" $C/runtime/src/plugins/mod.rs || printf 'pub mod %s;\n' $m >> $C/runtime/src/plugins/mod.rs
  fi
done
# terminal: the shared directory as is (the startSend release-ordering override was dropped on
# 2026-12-13 once the shared mod.rs carried the fix).
rm -rf $C/runtime/src/plugins/terminal_check
if [ -e $P/runtime/src/plugins/terminal ]; then grep -q '^pub mod terminal;' $C/runtime/src/plugins/mod.rs || printf 'pub mod terminal;\n' >> $C/runtime/src/plugins/mod.rs; fi
