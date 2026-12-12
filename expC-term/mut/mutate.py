import os as _factory_os
# Parent folder of dsh-rust-port and dsh-rust-port-checks, from this file's location; run as text
# (python3 - / exec) it comes from DSH_FACTORY, which the calling shell script sets.
_factory_file = globals().get('__file__')
FACTORY = (_factory_os.path.realpath(_factory_os.path.join(_factory_os.path.dirname(_factory_os.path.abspath(_factory_file)), '../../..'))
           if _factory_file and _factory_os.path.isfile(_factory_file) else _factory_os.environ['DSH_FACTORY'])
"""apply: back up and apply every mutation; restore: put the originals back and verify byte for byte."""
import sys, shutil, filecmp, os
R=f'{FACTORY}/dsh-rust-port-checks/expC-term/runtime/src/plugins/'
M=[
 ('M1 emulator width', 'terminal_controller/emulator/unicode.rs', None, None),
 ('M2 typed takeover', 'terminal_controller/terminal.rs', 'let take = typed == Some(true) && state.info.control == TerminalParty::Agent;', 'let take = false && typed == Some(true) && state.info.control == TerminalParty::Agent;'),
 ('M3 session capacity', 'terminal_controller/controller.rs', 'if ids.len() as f64 >= self.config.max_terminals {', 'if ids.len() as f64 > self.config.max_terminals {'),
 ('M4 TERM', 'subprocess_terminal.rs', 'env.push(("TERM".into(), spec.terminal_type.clone()));', 'env.push(("TERM".into(), "dumb".into()));'),
 ('M5 duplicate name', 'terminal/mod.rs', '.any(|record| key(&record.owner) == owner_key && record.name.as_deref() == Some(name))', '.any(|record| key(&record.owner) == owner_key && record.name.as_deref() == Some("\\u{0}"))'),
 ('M6 args shape', 'terminal_controller/remote.rs', 'if missing.is_empty() && extra.is_empty() {', 'if missing.is_empty() {'),
 ('M7 bash hook', 'subprocess_terminal.rs', '"      local activity=idle".into(),', '"      local activity=busy".into(),'),
]
cmd=sys.argv[1]
if cmd=='apply':
    for name,f,a,b in M:
        p=R+f
        if not os.path.exists(p+'.orig'): shutil.copy2(p,p+'.orig')
        s=open(p).read()
        if a is None:
            # M1: report every character from U+1100 up as width 1
            key='pub fn wcwidth(num: u32) -> u32 {'
            assert s.count(key)==1
            s=s.replace(key, key+'\n    if num >= 0x1100 { return 1; }',1)
        else:
            assert s.count(a)==1,(name,s.count(a))
            s=s.replace(a,b)
        open(p,'w').write(s); print('applied',name)
elif cmd=='restore':
    ok=True
    for f in sorted({m[1] for m in M}):
        p=R+f
        shutil.copy2(p+'.orig',p); same=filecmp.cmp(p,p+'.orig',shallow=False); os.remove(p+'.orig')
        print('restored',f,'identical' if same else 'DIFFERS'); ok&=same
    sys.exit(0 if ok else 1)
