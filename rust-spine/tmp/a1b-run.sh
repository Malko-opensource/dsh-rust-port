set -u
export PATH=$HOME/.cargo/bin:$PATH
Q=~/factory/dsh-rust-port-checks/integrator/cargo-q.sh
T=~/factory/dsh-rust-port-checks/rust-spine/tmp
cd ~/factory/dsh-rust-port-checks/rust-spine/work
$Q test --offline --manifest-path runtime/Cargo.toml --lib --no-fail-fast -- --skip plugins::agentflow::tests::host::external_change_is_never_stranded_on_release > $T/lib-after-A1b.log 2>&1
grep "^test result" $T/lib-after-A1b.log
F="wire::tests wire_json::number_tests deepseek_messages assistant_attempt::tests workspace_files::tests::listing"
mut() { # file python-old python-new filter
  python3 - "$1" "$2" "$3" <<'PY'
import sys; p,o,n=sys.argv[1:4]; s=open(p).read(); assert s.count(o)==1,(p,o); open(p,'w').write(s.replace(o,n))
PY
  echo "== mutant: $2 -> $3"; $Q test --offline --manifest-path runtime/Cargo.toml --lib -- $4 2>&1 | grep -E "^test result|^test .*FAILED" | head -8
}
W=runtime/src/wire.rs; J=runtime/src/wire_json.rs
mut $W "value.abs() <= 9_007_199_254_740_991.0" "value.abs() <= 1e300" "$F"; cp $T/wire.rs.keep $W; cmp $T/wire.rs.keep $W && echo restored
mut $W "return serializer.serialize_i64(value as i64);" "return serializer.serialize_f64(value);" "$F"; cp $T/wire.rs.keep $W; cmp $T/wire.rs.keep $W && echo restored
mut $J "out.push_str(&crate::scalar_ops::number_text(*n))" "out.push_str(&serde_json::to_string(n).unwrap())" "wire_json"; cp $T/wire_json.rs.keep $J; cmp $T/wire_json.rs.keep $J && echo restored
$Q build --offline --manifest-path runtime/Cargo.toml --bin dsh 2>&1 | tail -1; cp runtime/target/debug/dsh ../dsh-a1 && echo copied
$Q check --offline --manifest-path runtime/Cargo.toml --lib --tests > $T/check-A1.log 2>&1; echo "runtime check EXIT $?"
$Q check --offline --manifest-path desktop/Cargo.toml > $T/dcheck-A1.log 2>&1; echo "desktop check EXIT $?"
