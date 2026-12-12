#!/bin/zsh
DSH_FACTORY=$(cd "$(dirname "$0")/../../.." && pwd -P)  # parent folder of dsh-rust-port and dsh-rust-port-checks
# vt.sh <log> <vitest args...>: run the slot config from the product root, retrying worker-start timeouts (slow disk).
R=$DSH_FACTORY/dsh-rust-port-checks/ui2-core/runner
log=$R/$1; shift
cd $DSH_FACTORY/dsh-rust-port
for t in 1 2 3 4 5 6 7 8 9 10; do
  npx vitest run --config ${MUTCONFIG:-$R/vitest.slot.mjs} "$@" > $log 2>&1
  grep -q "Failed to start" $log || break
done
echo "tries=$t $(grep -E '^ +Tests ' $log | tail -1)"
grep -E "^ +×" $log | head -20
