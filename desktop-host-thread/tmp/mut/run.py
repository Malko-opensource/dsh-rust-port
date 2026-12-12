# usage: python3 -I run.py <name> <file> <old-file> <new-file> <test-filter...>
import os as _factory_os
# Parent folder of dsh-rust-port and dsh-rust-port-checks, from this file's location; run as text
# (python3 - / exec) it comes from DSH_FACTORY, which the calling shell script sets.
_factory_file = globals().get('__file__')
FACTORY = (_factory_os.path.realpath(_factory_os.path.join(_factory_os.path.dirname(_factory_os.path.abspath(_factory_file)), '../../../..'))
           if _factory_file and _factory_os.path.isfile(_factory_file) else _factory_os.environ['DSH_FACTORY'])
import sys, subprocess, shutil, filecmp, os
name, rel, oldf, newf = sys.argv[1:5]; filters = sys.argv[5:]
A=f'{FACTORY}/dsh-rust-port-checks/desktop-host-thread'
src=os.path.join(A,'desktop/src',rel); bak=os.path.join(A,'tmp/mut',name+'.bak')
shutil.copyfile(src,bak)
s=open(src).read(); old=open(oldf).read(); new=open(newf).read()
assert s.count(old)==1, 'mutation anchor not unique/absent'
open(src,'w').write(s.replace(old,new))
env=dict(os.environ)
try:
    r=subprocess.run([f'{FACTORY}/dsh-rust-port-checks/integrator/cargo-q.sh','test','--offline','--bin','ported-desktop','--']+filters,
        cwd=os.path.join(A,'desktop'),env=env,capture_output=True,text=True)
    out=r.stdout+r.stderr
    open(os.path.join(A,'tmp/mut',name+'.log'),'w').write(out)
finally:
    shutil.copyfile(bak,src)
restored=filecmp.cmp(bak,src,shallow=False)
res=[l for l in out.splitlines() if l.startswith('test result') or 'FAILED' in l or l.startswith('error')]
print(name, 'exit', r.returncode, 'CAUGHT' if r.returncode!=0 else 'SURVIVED', 'restored' if restored else 'NOT RESTORED')
print('\n'.join(res[:8]))
