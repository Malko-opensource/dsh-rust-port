import sys, shutil, os, filecmp
HERE=os.path.dirname(os.path.realpath(__file__))
SRC=os.path.realpath(HERE+'/../work/runtime/src')+'/'
BAK=HERE+'/bak56/'
D=[
 ('plugins/agent_loop.rs','        let handle = self.handle();\n        for listener in agents.ctx.listeners_for::<AgentDisposed>(&self.id) {','        agents.persistence.release(&self.session);\n        let handle = self.handle();\n        for listener in agents.ctx.listeners_for::<AgentDisposed>(&self.id) {'),
 ('plugin_host/context.rs','.filter(|hook| hook.name == name && hook.owner == owner)','.filter(|hook| hook.name == name && (hook.owner == owner || owner > 0))'),
 ('plugin_host/fiber.rs','                Value::Null => Some(empty.clone()),\n',''),
]
E=[('plugin_host/fiber.rs','                for validate in own.listeners_owned::<super::events::InternalConfig>(self.id) {','                for validate in own.listeners_owned::<super::events::InternalConfig>(self.id).into_iter().take(0) {')]
F=[('plugin_host/loader.rs','                    && same_except_config(&entry.options, &own_options(map))\n','')]
G=[('plugin_host/fiber.rs','        *self.config.lock().unwrap() = Some(candidate.clone());\n        for listener','        for listener')]
H=[('plugin_host/fiber.rs','        if !equal_except_volatile(&current, &candidate, &paths) {\n            return ConfigUpdate::Restart;\n        }\n','')]
I=[
 ('plugin_host/registries/llm.rs','            resolved.max_tokens = info.default_max_tokens;','            resolved.max_tokens = None;'),
]
J=[
 ('plugin_host/registries/llm.rs','                    if !reasoning.efforts.contains(&effective) {','                    if false && !reasoning.efforts.contains(&effective) {'),
]
K=[
 ('plugin_host/registries/llm.rs','                if let Some(requested) = &config.reasoning_effort {\n                    return Err(unsupported(requested));','                if let Some(requested) = &config.reasoning_effort {\n                    let _ = (requested, &unsupported);'),
 ('plugin_host/registries/llm.rs','&& text("id").is_some_and(|id| seen.insert(id.to_owned()));','&& text("id").is_some_and(|id| { seen.insert(id.to_owned()); true });'),
]
mode, batch = sys.argv[1], {'D':D,'E':E,'F':F,'G':G,'H':H,'I':I,'J':J,'K':K}[sys.argv[2]]
files = sorted({f for f,_,_ in batch})
if mode=='apply':
    os.makedirs(BAK, exist_ok=True)
    for f in files: shutil.copy2(SRC+f, BAK+f.replace('/','__'))
    for f,old,new in batch:
        s=open(SRC+f).read(); assert s.count(old)==1,(f,old[:50]); open(SRC+f,'w').write(s.replace(old,new))
    print('applied', len(batch))
else:
    for f in files:
        shutil.copy2(BAK+f.replace('/','__'), SRC+f)
        assert filecmp.cmp(BAK+f.replace('/','__'), SRC+f, shallow=False)
    print('restored', len(files))
