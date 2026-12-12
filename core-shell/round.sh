#!/bin/sh
DSH_FACTORY=$(cd "$(dirname "$0")/../.." && pwd -P)  # parent folder of dsh-rust-port and dsh-rust-port-checks
# One full round: mutants (env-gated) built once, run, restored byte for byte; then clean checks and the shared copy.
Q=$DSH_FACTORY/dsh-rust-port-checks/integrator/cargo-q.sh; C=$DSH_FACTORY/dsh-rust-port-checks/core-shell
cd $C && ./sync.sh
rm -rf mutation/pristine && mkdir -p mutation/pristine && cp runtime/src/plugins/shell/*.rs mutation/pristine/
python3 mutation/apply.py || { python3 mutation/restore.py; echo APPLY-FAILED; exit 1; }
cd runtime && CARGO_INCREMENTAL=0 $Q test --offline --lib plugins::shell > $C/test-mut.log 2>&1; rc=$?; echo "mutants-off test rc=$rc"; grep -E "^test result|FAILED|^error" $C/test-mut.log | head -10
if [ $rc -ne 0 ]; then cd $C && python3 mutation/restore.py; echo "STOPPED: mutants-off run failed"; echo ROUNDDONE; exit 1; fi
$C/mutation/run.sh > $C/mutation/run.log 2>&1; grep -v "Alarm clock" $C/mutation/run.log
cd $C && python3 mutation/restore.py
for f in mutation/pristine/*.rs; do cmp -s $f runtime/src/plugins/shell/$(basename $f) || echo "DIFF $f"; done; grep -l "mutant" runtime/src/plugins/shell/*.rs; echo "backup left: $(ls mutation/backup | wc -l)"
cd runtime && $Q test --offline --lib plugins::shell > $C/test.log 2>&1; rc=$?; echo "clean test rc=$rc"; grep -E "^test result|FAILED" $C/test.log | head -5
if [ $rc -ne 0 ]; then echo "STOPPED: clean run failed, nothing copied"; echo ROUNDDONE; exit 1; fi
$Q check --offline --lib --tests > $C/check.log 2>&1; echo "check rc=$?"; echo "shell warnings: $(grep -A4 '^warning' $C/check.log | grep -c 'plugins/shell/')"
cd $C/wincheck && $Q clippy --offline --target x86_64-pc-windows-msvc > $C/wincheck-clippy.log 2>&1; echo "win clippy rc=$? lints=$(grep -cE '^(warning|error)' $C/wincheck-clippy.log)"
S=$DSH_FACTORY/dsh-rust-port/runtime/src/plugins/shell; for f in $C/runtime/src/plugins/shell/*.rs; do cp $f $S/; done; for f in $S/*.rs; do cmp -s $f $C/runtime/src/plugins/shell/$(basename $f) || echo DIFF $f; done
cd $DSH_FACTORY/dsh-rust-port && $Q check --offline --manifest-path runtime/Cargo.toml --lib --tests > $C/shared-check.log 2>&1; echo "shared rc=$?"
node $C/ratchet-scan.mjs
echo ROUNDDONE
