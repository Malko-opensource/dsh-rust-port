# usage: python3 run.py <file> <old> <new> <test-file> <name-filter>
import os as _factory_os
# Parent folder of dsh-rust-port and dsh-rust-port-checks, from this file's location; run as text
# (python3 - / exec) it comes from DSH_FACTORY, which the calling shell script sets.
_factory_file = globals().get('__file__')
FACTORY = (_factory_os.path.realpath(_factory_os.path.join(_factory_os.path.dirname(_factory_os.path.abspath(_factory_file)), '../../..'))
           if _factory_file and _factory_os.path.isfile(_factory_file) else _factory_os.environ['DSH_FACTORY'])
import sys, subprocess, shutil, filecmp
f, old, new, test, name = sys.argv[1:6]
old = old.encode().decode('unicode_escape'); new = new.encode().decode('unicode_escape')
bak = f + '.mutbak'
shutil.copyfile(f, bak)
try:
    s = open(f).read()
    assert s.count(old) == 1, ('not unique', s.count(old))
    open(f, 'w').write(s.replace(old, new))
    # A worker that fails to start (slow shared disk) is retried: it is no verdict.
    for attempt in range(10):
        r = subprocess.run(['npx','vitest','run','--config',__import__('os').environ.get('MUTCONFIG',f'{FACTORY}/dsh-rust-port-checks/ui2-core/runner/vitest.slot.mjs'),test]+(['-t',name] if name else []),
            cwd=f'{FACTORY}/dsh-rust-port', capture_output=True, text=True)
        if 'Failed to start' not in r.stdout + r.stderr: break
    line = [l for l in r.stdout.splitlines() if 'Tests ' in l]
    failed = 'failed' in (line[-1] if line else '')
    print('CAUGHT' if failed else 'SURVIVED' if r.returncode == 0 else 'ERROR', line[-1].strip() if line else r.stdout[-300:])
finally:
    shutil.copyfile(bak, f)
    import os; os.remove(bak)
    print('restored', filecmp.cmp(f, sys.argv[6], shallow=False) if len(sys.argv) > 6 else '')
