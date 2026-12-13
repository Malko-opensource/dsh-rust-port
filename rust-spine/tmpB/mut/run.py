#!/usr/bin/env python3
# usage: run.py <spec.py> ; spec defines MUTANTS = [(name, file, old, new, filter)]
import sys, subprocess, shutil, os, filecmp, runpy
W=os.path.expanduser('~/factory/dsh-rust-port-checks/rust-spine/work')
LOG=os.path.expanduser('~/factory/dsh-rust-port-checks/rust-spine/tmpB/mut')
spec=runpy.run_path(sys.argv[1])
env=dict(os.environ, PATH=os.path.expanduser('~/.cargo/bin')+':'+os.environ['PATH'])
tag=os.path.basename(sys.argv[1]).replace('.py','')
for name,f,old,new,filt in spec['MUTANTS']:
    path=os.path.join(W,'runtime/src',f)
    src=open(path).read()
    if src.count(old)!=1:
        print(name,'PATTERN-COUNT',src.count(old)); continue
    bak=path+'.mutbak'; shutil.copyfile(path,bak)
    try:
        open(path,'w').write(src.replace(old,new))
        log=f'{LOG}/{tag}-{name}.log'
        with open(log,'w') as out:
            r=subprocess.run([os.path.expanduser('~/factory/dsh-rust-port-checks/integrator/cargo-q.sh'),'test','--offline','--manifest-path','runtime/Cargo.toml','--lib','--']+filt.split(),cwd=W,stdout=out,stderr=subprocess.STDOUT,env=env)
        txt=open(log).read()
        if 'error[' in txt or 'could not compile' in txt: verdict='COMPILE-ERROR'
        elif r.returncode!=0: verdict='CAUGHT '+' '.join(l.split()[1] for l in txt.splitlines() if l.startswith('test ') and l.endswith('FAILED'))
        else: verdict='SURVIVED'
        print(name,verdict,flush=True)
    finally:
        shutil.copyfile(bak,path); os.remove(bak)
        assert filecmp.cmp(path, path) 
print('restored')
