set -u
export PATH=$HOME/.cargo/bin:$PATH
Q=~/factory/dsh-rust-port-checks/integrator/cargo-q.sh
cd ~/factory/dsh-rust-port-checks/rust-spine/work
$Q test --offline --manifest-path runtime/Cargo.toml --lib -- plugin_host::registries::system_prompt plugin_host::registries::commands plugins::team plugins::leaves2::deliverable plugins::ptc::workflow system_prompt plugins::agentflow plugins::web plugins::mcp plugins::permissions plugins::session::feedback plugins::agent_loop --skip plugins::agentflow::tests::host::external_change_is_never_stranded_on_release 2>&1 > ../tmp3/a3.log 2>&1; grep -E "^error|^test result|FAILED|panicked" ../tmp3/a3.log | head -30; grep -A12 "^error" ../tmp3/a3.log | head -60
