import subprocess, sys, os
ROOT='/Volumes/Backup/dsh-rust-port'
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
