#!/bin/bash
DSH_FACTORY=$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd -P)  # parent folder of dsh-rust-port and dsh-rust-port-checks
# One mutation at a time: apply, build, restore (cmp-verified), then run only
# the target test against the mutant binary. Output: results.txt.
C=$DSH_FACTORY/dsh-rust-port-checks/core-mcp
S=$C/runtime/src/plugins
M=$C/mutate3
: >> $M/results.txt
while IFS=$'\t' read -r id file expr test; do
  [ -z "$id" ] && continue
  cp "$S/$file" "$M/orig"
  perl -0pi -e "$expr" "$S/$file"
  if cmp -s "$S/$file" "$M/orig"; then echo "$id UNCHANGED $file" >> $M/results.txt; continue; fi
  (cd $C/runtime && CARGO_TARGET_DIR=$C/target $DSH_FACTORY/dsh-rust-port-checks/integrator/cargo-q.sh test --offline --lib --no-run > $M/build-$id.log 2>&1)
  built=$?
  cp "$M/orig" "$S/$file"
  cmp -s "$M/orig" "$S/$file" || { echo "$id RESTORE-FAILED $file" >> $M/results.txt; exit 1; }
  if [ $built -ne 0 ]; then echo "$id BUILD-FAILED" >> $M/results.txt; continue; fi
  BIN=$(grep -o '/[^ ]*/deps/ported_runtime-[0-9a-f]*' $M/build-$id.log | tail -1)
  [ -x "$BIN" ] || { echo "$id NO-BINARY" >> $M/results.txt; continue; }
  cp $BIN $M/mutant-$id
  (cd $C/runtime && perl -e 'alarm 300; exec @ARGV' $M/mutant-$id --exact "$test" --test-threads=1 > $M/run-$id.log 2>&1)
  if grep -q "test result: ok. 1 passed" $M/run-$id.log; then echo "$id SURVIVED $test" >> $M/results.txt; else echo "$id CAUGHT $test" >> $M/results.txt; fi
  rm -f $M/mutant-$id
done < ${LIST:-$M/mutations.txt}

# Final green build and full area run on the restored sources.
(cd $C/runtime && CARGO_TARGET_DIR=$C/target $DSH_FACTORY/dsh-rust-port-checks/integrator/cargo-q.sh test --offline --lib --no-run > $M/build-final.log 2>&1) && BIN=$(grep -o '/[^ ]*/deps/ported_runtime-[0-9a-f]*' $M/build-final.log | tail -1) && rm -f $M/final-bin && cp $BIN $M/final-bin && (cd $C/runtime && perl -e 'alarm 900; exec @ARGV' $M/final-bin plugins::mcp plugins::credentials > $M/run-final.log 2>&1); grep "test result" $M/run-final.log >> $M/results.txt
echo done >> $M/results.txt
