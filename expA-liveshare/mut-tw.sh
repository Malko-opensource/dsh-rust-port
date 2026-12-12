#!/bin/bash
DSH_FACTORY=$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd -P)  # parent folder of dsh-rust-port and dsh-rust-port-checks
# Three tunnel_worker mutations, one at a time, each restored byte for byte.
C=$DSH_FACTORY/dsh-rust-port-checks/expA-liveshare
F=$C/runtime/src/experimental/liveshare/tunnel_worker.rs
O=$C/snap-backup/tunnel_worker.rs.t1
Q=$DSH_FACTORY/dsh-rust-port-checks/integrator/cargo-q.sh
cd $C
run() { # $1 label, $2 filter
  cmp -s $F $O && echo "$1 NOT APPLIED" || echo "$1 applied"
  $Q test --offline --manifest-path runtime/Cargo.toml --lib -- $2 > mt-$1.log 2>&1; echo "$1 EXIT $?"
  grep -E "test result|FAILED$" mt-$1.log; grep -E "panicked" -A2 mt-$1.log | cut -c1-220 | head -4
  cp $O $F; cmp $F $O && echo "$1 restored"
}
perl -pi -e 's/\.retain\(\|c\| c\.get\("type"\)\.and_then\(js_str\) != Some\("add-share"\)\);/.retain(|_| true);/' $F
run replay "experimental::liveshare::tunnel_worker experimental::liveshare::tunnel_child"
perl -pi -e 's/^(\s*)if !matches \{/$1if false \&\& !matches {/' $F
run cancel experimental::liveshare::tunnel_worker
perl -0pi -e 's/        let kill = self\.set_timer\(STOP_KILL_MS as f64, Timer::Kill\(child\)\);/        let kill = self.set_timer(STOP_KILL_MS as f64, Timer::Term(child));/' $F
run kill experimental::liveshare::tunnel_worker
echo ALLDONE
