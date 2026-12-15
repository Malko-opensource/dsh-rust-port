# Applies each mutation, runs the two output-schema tests, restores byte for byte (cmp) and touches.
import subprocess, shutil, os, filecmp, sys
R = os.path.expanduser('~/factory/dsh-rust-port-checks/core-replay/runtime')
Q = os.path.expanduser('~/factory/dsh-rust-port-checks/integrator/cargo-q.sh')
P = 'src/plugins/leaves2/tool_present.rs'
M = 'src/plugins/plugin_manager/tools.rs'
muts = [
  (P, '"turn": {"type": "integer"},', '"turn": {"type": "number"},'),
  (P, '"required": ["turn", "files"],\n    })\n}', '"required": ["files"],\n    })\n}'),
  (P, '    fn output_schema(&self) -> Option<Value> {\n        Some(output_schema())', '    fn output_schema(&self) -> Option<Value> {\n        None'),
  (M, 'json!({"type": "string"})\n}', 'json!({"type": "object"})\n}'),
  (M, '    fn output_schema(&self) -> Option<Value> {\n        Some(output_schema())', '    fn output_schema(&self) -> Option<Value> {\n        None'),
]
env = dict(os.environ, PATH=os.path.expanduser('~/.cargo/bin') + ':/opt/homebrew/bin:' + os.environ['PATH'])
for i, (f, old, new) in enumerate(muts):
    if i == 0: continue  # caught in the first run
    path = os.path.join(R, f); bak = path + '.mutbak'
    shutil.copy2(path, bak)
    s = open(path).read(); assert s.count(old) == 1, (i, old)
    open(path, 'w').write(s.replace(old, new, 1))
    r = subprocess.run([Q, 'test', '--offline', '--lib', '--', 'output_schema_matches'], cwd=R, env=env, capture_output=True, text=True)
    shutil.copyfile(bak, path); os.remove(bak); os.utime(path)
    assert filecmp.cmp(path, os.path.join(R, '../mutations/pristine', os.path.basename(f)), shallow=False)
    out = r.stdout + r.stderr
    caught = r.returncode != 0 and 'FAILED' in out
    print(i, f, 'caught' if caught else 'SURVIVED', flush=True)
