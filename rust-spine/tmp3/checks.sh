set -u
N=$1
export PATH=$HOME/.cargo/bin:$PATH
Q=~/factory/dsh-rust-port-checks/integrator/cargo-q.sh
T=~/factory/dsh-rust-port-checks/rust-spine/tmp3
cd ~/factory/dsh-rust-port-checks/rust-spine/work
$Q check --offline --manifest-path runtime/Cargo.toml --lib --tests > $T/check-$N.log 2>&1; echo "runtime check EXIT $?"
$Q check --offline --manifest-path desktop/Cargo.toml > $T/dcheck-$N.log 2>&1; echo "desktop check EXIT $?"
$Q build --offline --manifest-path runtime/Cargo.toml --bin dsh > $T/build-$N.log 2>&1; echo "build EXIT $?"
cp runtime/target/debug/dsh ~/dsh-build/rust-spine-bins/dsh-$N && echo copied
