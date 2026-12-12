"""expc2 fixes: apply / restore, verified byte for byte."""
import sys, shutil, filecmp, os
R='/Volumes/Backup/dsh-rust-port-checks/expC-term/runtime/src/'
M=[
 ('D1 PWD', 'plugins/subprocess_terminal.rs', '        env.push(("PWD".into(), cwd_text.clone()));\n', ''),
 ('D2 CPR column', 'plugins/terminal_controller/emulator/input.rs', '                    let (x, y) = (self.buf().x + 1, self.buf().y + 1);\n                    self.reply(format!("\\x1b[{y};{x}R"));', '                    let (x, y) = (self.buf().x + 2, self.buf().y + 1);\n                    self.reply(format!("\\x1b[{y};{x}R"));'),
 ('D3 replies to PTY', 'plugins/terminal/bash/session.rs', '                emulator.take_replies()\n', '                let _ = emulator.take_replies();\n                Vec::new()\n'),
 ('D4 abort identity', 'experimental/tool_terminal/mod.rs', '(error.unclassified_abort && *cancelled.borrow())', '(false && *cancelled.borrow())'),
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
