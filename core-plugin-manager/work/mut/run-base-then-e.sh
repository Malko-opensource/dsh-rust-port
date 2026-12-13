#!/bin/bash
export PATH=$HOME/.cargo/bin:$PATH
HERE=$(cd "$(dirname "$0")" && pwd)
(cd "$HERE/../../runtime" && "$HERE/../../../integrator/cargo-q.sh" test --offline --lib -- plugin_manager plugin_inventory action_cards recommendations > "$HERE/../test-newmac-2.log" 2>&1)
echo "base: $(grep -E '^test result|^error(\[|:)' "$HERE/../test-newmac-2.log" | head -5)"
grep -q "^test result: ok" "$HERE/../test-newmac-2.log" && "$HERE/run-pm2.sh" e
