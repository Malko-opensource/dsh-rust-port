import os as _factory_os
# Parent folder of dsh-rust-port and dsh-rust-port-checks, from this file's location; run as text
# (python3 - / exec) it comes from DSH_FACTORY, which the calling shell script sets.
_factory_file = globals().get('__file__')
FACTORY = (_factory_os.path.realpath(_factory_os.path.join(_factory_os.path.dirname(_factory_os.path.abspath(_factory_file)), '../../..'))
           if _factory_file and _factory_os.path.isfile(_factory_file) else _factory_os.environ['DSH_FACTORY'])
import sys, shutil, os, filecmp
SRC=f'{FACTORY}/dsh-rust-port-checks/rust-spine/work/runtime/src/'
BAK=f'{FACTORY}/dsh-rust-port-checks/rust-spine/mut/bak/'
A=[
 ('plugin_host/remote_stream.rs','                self.failed = true;\n',''),
 ('plugins/agent_loop.rs','self.get(id).map(|agent| agent.scope.clone())','self.get(id).and(None)'),
 ('plugins/session_persistence_jsonl.rs','seq >= from && seq < end','seq > from && seq < end'),
 ('plugin_host/registries/agents.rs','"step/end" => self.last_step_boundary = seq.map(|seq| ("end", seq))','"step/end" => self.last_step_boundary = seq.map(|seq| ("start", seq))'),
 ('plugin_host/registries/projections.rs','failure = Some(error);\n                break;','failure = Some(error);\n                cell.cursor += 1;\n                break;'),
 ('plugin_host/invocation.rs','let initiator = super::initiator::Initiator::captured();','let initiator: Option<Option<std::sync::Arc<str>>> = None;'),
 ('plugin_host/registries/llm.rs','.take(8)','.take(7)'),
 ('plugin_host/fiber.rs','self.deferred.lock().unwrap().push(work);','drop(work);'),
]
B=[
 ('plugin_host/fiber.rs','                let label = self.label();\n                let started = catch_unwind(AssertUnwindSafe(first));','                let _drained: Vec<_> = self.effects.lock().unwrap().drain(..).collect();\n                let label = self.label();\n                let started = catch_unwind(AssertUnwindSafe(first));'),
 ('plugin_host/fiber.rs','matches!(fiber.state(), FiberState::Active | FiberState::Loading)','true || matches!(fiber.state(), FiberState::Active | FiberState::Loading)'),
 ('plugins/agent_loop.rs','crate::plugin_host::Initiator::with(&id, agent.drive()).await','{ let _ = id; agent.drive().await }'),
]
C=[
 ('sdk_cli.rs','    mailbox.stopped().await;\n',''),
 ('mailbox.rs','                            let _guard = guard;\n',''),
 ('plugin_host/loader.rs','this.ctx.root().settle_scope(fiber.id).await;','let _ = fiber;'),
]
mode, batch = sys.argv[1], {'A':A,'B':B,'C':C}[sys.argv[2]]
files = sorted({f for f,_,_ in batch})
if mode=='apply':
    os.makedirs(BAK, exist_ok=True)
    for f in files:
        dst=BAK+f.replace('/','__'); shutil.copy2(SRC+f, dst)
    for f,old,new in batch:
        s=open(SRC+f).read(); assert s.count(old)==1,(f,old[:50]); open(SRC+f,'w').write(s.replace(old,new))
    print('applied', len(batch))
else:
    for f in files:
        shutil.copy2(BAK+f.replace('/','__'), SRC+f)
        assert filecmp.cmp(BAK+f.replace('/','__'), SRC+f, shallow=False)
    print('restored', files)
