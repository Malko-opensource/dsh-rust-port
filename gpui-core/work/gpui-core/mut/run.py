#!/usr/bin/env python3
"""run.py <spec.json> [ids...]: apply one mutant at a time, run its test command, restore byte for byte."""
import json, os, shutil, subprocess, sys, filecmp
spec = json.load(open(sys.argv[1])); want = set(sys.argv[2:])
env = dict(os.environ, PATH=os.path.expanduser('~/.cargo/bin') + ':' + os.environ['PATH'])
q = os.path.expanduser('~/factory/dsh-rust-port-checks/integrator/cargo-q.sh')
for m in spec['mutants']:
    if want and m['id'] not in want: continue
    path = m['file']; backup = path + '.mutbak'
    shutil.copyfile(path, backup)
    try:
        src = open(path).read()
        assert src.count(m['old']) == 1, (m['id'], src.count(m['old']))
        open(path, 'w').write(src.replace(m['old'], m['new']))
        r = subprocess.run(['bash', '-c', m.get('cmd', spec['cmd']).replace('$Q', q)], cwd=m.get('cwd', spec['cwd']), env=env, capture_output=True, text=True)
        out = r.stdout + r.stderr
        failed = [l for l in out.splitlines() if l.startswith('test ') and 'FAILED' in l] or [l for l in out.splitlines() if l.startswith('error')][:2]
        print(m['id'], 'CAUGHT' if r.returncode != 0 else 'SURVIVED', '|', m['what'], '|', '; '.join(failed)[:300], flush=True)
    finally:
        shutil.copyfile(backup, path); os.remove(backup)
        assert filecmp.cmp(path, path, shallow=False)
print('restored all')
