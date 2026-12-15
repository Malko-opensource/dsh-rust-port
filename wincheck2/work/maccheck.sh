#!/bin/bash
export PATH=$HOME/.cargo/bin:/opt/homebrew/bin:$PATH
cd ~/factory/dsh-rust-port-checks/wincheck2
Q=../integrator/cargo-q.sh
echo "== check"; $Q check --offline --manifest-path runtime/Cargo.toml --lib --tests > work/m-check.log 2>&1; echo "exit $?"; tail -1 work/m-check.log
echo "== lib"; $Q test --offline --manifest-path runtime/Cargo.toml --lib -- --skip external_change_is_never_stranded_on_release --skip deep_text_is_read_and_written_without_recursion > work/m-lib.log 2>&1; echo "exit $?"; grep "test result" work/m-lib.log
echo "== desktop-core"; $Q test --offline --manifest-path desktop-core/Cargo.toml > work/m-dc.log 2>&1; echo "exit $?"; grep "test result" work/m-dc.log
echo "== desktop check"; $Q check --offline --manifest-path desktop/Cargo.toml > work/m-desk.log 2>&1; echo "exit $?"; tail -1 work/m-desk.log
echo "== port tests"; node --test tools/port.test.mjs > work/m-port.log 2>&1; echo "exit $?"; grep -E "^ℹ (pass|fail)" work/m-port.log
echo "== thread-policy"; node tools/thread-policy.mjs 2>&1 | tail -2
