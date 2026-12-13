set -u
export PATH=$HOME/.cargo/bin:$PATH
Q=~/factory/dsh-rust-port-checks/integrator/cargo-q.sh
cd ~/factory/dsh-rust-port-checks/rust-spine/work
F="wire::tests deepseek_messages::sse assistant_attempt::tests workspace_files::tests::listing"
echo "== fixed"; $Q test --offline --manifest-path runtime/Cargo.toml --lib -- $F 2>&1 | grep -E "^test result|FAILED|panicked" | head
python3 - <<'PY'
p='runtime/src/wire.rs'; s=open(p).read()
s=s.replace("    if value.fract() == 0.0 {\n        if value.abs() < 9.0e18 {","    if value.fract() == 0.0 && false {\n        if value.abs() < 9.0e18 {",1)
open(p,'w').write(s)
PY
echo "== mutant (integral branch off)"; $Q test --offline --manifest-path runtime/Cargo.toml --lib -- $F 2>&1 | grep -E "^test result|^test .*FAILED" | head
cp ../tmp/wire.rs.keep runtime/src/wire.rs; cmp ../tmp/wire.rs.keep runtime/src/wire.rs && echo restored
python3 - <<'PY'
p='runtime/src/wire.rs'; s=open(p).read()
s=s.replace("        if value.abs() < 9.0e18 {\n            return serializer.serialize_i64(value as i64);\n        }","",1)
open(p,'w').write(s)
PY
echo "== mutant (no i64 arm)"; $Q test --offline --manifest-path runtime/Cargo.toml --lib -- wire::tests 2>&1 | grep -E "^test result|^test .*FAILED" | head
cp ../tmp/wire.rs.keep runtime/src/wire.rs; cmp ../tmp/wire.rs.keep runtime/src/wire.rs && echo restored
echo "== bin"; $Q build --offline --manifest-path runtime/Cargo.toml --bin dsh 2>&1 | tail -2
cp runtime/target/debug/dsh ../dsh-a1 && echo copied
