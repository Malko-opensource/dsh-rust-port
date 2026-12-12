#!/bin/bash
DSH_FACTORY=$(cd "$(dirname "${BASH_SOURCE[0]}")/../../../.." && pwd -P)  # parent folder of dsh-rust-port and dsh-rust-port-checks
# One mutation per build: apply, run its target test, revert, cmp.
C=$DSH_FACTORY/dsh-rust-port-checks/core-permissions
M=$C/tmp/mut5/mutate.py
P=$C/runtime/src/plugins/permissions
export PATH=/opt/homebrew/bin:$HOME/.cargo/bin:$PATH CARGO_TARGET_DIR=$C/target TMPDIR=$C/tmp
cd $C/runtime
for m in ${MUTS:-$(python3 $M list x)}; do
  t=$(python3 $M test $m)
  python3 $M apply $m || { echo "$m APPLY-FAILED"; continue; }
  $DSH_FACTORY/dsh-rust-port-checks/integrator/cargo-q.sh test --lib --offline "$t" > $C/tmp/mut5/$m.log 2>&1
  code=$?
  python3 $M revert $m
  f=$(DSH_FACTORY=$DSH_FACTORY python3 - "$m" <<'PY'
import sys, os
exec(open(os.environ['DSH_FACTORY'] + '/dsh-rust-port-checks/core-permissions/tmp/mut5/mutate.py').read().split("cmd,name=")[0])
print(M[sys.argv[1]][0])
PY
)
  cmp -s $C/tmp/mut5/orig/$f $P/$f && same=restored || same=NOT-RESTORED
  res=$(grep -E '^test result' $C/tmp/mut5/$m.log | tail -1)
  if grep -q '^error\[' $C/tmp/mut5/$m.log; then verdict=COMPILE-ERROR; elif [ $code -ne 0 ]; then verdict=CAUGHT; else verdict=SURVIVED; fi
  echo "$m -> $t : $verdict ($res) $same" | tee -a $C/mut5.log
done
echo "mut5 done" | tee -a $C/mut5.log
