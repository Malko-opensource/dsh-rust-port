#!/usr/bin/env python3
"""Apply one mutant, run the filtered lib tests, restore byte for byte (cmp)."""
import os, shutil, subprocess, sys, filecmp, json
ROOT = os.path.expanduser('~/factory/dsh-rust-port-checks/core-subagent')
SRC = os.path.join(ROOT, 'runtime/src')
CARGO_Q = os.path.expanduser('~/factory/dsh-rust-port-checks/integrator/cargo-q.sh')
MUTANTS = json.load(open(os.path.join(ROOT, os.environ.get('MUTANTS', 'mutations/mutants.json'))))
env = dict(os.environ, PATH=os.path.expanduser('~/.cargo/bin') + ':/opt/homebrew/bin:' + os.environ['PATH'])
results = []
for m in MUTANTS:
    path = os.path.join(SRC, m['file'])
    pristine = os.path.join(ROOT, 'mutations/pristine', m['file'].replace('/', '__'))
    shutil.copyfile(path, pristine)
    text = open(path).read()
    assert text.count(m['from']) == 1, (m['name'], text.count(m['from']))
    open(path, 'w').write(text.replace(m['from'], m['to']))
    try:
        run = subprocess.run([CARGO_Q, 'test', '--offline', '--lib', '--', *m['tests']],
                             cwd=os.path.join(ROOT, 'runtime'), env=env, capture_output=True, text=True)
        out = run.stdout + run.stderr
        summary = [l for l in out.splitlines() if l.startswith('test result') or l.startswith('error')][:2]
        caught = run.returncode != 0
    finally:
        shutil.copyfile(pristine, path)
        os.utime(path, None)
    same = filecmp.cmp(pristine, path, shallow=False)
    results.append((m['name'], 'CAUGHT' if caught else 'SURVIVED', same, summary))
    print(m['name'], 'CAUGHT' if caught else 'SURVIVED', 'restored' if same else 'NOT RESTORED', summary, flush=True)
