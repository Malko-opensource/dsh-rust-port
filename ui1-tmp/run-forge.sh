#!/bin/bash
DSH_FACTORY=$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd -P)  # parent folder of dsh-rust-port and dsh-rust-port-checks
# Runs the forge suites touched by the forge1 fixes, one result line each.
cd $DSH_FACTORY/dsh-rust-port
T=tools/ui-test/experimental; O=$DSH_FACTORY/dsh-rust-port-checks/ui1-tmp
C="npx vitest run --config $T/vitest.config.mjs"
$C $T/client-ui-forge-changes-tab-parity.test.js > $O/r-ctp.txt 2>&1
FORGE_SPECS=changes-tab $C $T/client-ui-forge-changes-tab.test.js > $O/r-ct.txt 2>&1
$C $T/client-ui-forge-diff-file-parity.test.js $T/client-ui-forge-diff-file.test.js > $O/r-df.txt 2>&1
$C $T/client-ui-forge-remaining.test.js $T/client-ui-forge.test.js $T/client-ui-forge-review.test.js > $O/r-rest.txt 2>&1
for f in r-ctp r-ct r-df r-rest; do printf "%s " $f; sed 's/\x1b\[[0-9;]*m//g' $O/$f.txt | grep -E "^\s+Tests "; done
