import os, subprocess
from make import ROOT

def diff_one(rel, edits):
    path = os.path.join(ROOT, rel)
    src = open(path).read()
    new = src
    for old, rep in edits:
        assert new.count(old) == 1, (rel, new.count(old), old[:70])
        new = new.replace(old, rep)
    tmp = '/Volumes/Backup/dsh-rust-port-checks/integrator/inspector-patches/.edit.tmp'
    open(tmp, 'w').write(new)
    d = subprocess.run(['diff', '-u', '--label', 'a/' + rel, '--label', 'b/' + rel, path, tmp], capture_output=True, text=True).stdout
    os.remove(tmp)
    return d

def diff_new(rel, text):
    tmp = '/Volumes/Backup/dsh-rust-port-checks/integrator/inspector-patches/.edit.tmp'
    open(tmp, 'w').write(text)
    d = subprocess.run(['diff', '-u', '--label', '/dev/null', '--label', 'b/' + rel, '/dev/null', tmp], capture_output=True, text=True).stdout
    os.remove(tmp)
    return d

def write(out, parts):
    text = ''.join(parts)
    open(out, 'w').write(text)
    print(out, len(text.splitlines()))
