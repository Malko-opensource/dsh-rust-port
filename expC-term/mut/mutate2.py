import os as _factory_os
# Parent folder of dsh-rust-port and dsh-rust-port-checks, from this file's location; run as text
# (python3 - / exec) it comes from DSH_FACTORY, which the calling shell script sets.
_factory_file = globals().get('__file__')
FACTORY = (_factory_os.path.realpath(_factory_os.path.join(_factory_os.path.dirname(_factory_os.path.abspath(_factory_file)), '../../..'))
           if _factory_file and _factory_os.path.isfile(_factory_file) else _factory_os.environ['DSH_FACTORY'])
"""Slice 2 (expc1 fixes + terminal-bash): apply / restore, verified byte for byte."""
import sys, shutil, filecmp, os
R=f'{FACTORY}/dsh-rust-port-checks/expC-term/runtime/src/plugins/'
M=[
 ('B1 inherited fds', 'subprocess_terminal.rs', '                close_inherited_fds(close_limit);\n', '                let _ = close_limit;\n'),
 ('B2 termios', 'subprocess_terminal.rs', 'libc::forkpty(&mut master, std::ptr::null_mut(), &mut termios, &mut size)', 'libc::forkpty(&mut master, std::ptr::null_mut(), std::ptr::null_mut(), &mut size)'),
 ('B3 in-flight write', 'terminal_controller/terminal.rs', '                self.handle.write(data).await?;\n            }\n            TerminalInput::Resize', '                let _ = self.handle.write(data);\n            }\n            TerminalInput::Resize'),
 ('B4 strict request', 'terminal_controller/remote.rs', 'if object.keys().any(|key| !matches!(key.as_str(), "id" | "shellPath" | "cols" | "rows")) {', 'if object.keys().any(|key| key.is_empty()) {'),
 ('B5 sanitizer OSC end', 'terminal/bash/sanitize.rs', '(Some(bel), Some(st)) => Some((bel + 1).min(st + 2)),', '(Some(bel), Some(st)) => Some((bel + 1).max(st + 2)),'),
 ('B6 prompt marker', 'terminal/bash/session.rs', '        if sanitized.prompt {\n            state.prompt_seen = true;', '        if sanitized.prompt {\n            state.prompt_seen = false;'),
 ('B7 line cap', 'terminal/bash/session.rs', '|| self.max_lines.is_some_and(|max| self.newlines >= max))', '|| self.max_lines.is_some_and(|max| self.newlines > max))'),
 ('B8 handoff check', 'terminal/bash/mod.rs', '    if config.handoff_grace_ms < config.poll_interval_ms {', '    if config.handoff_grace_ms < 0.0 {'),
]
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
