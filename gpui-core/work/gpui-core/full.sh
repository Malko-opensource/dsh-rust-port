# full.sh <name>: runtime lib suite in the gpui-core farm (toolchain from rust-toolchain.toml),
# compared with rust-spine/tmpE/base.results (1.99.1, shared at cycle 10).
set -u
N=$1
export PATH=$HOME/.cargo/bin:$PATH
Q=~/factory/dsh-rust-port-checks/integrator/cargo-q.sh
T=~/factory/dsh-rust-port-checks/gpui-core/work/gpui-core
cd ~/factory/dsh-rust-port-checks/gpui-core/runtime
$Q test --offline --lib --no-fail-fast -- --skip plugins::agentflow::tests::host::external_change_is_never_stranded_on_release > $T/lib-$N.log 2>&1
grep "^test result" $T/lib-$N.log
grep -E "^test .* (ok|FAILED|ignored)" $T/lib-$N.log | sort > $T/$N.results
echo "diff vs base:"
diff <(sed 's/ - should panic//' ${BASE:-$HOME/factory/dsh-rust-port-checks/rust-spine/tmpE/base.results}) <(sed 's/ - should panic//' $T/$N.results) | grep "^[<>]" | head -40
