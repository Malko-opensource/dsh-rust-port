set -u
export PATH=$HOME/.cargo/bin:$PATH
Q=~/factory/dsh-rust-port-checks/integrator/cargo-q.sh
T=~/factory/dsh-rust-port-checks/rust-spine/tmp3
cd ~/factory/dsh-rust-port-checks/rust-spine/work
$Q test --offline --manifest-path runtime/Cargo.toml --lib --no-fail-fast -- --skip plugins::agentflow::tests::host::external_change_is_never_stranded_on_release > $T/lib-base.log 2>&1
grep "^test result" $T/lib-base.log
grep -E "^test .* (ok|FAILED|ignored)" $T/lib-base.log | sort > $T/base.results
grep -c FAILED $T/base.results
