#!/usr/bin/env python3
"""Apply one mutation at a time to the ptc sources, run the named tests, restore byte for byte."""
import filecmp, os, shutil, subprocess, sys
ROOT = os.path.expanduser('~/factory/dsh-rust-port-checks/core-ptc/runtime')
SRC = ROOT + '/src/plugins/ptc/'
MUTATIONS = [
    ('node/wire.rs', 'if token.len() != 2 || !token.contains_key("length") {', 'if !token.contains_key("length") {', 'plugins::ptc::node::tests::wire_round_trips'),
    ('node/worker.rs', 'if RESERVED_BINDING_GLOBALS.contains(&global.as_str()) {', 'if false {', 'plugins::ptc::node::tests::bindings_are_validated'),
    ('node/worker.rs', 'if preserved { "preserved" } else { "cleared" }', 'if preserved { "kept" } else { "cleared" }', 'plugins::ptc::node::tests::preserves_state_after'),
    ('node/config.rs', 'Use inspect(...values) to display output. Do not use console.', 'Use inspect(...values) to display output.', 'plugins::ptc::node::tests::execution_modes_match'),
    ('node/mod.rs', '            worker.assert_idle()?;\n', '', 'plugins::ptc::node::tests::rejects_overlapping_runs'),
    ('node/wire.rs', "        '\"' | '\\\\' => 2,", "        '\"' => 2,", 'plugins::ptc::node::tests::json_byte_accounting'),
    ('workflow/engine.rs', 'violations.push("meta.name must be a non-empty string".into());', '', 'plugins::ptc::workflow::tests::validate_meta'),
    ('workflow/engine.rs', 'format!("workflow run cancelled: {}"', 'format!("workflow run canceled: {}"', 'plugins::ptc::workflow::tests::cancellation_settles'),
    ('workflow/engine.rs', 'Some("log") => Ok(Progress::Log(text(event.get("message"), "log")?)),', 'Some("log") => Ok(Progress::Phase(text(event.get("message"), "log")?)),', 'plugins::ptc::workflow::tests::runs_a_script_end_to_end'),
    ('workflow/tool.rs', 'if agents_started == 1 { "" } else { "s" }', 'if agents_started == 1 { "s" } else { "s" }', 'plugins::ptc::workflow::tests::renders_results'),
    ('registry/ts_types.rs', 'text: format!("({})[]", child.text)', 'text: format!("{}[]", child.text)', 'plugins::ptc::registry::tests::json_schema_to_ts_maps'),
]
env = dict(os.environ, PATH=os.path.expanduser('~/.cargo/bin') + ':' + os.environ['PATH'])
only = set(int(a) for a in sys.argv[1:])
for index, (file, old, new, test) in enumerate(MUTATIONS):
    if only and index not in only: continue
    path = SRC + file
    backup = path + '.mutbak'
    shutil.copyfile(path, backup)
    text = open(path).read()
    if text.count(old) != 1:
        print(f'{index} {file}: pattern count {text.count(old)}, skipped', flush=True); os.remove(backup); continue
    open(path, 'w').write(text.replace(old, new))
    try:
        run = subprocess.run(['../../integrator/cargo-q.sh', 'test', '--offline', '--lib', test], cwd=ROOT, env=env, capture_output=True, text=True)
        out = run.stdout + run.stderr
        verdict = 'CAUGHT' if ('test result: FAILED' in out or 'error[' in out or 'panicked' in out) and run.returncode != 0 else 'SURVIVED'
        if 'error[' in out: verdict += ' (compile error)'
        print(f'{index} {file}: {verdict} [{test}]', flush=True)
    finally:
        shutil.copyfile(backup, path)
        os.remove(backup)
        assert filecmp.cmp(path, path) and open(path).read() == text, 'restore failed'
print('restored all; done', flush=True)
