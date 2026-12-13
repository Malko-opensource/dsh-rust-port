#!/bin/bash
# Runs the pm2 mutation batches given as arguments, restoring after each.
export PATH=$HOME/.cargo/bin:$PATH
HERE=$(cd "$(dirname "$0")" && pwd)
RT="$HERE/../../runtime"
Q="$HERE/../../../integrator/cargo-q.sh"
for b in "$@"; do
  python3 "$HERE/mutations-pm2.py" $b apply || exit 1
  (cd "$RT" && "$Q" test --offline --lib -- plugin_manager plugin_inventory action_cards recommendations > "$HERE/log-$b.txt" 2>&1)
  echo "batch $b: $(grep -E '^test result|^error(\[|:)' "$HERE/log-$b.txt" | head -3)"
  python3 "$HERE/mutations-pm2.py" $b check "$HERE/log-$b.txt"
  python3 "$HERE/mutations-pm2.py" $b restore
done
