# Usage: python3 -I run.py <file> <test-filter> <old> <new>
# Applies one mutation, runs the filtered tests through cargo-q, restores byte for byte.
import os as _factory_os
# Parent folder of dsh-rust-port and dsh-rust-port-checks, from this file's location; run as text
# (python3 - / exec) it comes from DSH_FACTORY, which the calling shell script sets.
_factory_file = globals().get('__file__')
FACTORY = (_factory_os.path.realpath(_factory_os.path.join(_factory_os.path.dirname(_factory_os.path.abspath(_factory_file)), '../../..'))
           if _factory_file and _factory_os.path.isfile(_factory_file) else _factory_os.environ['DSH_FACTORY'])
import subprocess, sys, shutil, filecmp, os
file, filt, old, new = sys.argv[1:5]
root = f'{FACTORY}/dsh-rust-port-checks/core-hmr/runtime'
path = os.path.join(root, file)
backup = path + '.mutorig'
shutil.copyfile(path, backup)
try:
    text = open(path).read()
    assert text.count(old) == 1, f'mutation anchor count {text.count(old)}'
    open(path, 'w').write(text.replace(old, new))
    r = subprocess.run([f'{FACTORY}/dsh-rust-port-checks/integrator/cargo-q.sh', 'test', '--offline', '--lib', filt],
                       cwd=root, capture_output=True, text=True)
    out = r.stdout + r.stderr
    summary = [l for l in out.splitlines() if l.startswith('test result') or 'error[' in l or 'panicked' in l][:4]
    print('MUTATION', filt, '->', 'CAUGHT' if r.returncode != 0 else 'SURVIVED', '|', ' / '.join(summary)[:400])
finally:
    shutil.copyfile(backup, path)
    assert filecmp.cmp(backup, path, shallow=False)
    os.remove(backup)
    print('restored', file)
