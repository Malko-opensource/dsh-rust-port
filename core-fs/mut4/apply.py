# Usage: python3 apply.py apply|restore SET   (SET a or b; backups in mut4/backup)
import os as _factory_os
# Parent folder of dsh-rust-port and dsh-rust-port-checks, from this file's location; run as text
# (python3 - / exec) it comes from DSH_FACTORY, which the calling shell script sets.
_factory_file = globals().get('__file__')
FACTORY = (_factory_os.path.realpath(_factory_os.path.join(_factory_os.path.dirname(_factory_os.path.abspath(_factory_file)), '../../..'))
           if _factory_file and _factory_os.path.isfile(_factory_file) else _factory_os.environ['DSH_FACTORY'])
import sys, shutil, os, filecmp
C=f'{FACTORY}/dsh-rust-port-checks/core-fs'
R=C+'/runtime/src'
W=C+'/private/plugins/fs/watch.rs'; N=R+'/read_tool/native.rs'
SETS={
 'a':[ (W,'let dropper = thread::spawn(move || drop(watcher));','drop(watcher);\n        let dropper = thread::spawn(|| ());'),
       (N,'                if windows {\n','                if true {\n') ],
 'b':[ (W,'        if reentrant {\n','        if true {\n'),
       (N,'                        Err(error) if errno(&error) == "ENOENT" => continue,\n','') ],
}
mode,which=sys.argv[1],sys.argv[2]
for i,(p,old,new) in enumerate(SETS[which]):
    b=f'{C}/mut4/backup/{which}{i}-{os.path.basename(p)}'
    if mode=='apply':
        shutil.copy2(p,b); s=open(p).read(); assert s.count(old)==1,(p,old); open(p,'w').write(s.replace(old,new))
    else:
        shutil.copy2(b,p); assert filecmp.cmp(b,p,shallow=False); print('restored',p)
