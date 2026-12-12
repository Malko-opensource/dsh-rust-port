#!/bin/sh
DSH_FACTORY=$(cd "$(dirname "$0")/../.." && pwd -P)  # parent folder of dsh-rust-port and dsh-rust-port-checks
# Symlink farm of the shared runtime and desktop crates with this worker's files as private copies.
#   farm.sh        (re)build the links; private copies listed in PRIVATE are created once from the shared tree
#   farm.sh diff   private copies against the shared tree
#   farm.sh out    copy the private copies back (only after they compile here)
set -e
C=$DSH_FACTORY/dsh-rust-port-checks/expC-sched; R=$DSH_FACTORY/dsh-rust-port
PRIVATE="runtime/src/schedule_activity.rs desktop/src/schedule_history.rs"
case "$1" in
  diff) for f in $PRIVATE; do diff -q $R/$f $C/$f || true; done; exit 0 ;;
  out) for f in $PRIVATE; do cp -p $C/$f $R/$f; done; exit 0 ;;
esac
for crate in runtime desktop; do
  mkdir -p $C/$crate/src
  for e in $R/$crate/*; do n=$(basename $e); case $n in src|target|Cargo.toml|Cargo.lock) continue;; esac; ln -sfn $e $C/$crate/$n; done
  for e in $R/$crate/src/*; do n=$(basename $e); case " $PRIVATE " in *" $crate/src/$n "*) continue;; esac; ln -sfn $e $C/$crate/src/$n; done
  for f in $C/$crate/src/*; do [ -L "$f" ] && [ ! -e "$f" ] && rm "$f"; done
  cp $R/$crate/Cargo.toml $C/$crate/
  [ -f $R/$crate/Cargo.lock ] && cp $R/$crate/Cargo.lock $C/$crate/
done
for f in $PRIVATE; do [ -e $C/$f ] || cp -p $R/$f $C/$f; done
