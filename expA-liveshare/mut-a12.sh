#!/bin/bash
DSH_FACTORY=$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd -P)  # parent folder of dsh-rust-port and dsh-rust-port-checks
C=$DSH_FACTORY/dsh-rust-port-checks/expA-liveshare
F=$C/runtime/src/experimental/liveshare/relay_socket.rs
O=$C/snap-backup/relay_socket.rs.a12
Q=$DSH_FACTORY/dsh-rust-port-checks/integrator/cargo-q.sh
S=$DSH_FACTORY/dsh-rust-port/runtime/src/experimental
L=$C/runtime/src/experimental
cd $C
cp $F $O
T="experimental::liveshare::relay_socket experimental::liveshare::gateway_driver experimental::liveshare::tunnel_child"
$Q test --offline --manifest-path runtime/Cargo.toml --lib -- $T > a12-base.log 2>&1; echo "BASE EXIT $?"
grep -E "^error" -A8 a12-base.log | head -40; grep -E "test result|FAILED$" a12-base.log; grep -E "panicked" -A3 a12-base.log | cut -c1-300 | head -12
grep -q "test result: ok" a12-base.log || { echo STOPPED; exit 1; }
run() {
  cmp -s $F $O && echo "$1 NOT APPLIED" || echo "$1 applied"
  $Q test --offline --manifest-path runtime/Cargo.toml --lib -- experimental::liveshare::relay_socket > a12-$1.log 2>&1; echo "$1 EXIT $?"
  grep -E "FAILED$" a12-$1.log; grep -E "panicked" -A2 a12-$1.log | cut -c1-220 | head -3
  cp $O $F; cmp $F $O && echo "$1 restored"
}
perl -pi -e 's/if \*count > MAX_FRAGMENTS \{/if false \&\& *count > MAX_FRAGMENTS {/' $F; run fragments
perl -0pi -e 's/        self\.close_sent = true;\n        if \(self\.close_received \|\| self\.errored\) && \*writable \{/        self.close_sent = true;\n        if self.close_received \&\& *writable {/' $F; run halfclose
perl -pi -e 's/CONNECTING => Err\(NOT_OPEN\.into\(\)\),/CONNECTING => Ok(()),/' $F; run notopen
rsync -a --delete --exclude target --exclude examples --exclude 'src/experimental/liveshare/' --exclude 'src/experimental/liveshare_protocol/' $DSH_FACTORY/dsh-rust-port/runtime/ runtime/
$Q test --offline --manifest-path runtime/Cargo.toml --lib -- experimental::liveshare experimental::timeline > final5.log 2>&1; echo "FULL EXIT $?"
grep -E "^error|test result|FAILED$" final5.log | head
echo "liveshare warnings: $(grep -E '^warning' -A3 final5.log | grep -c 'experimental/liveshare')"
grep -q "test result: ok" final5.log || exit 1
for f in relay_socket.rs relay_socket_tests.rs gateway_driver.rs test_frames/relay_socket.json; do cp $L/liveshare/$f $S/liveshare/$f && cmp -s $L/liveshare/$f $S/liveshare/$f && echo "copied $f"; done
diff -rq $S/liveshare $L/liveshare
cd $DSH_FACTORY/dsh-rust-port && $Q check --offline --manifest-path runtime/Cargo.toml --lib --tests > $C/shared-check5.log 2>&1; echo "SHARED CHECK EXIT $?"
grep -E "^error" -A5 $C/shared-check5.log | head -20
echo ALLDONE
