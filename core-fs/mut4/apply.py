# Usage: python3 apply.py apply|restore SET   (SET a or b; backups in mut4/backup)
import sys, shutil, os, filecmp
C='/Volumes/Backup/dsh-rust-port-checks/core-fs'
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
