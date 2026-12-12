import os as _factory_os
# Parent folder of dsh-rust-port and dsh-rust-port-checks, from this file's location; run as text
# (python3 - / exec) it comes from DSH_FACTORY, which the calling shell script sets.
_factory_file = globals().get('__file__')
FACTORY = (_factory_os.path.realpath(_factory_os.path.join(_factory_os.path.dirname(_factory_os.path.abspath(_factory_file)), '../../..'))
           if _factory_file and _factory_os.path.isfile(_factory_file) else _factory_os.environ['DSH_FACTORY'])
import os, subprocess
from make import ROOT

def diff_one(rel, edits):
    path = os.path.join(ROOT, rel)
    src = open(path).read()
    new = src
    for old, rep in edits:
        assert new.count(old) == 1, (rel, new.count(old), old[:70])
        new = new.replace(old, rep)
    tmp = f'{FACTORY}/dsh-rust-port-checks/integrator/inspector-patches/.edit.tmp'
    open(tmp, 'w').write(new)
    d = subprocess.run(['diff', '-u', '--label', 'a/' + rel, '--label', 'b/' + rel, path, tmp], capture_output=True, text=True).stdout
    os.remove(tmp)
    return d

def diff_new(rel, text):
    tmp = f'{FACTORY}/dsh-rust-port-checks/integrator/inspector-patches/.edit.tmp'
    open(tmp, 'w').write(text)
    d = subprocess.run(['diff', '-u', '--label', '/dev/null', '--label', 'b/' + rel, '/dev/null', tmp], capture_output=True, text=True).stdout
    os.remove(tmp)
    return d

def write(out, parts):
    text = ''.join(parts)
    open(out, 'w').write(text)
    print(out, len(text.splitlines()))
