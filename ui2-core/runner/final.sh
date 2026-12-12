#!/bin/zsh
DSH_FACTORY=$(cd "$(dirname "$0")/../../.." && pwd -P)  # parent folder of dsh-rust-port and dsh-rust-port-checks
R=$DSH_FACTORY/dsh-rust-port-checks/ui2-core/runner
cd $DSH_FACTORY/dsh-rust-port
echo "== svelte-check"; node $DSH_FACTORY/dsh-rust-port-checks/svelte-check.mjs app/src/composer 2>&1 | tail -1; node $R/svelte-check-files.mjs app/src/SessionTranscript.svelte 2>&1 | tail -1
echo "== editor replay"; for t in 1 2 3 4 5; do npx vitest run --config tools/ui-test/experimental/ui2-core/editor-replay.config.mts --maxWorkers=2 > $R/z-replay.log 2>&1; grep -q "Failed to start" $R/z-replay.log || break; done; grep -E "^ +Tests " $R/z-replay.log; grep -E "^ +×" $R/z-replay.log | head
echo "== submit replay"; for t in 1 2 3 4 5; do npx vitest run --config tools/ui-test/experimental/ui2-core/replay.config.mts > $R/z-submit.log 2>&1; grep -q "Failed to start" $R/z-submit.log || break; done; grep -E "^ +Tests " $R/z-submit.log
echo "== experimental"; for t in 1 2 3 4 5; do ls tools/ui-test/experimental/*.test.js | grep -vE 'forge|connectors|office' | xargs npx vitest run --config $R/vitest.slow.mjs --maxWorkers=3 --reporter=json --outputFile=$R/z-exp.json > $R/z-exp.log 2>&1; grep -q "Failed to start" $R/z-exp.log || break; echo "retry $t"; done
node -e "const r=require('$R/z-exp.json');console.log('passed',r.numPassedTests,'failed',r.numFailedTests,'total',r.numTotalTests);for(const f of r.testResults){if(f.assertionResults.length===0)console.log('LOAD',f.name.split('/').pop(),(f.message||'').slice(0,160));for(const a of f.assertionResults)if(a.status==='failed')console.log('F',f.name.split('/').pop(),a.title.slice(0,80),'|',(a.failureMessages[0]||'').split('\n')[0].slice(0,160))}"
echo "== done"
