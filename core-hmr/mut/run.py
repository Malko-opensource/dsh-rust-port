# Usage: python3 -I run.py <file> <test-filter> <old> <new>
# Applies one mutation, runs the filtered tests through cargo-q, restores byte for byte.
import subprocess, sys, shutil, filecmp, os
file, filt, old, new = sys.argv[1:5]
root = '/Volumes/Backup/dsh-rust-port-checks/core-hmr/runtime'
path = os.path.join(root, file)
backup = path + '.mutorig'
shutil.copyfile(path, backup)
try:
    text = open(path).read()
    assert text.count(old) == 1, f'mutation anchor count {text.count(old)}'
    open(path, 'w').write(text.replace(old, new))
    r = subprocess.run(['/Volumes/Backup/dsh-rust-port-checks/integrator/cargo-q.sh', 'test', '--offline', '--lib', filt],
                       cwd=root, capture_output=True, text=True)
    out = r.stdout + r.stderr
    summary = [l for l in out.splitlines() if l.startswith('test result') or 'error[' in l or 'panicked' in l][:4]
    print('MUTATION', filt, '->', 'CAUGHT' if r.returncode != 0 else 'SURVIVED', '|', ' / '.join(summary)[:400])
finally:
    shutil.copyfile(backup, path)
    assert filecmp.cmp(backup, path, shallow=False)
    os.remove(backup)
    print('restored', file)
