import os as _factory_os
# Parent folder of dsh-rust-port and dsh-rust-port-checks, from this file's location; run as text
# (python3 - / exec) it comes from DSH_FACTORY, which the calling shell script sets.
_factory_file = globals().get('__file__')
FACTORY = (_factory_os.path.realpath(_factory_os.path.join(_factory_os.path.dirname(_factory_os.path.abspath(_factory_file)), '../../..'))
           if _factory_file and _factory_os.path.isfile(_factory_file) else _factory_os.environ['DSH_FACTORY'])
import subprocess, sys, os
ROOT=f'{FACTORY}/dsh-rust-port'
def patch(rel, edits, out):
    src=open(os.path.join(ROOT,rel)).read()
    new=src
    for old,rep in edits:
        assert new.count(old)==1, (rel, new.count(old), old[:70])
        new=new.replace(old,rep)
    tmp='/tmp/_edited'
    a=os.path.join(ROOT,rel)
    open(out+'.new','w').write(new)
    d=subprocess.run(['diff','-u','--label','a/'+rel,'--label','b/'+rel,a,out+'.new'],capture_output=True,text=True).stdout
    open(out,'w').write(d)
    os.remove(out+'.new')
    print(out, len(d.splitlines()))
