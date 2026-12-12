import os as _factory_os
# Parent folder of dsh-rust-port and dsh-rust-port-checks, from this file's location; run as text
# (python3 - / exec) it comes from DSH_FACTORY, which the calling shell script sets.
_factory_file = globals().get('__file__')
FACTORY = (_factory_os.path.realpath(_factory_os.path.join(_factory_os.path.dirname(_factory_os.path.abspath(_factory_file)), '../../..'))
           if _factory_file and _factory_os.path.isfile(_factory_file) else _factory_os.environ['DSH_FACTORY'])
import sys, shutil, os
base=f'{FACTORY}/dsh-rust-port/runtime/src/plugins/fs/'
bk=f'{FACTORY}/dsh-rust-port-checks/core-fs/mut2/backup/'
muts=[
 ('local.rs', "(c.is_whitespace() && c != '\\u{85}')", "c.is_whitespace()"),
 ('service.rs', ', (libc::ENOSPC, "ENOSPC"),', ','),
 ('search.rs', '        other => Err(format!("expected object but got {}", js_string(other))),', '        _ => Ok(Value::Object(Map::new())),'),
 ('search.rs', '                timer_fired.store(true, Ordering::SeqCst);', '                let _ = &timer_fired;'),
 ('tool_fs.rs', '    tokio::runtime::Handle::current().block_on(ensure_cwd(ctx, call))', '    let _ = ctx; Ok(call.agent.cwd())'),
 ('search.rs', '    let shown = taken.iter().filter(|bucket| !bucket.is_empty()).count();', '    let shown = taken.len();'),
 ('search.rs', '        Ok(spill) => Some(spill),', '        Ok(_spill) => None,'),
]
if sys.argv[1]=='apply':
    os.makedirs(bk, exist_ok=True)
    for f in set(m[0] for m in muts): shutil.copy2(base+f, bk+f)
    for f,old,new in muts:
        s=open(base+f).read(); assert s.count(old)==1,(f,old); open(base+f,'w').write(s.replace(old,new))
else:
    for f in os.listdir(bk): shutil.copy2(bk+f, base+f)
