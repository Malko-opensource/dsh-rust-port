set -u
export PATH=$HOME/.cargo/bin:$PATH
Q=~/factory/dsh-rust-port-checks/integrator/cargo-q.sh
cd ~/factory/dsh-rust-port-checks/rust-spine/work
$Q test --offline --manifest-path runtime/Cargo.toml --lib -- ${F:-plugin_host::registries::system_prompt plugin_host::registries::commands plugins::agent_loop::tests system_prompt::} > ../tmp3/focus.log 2>&1
grep -E "^error|^test result|FAILED|panicked" ../tmp3/focus.log | head -20; grep -A15 "^error\[" ../tmp3/focus.log | head -40
