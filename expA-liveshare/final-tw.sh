#!/bin/bash
DSH_FACTORY=$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd -P)  # parent folder of dsh-rust-port and dsh-rust-port-checks
C=$DSH_FACTORY/dsh-rust-port-checks/expA-liveshare
Q=$DSH_FACTORY/dsh-rust-port-checks/integrator/cargo-q.sh
S=$DSH_FACTORY/dsh-rust-port/runtime/src/experimental/liveshare
L=$C/runtime/src/experimental/liveshare
cd $C
cmp $L/tunnel_worker.rs snap-backup/tunnel_worker.rs.t1 && echo "tunnel_worker restored"
rsync -a --delete --exclude target --exclude examples --exclude 'src/experimental/liveshare/' --exclude 'src/experimental/liveshare_protocol/' $DSH_FACTORY/dsh-rust-port/runtime/ runtime/
$Q test --offline --manifest-path runtime/Cargo.toml --lib -- experimental::liveshare experimental::timeline > final4.log 2>&1; echo "TEST EXIT $?"
grep -E "^error|test result|FAILED$" final4.log | head
echo "liveshare warnings: $(grep -E '^warning' -A3 final4.log | grep -c 'experimental/liveshare')"
grep -q "test result: ok" final4.log || exit 1
for f in tunnel_worker.rs tunnel_worker_tests.rs tunnel_child.rs tunnel_child_tests.rs test_frames/tunnel_worker.json; do cp $L/$f $S/$f && cmp -s $L/$f $S/$f && echo "copied $f"; done
diff -rq $S $L
cd $DSH_FACTORY/dsh-rust-port && $Q check --offline --manifest-path runtime/Cargo.toml --lib --tests > $C/shared-check4.log 2>&1; echo "SHARED CHECK EXIT $?"
grep -E "^error" -A5 $C/shared-check4.log | head -20
node tools/thread-policy.mjs --sites 2>/dev/null | grep -i liveshare | head
echo ALLDONE
