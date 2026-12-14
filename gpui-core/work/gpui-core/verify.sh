export PATH=$HOME/.cargo/bin:$PATH
Q=~/factory/dsh-rust-port-checks/integrator/cargo-q.sh
C=~/factory/dsh-rust-port-checks; W=$C/gpui-core/work/gpui-core
cd $C/gpui-core/runtime && $Q check --offline --lib --tests > $W/v-rt-check.log 2>&1; echo "runtime check EXIT $?"
cd $C/gpui-core/desktop-core && $Q test --offline > $W/v-core-test.log 2>&1; echo "desktop-core test EXIT $?"; grep "^test result" $W/v-core-test.log | head -1
cd $C/gpui-core/desktop && $Q check --offline --tests > $W/v-desktop-check.log 2>&1; echo "desktop check EXIT $?"
$Q test --offline > $W/v-desktop-test.log 2>&1; echo "desktop test EXIT $?"; grep "^test result" $W/v-desktop-test.log | grep -v " 0 passed"
cd $C/gpui-spike && $Q test --offline --lib --test shell_headless > $W/v-spike-test.log 2>&1; echo "spike test EXIT $?"; grep "^test result" $W/v-spike-test.log
cd $C/gpui-core && node --test tools/port.test.mjs > $W/v-port.log 2>&1; echo "port.test EXIT $?"; grep -E "^ℹ (pass|fail)" $W/v-port.log
node tools/thread-policy.mjs | tail -2
bash $W/full.sh rt-synced
