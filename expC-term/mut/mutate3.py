import os as _factory_os
# Parent folder of dsh-rust-port and dsh-rust-port-checks, from this file's location; run as text
# (python3 - / exec) it comes from DSH_FACTORY, which the calling shell script sets.
_factory_file = globals().get('__file__')
FACTORY = (_factory_os.path.realpath(_factory_os.path.join(_factory_os.path.dirname(_factory_os.path.abspath(_factory_file)), '../../..'))
           if _factory_file and _factory_os.path.isfile(_factory_file) else _factory_os.environ['DSH_FACTORY'])
"""Part 3 (node-pty fork/exec, terminal-panel): apply / restore, verified byte for byte."""
import sys, shutil, filecmp, os
R=f'{FACTORY}/dsh-rust-port-checks/expC-term/runtime/src/'
M=[
 ('C1 macOS silent', 'plugins/subprocess_terminal.rs', 'let silent = cfg!(any(target_os = "macos", target_os = "ios"));', 'let silent = false;'),
 ('C2 ENOEXEC via sh', 'plugins/subprocess_terminal.rs', '                    if errno == libc::ENOEXEC {\n', '                    if errno == libc::ENOEXEC && false {\n'),
 ('P1 shell foreground', 'experimental/terminal_panel/session.rs', 'foreground.is_some_and(|f| f.process_group_id == terminal.pid() || f.input_waiting)', 'foreground.is_some_and(|f| f.process_group_id != terminal.pid() && f.input_waiting)'),
 ('P2 sorted roots', 'experimental/terminal_panel/session.rs', '        roots.sort();\n', ''),
 ('P3 subagent refusal', 'experimental/terminal_panel/mod.rs', 'if spec.owner.header().get("origin").and_then(Value::as_str) == Some("subagent") {', 'if spec.owner.header().get("origin").and_then(Value::as_str) == Some("nobody") {'),
 ('P4 truncation marker', 'experimental/terminal_panel/mod.rs', 'let marker = if page.truncated { TRUNCATED } else { "" };', 'let marker = "";'),
 ('P5 interrupt on cancel', 'experimental/terminal_panel/session.rs', '            self.interrupt();\n', ''),
]
only=set(sys.argv[2:])
if only: M=[m for m in M if m[0].split()[0] in only]
cmd=sys.argv[1]
if cmd=='apply':
    for name,f,a,b in M:
        p=R+f
        if not os.path.exists(p+'.orig'): shutil.copy2(p,p+'.orig')
        s=open(p).read(); assert s.count(a)==1,(name,s.count(a)); open(p,'w').write(s.replace(a,b)); print('applied',name)
else:
    ok=True
    for f in sorted({m[1] for m in M}):
        p=R+f; shutil.copy2(p+'.orig',p); same=filecmp.cmp(p,p+'.orig',shallow=False); os.remove(p+'.orig'); print('restored',f,'identical' if same else 'DIFFERS'); ok&=same
    sys.exit(0 if ok else 1)
