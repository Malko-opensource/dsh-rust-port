set -u
N=$1
export PATH=$HOME/.cargo/bin:$PATH
Q=~/factory/dsh-rust-port-checks/integrator/cargo-q.sh
T=~/factory/dsh-rust-port-checks/rust-spine/tmp3
cd ~/factory/dsh-rust-port-checks/rust-spine/work
$Q test --offline --manifest-path runtime/Cargo.toml --lib --no-fail-fast -- --skip plugins::agentflow::tests::host::external_change_is_never_stranded_on_release > $T/lib-$N.log 2>&1
grep "^test result" $T/lib-$N.log
grep -E "^test .* (ok|FAILED|ignored)" $T/lib-$N.log | sort > $T/$N.results
echo "diff vs base (failures/new/removed):"
diff <(sed 's/ - should panic//' $T/base.results) <(sed 's/ - should panic//' $T/$N.results) | grep "^[<>]" | head -40
$Q check --offline --manifest-path runtime/Cargo.toml --lib --tests > $T/check-$N.log 2>&1; echo "runtime check EXIT $?"
$Q check --offline --manifest-path desktop/Cargo.toml > $T/dcheck-$N.log 2>&1; echo "desktop check EXIT $?"
$Q build --offline --manifest-path runtime/Cargo.toml --bin dsh > $T/build-$N.log 2>&1; echo "build EXIT $?"
mkdir -p ~/dsh-build/rust-spine-bins && cp runtime/target/debug/dsh ~/dsh-build/rust-spine-bins/dsh-$N && echo copied
