# Usage: python3 apply.py apply|restore  (fs3 mutations; backups in mut3/backup)
import os as _factory_os
# Parent folder of dsh-rust-port and dsh-rust-port-checks, from this file's location; run as text
# (python3 - / exec) it comes from DSH_FACTORY, which the calling shell script sets.
_factory_file = globals().get('__file__')
FACTORY = (_factory_os.path.realpath(_factory_os.path.join(_factory_os.path.dirname(_factory_os.path.abspath(_factory_file)), '../../..'))
           if _factory_file and _factory_os.path.isfile(_factory_file) else _factory_os.environ['DSH_FACTORY'])
import sys, shutil, os, filecmp
C=f'{FACTORY}/dsh-rust-port-checks/core-fs'
R=C+'/runtime/src'
M=[
 (R+'/read_tool/native.rs', "    let info = match crate::plugins::fs::local::probe(", "    fs::File::open(path).map_err(other)?;\n    let info = match crate::plugins::fs::local::probe("),
 (C+'/private/plugins/fs/search.rs', 'if dir.ends_with("runtime/cli/bin") {', 'if true {'),
 (R+'/read_image/mod.rs', "let ext = crate::native_path_ops::extname(crate::native_path_ops::Flavor::host(), path);", "let ext = crate::native_path_ops::extname(crate::native_path_ops::Flavor::Windows, path);"),
 (C+'/private/plugins/fs/watch.rs', "while state.running.iter().any(|id| *id != me) {", "while false && state.running.iter().any(|id| *id != me) {"),
 (C+'/private/plugins/fs/fs_sandbox.rs', 'ctx.provide("fs", Arc::new(fs), Some(Arc::new(Opaque)))?;', 'ctx.root_context().provide("fs", Arc::new(fs), Some(Arc::new(Opaque)))?;'),
]
mode=sys.argv[1]
for i,(p,old,new) in enumerate(M):
    b=f'{C}/mut3/backup/{i}-{os.path.basename(p)}'
    if mode=='apply':
        shutil.copy2(p,b); s=open(p).read(); assert s.count(old)==1,(p,old); open(p,'w').write(s.replace(old,new))
    else:
        shutil.copy2(b,p); assert filecmp.cmp(b,p,shallow=False); print('restored',p)
