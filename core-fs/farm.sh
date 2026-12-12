#!/bin/sh
DSH_FACTORY=$(cd "$(dirname "$0")/../.." && pwd -P)  # parent folder of dsh-rust-port and dsh-rust-port-checks
# Rebuild the symlink farm of the shared runtime with plugins/mod.rs patched to mount fs
# (and, until it lands in the shared crate, the permissions worker's module by #[path]).
C=$DSH_FACTORY/dsh-rust-port-checks/core-fs; R=$DSH_FACTORY/dsh-rust-port
for e in $R/runtime/*; do n=$(basename $e); [ "$n" = src -o "$n" = target -o "$n" = Cargo.toml -o "$n" = Cargo.lock ] && continue; ln -sfn $e $C/runtime/$n; done
for e in $R/runtime/src/*; do n=$(basename $e); [ "$n" = plugins -o -d "$C/overlay/$n" ] && continue; ln -sfn $e $C/runtime/src/$n; done
# Overlaid modules (read_tool: native.rs needs plugins::fs, unregistered in the shared tree;
# read_image: fs3 edits awaiting a green run): shared files, with the overlay's copies on top.
for d in $C/overlay/*; do
  m=$(basename $d)
  [ -L $C/runtime/src/$m ] && rm $C/runtime/src/$m
  mkdir -p $C/runtime/src/$m
  for e in $R/runtime/src/$m/*; do ln -sfn $e $C/runtime/src/$m/$(basename $e); done
  for e in $d/*; do rm -f $C/runtime/src/$m/$(basename $e); cp $e $C/runtime/src/$m/; done
done
for e in $R/runtime/src/plugins/*; do n=$(basename $e); [ "$n" = mod.rs ] && continue; ln -sfn $e $C/runtime/src/plugins/$n; done
# Working copies of this worker's plugins; synced to the shared tree only after a green run.
for n in fs attachments; do ln -sfn $C/private/plugins/$n $C/runtime/src/plugins/$n; done
for f in $C/runtime/src/* $C/runtime/src/plugins/*; do [ -L "$f" ] && [ ! -e "$f" ] && rm "$f"; done
perl -0pe 's/pub mod agent_loop;/pub mod agent_loop;\npub mod fs;/; s/(    if let Some\(plugin\) = interim::plugin\(name\))/    if let Some(plugin) = fs::plugin(name) {\n        return Some(plugin);\n    }\n$1/' $R/runtime/src/plugins/mod.rs > $C/runtime/src/plugins/mod.rs
if [ -d $R/runtime/src/plugins/permissions ] && ! grep -q '^pub mod permissions;' $C/runtime/src/plugins/mod.rs; then
  # The integrator's snapshot of the permissions module is in the shared tree (symlinked above).
  perl -0pi -e 's/pub mod fs;/pub mod fs;\npub mod permissions;/' $C/runtime/src/plugins/mod.rs
elif ! grep -q '^pub mod permissions;' $C/runtime/src/plugins/mod.rs; then
  perl -0pi -e 's/pub mod fs;/pub mod fs;\n#[path = "\/Volumes\/Backup\/dsh-rust-port-checks\/core-permissions\/runtime\/src\/plugins\/permissions\/mod.rs"]\npub mod permissions;/' $C/runtime/src/plugins/mod.rs
fi
# The shell worker's subprocess service (ctx.subprocess), until it lands in the shared crate.
if [ ! -d $R/runtime/src/plugins/shell ] && ! grep -q '^pub mod shell;' $C/runtime/src/plugins/mod.rs; then
  perl -0pi -e 's/pub mod fs;/pub mod fs;\n#[path = "\/Volumes\/Backup\/dsh-rust-port-checks\/core-shell\/runtime\/src\/plugins\/shell\/mod.rs"]\npub mod shell;/' $C/runtime/src/plugins/mod.rs
fi
# The core-context worker's spillStore module (and what it needs), until it lands in the shared crate.
if [ ! -d $R/runtime/src/plugins/spill ] && ! grep -q '^pub mod spill;' $C/runtime/src/plugins/mod.rs; then
  perl -0pi -e 's/pub mod fs;/pub mod fs;\n#[path = "\/Volumes\/Backup\/dsh-rust-port-checks\/core-context\/runtime\/src\/plugins\/spill\/mod.rs"]\npub mod spill;/' $C/runtime/src/plugins/mod.rs
  grep -q '^pub mod agentflow;' $C/runtime/src/plugins/mod.rs || perl -0pi -e 's/pub mod fs;/pub mod fs;\npub mod agentflow;/' $C/runtime/src/plugins/mod.rs
  grep -q 'fn now_ms' $C/runtime/src/plugins/mod.rs || printf '\n/// Current wall-clock time in milliseconds (core-context helper).\npub(crate) fn now_ms() -> i64 {\n    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_millis() as i64)\n}\n' >> $C/runtime/src/plugins/mod.rs
  grep -q 'fn new_id' $C/runtime/src/plugins/mod.rs || printf '\n/// A random UUID v4 string (core-context helper).\npub(crate) fn new_id() -> String {\n    uuid::Uuid::new_v4().to_string()\n}\n' >> $C/runtime/src/plugins/mod.rs
fi
# Modules whose directories are already in the shared tree but not yet declared there.
for m in spill agentflow shell; do
  if [ -d $R/runtime/src/plugins/$m ] && ! grep -q "^pub mod $m;" $C/runtime/src/plugins/mod.rs && ! grep -q "^#\[path.*\n*pub mod $m;" $C/runtime/src/plugins/mod.rs; then
    perl -0pi -e "s/pub mod fs;/pub mod fs;\npub mod $m;/" $C/runtime/src/plugins/mod.rs
  fi
done
cp $R/runtime/Cargo.toml $C/runtime/
# notify (approved by the integrator, 2026-12-12) for the non-Windows fs watch;
# the check crate keeps its own lockfile once notify is resolved.
perl -0pi -e "s/\[target.'cfg\(unix\)'.dependencies\]\n/[target.'cfg(unix)'.dependencies]\nnotify = \"8\"\n/" $C/runtime/Cargo.toml
grep -q '^notify = ' $C/runtime/Cargo.toml || echo "WARN: notify not added"
[ -f $C/runtime/Cargo.lock ] && grep -q 'name = "notify"' $C/runtime/Cargo.lock || cp $R/runtime/Cargo.lock $C/runtime/
# dsh-attachment / dsh-attachment-local (scope b), mounted like fs.
if ! grep -q '^pub mod attachments;' $C/runtime/src/plugins/mod.rs; then
  perl -0pi -e 's/pub mod fs;/pub mod fs;\npub mod attachments;/; s/(    if let Some\(plugin\) = fs::plugin\(name\))/    if let Some(plugin) = attachments::plugin(name) {\n        return Some(plugin);\n    }\n$1/' $C/runtime/src/plugins/mod.rs
fi
grep -q 'attachments::plugin(name)' $C/runtime/src/plugins/mod.rs || echo "WARN: attachments chain entry not inserted"
grep -q '^pub mod fs;' $C/runtime/src/plugins/mod.rs || echo "WARN: fs mod line not inserted"
grep -q 'fs::plugin(name)' $C/runtime/src/plugins/mod.rs || echo "WARN: fs chain entry not inserted"
