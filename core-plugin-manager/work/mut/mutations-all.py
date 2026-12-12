import sys, os, shutil, filecmp
B='/Volumes/Backup/dsh-rust-port-checks/core-plugin-manager/runtime/src/plugins/'
BAK='/Volumes/Backup/dsh-rust-port-checks/core-plugin-manager/work/mut/bak/'
M=[
 ('plugin_inventory/mod.rs','        uid: (fiber.state() != crate::plugin_host::FiberState::Disposed).then_some(fiber.id),','        uid: None,','plugin_inventory::tests::reads_the_live_loader_entries'),
 ('plugin_inventory/mod.rs','    ctx.get::<crate::plugin_host::loader::LiveLoader>(LIVE_LOADER)\n        .map(|loader| loader.entries().into_iter().map(from_mounted).collect())\n        .unwrap_or_default()','    Vec::new()','service_tests::lists_plugins_from_the_live_loader'),
]
cmd=sys.argv[1]
if cmd=='apply':
    os.makedirs(BAK,exist_ok=True)
    for f,old,new,_ in M:
        p=B+f; b=BAK+f.replace('/','__')
        if not os.path.exists(b): shutil.copy2(p,b)
        s=open(p).read(); assert s.count(old)==1,(f,old,s.count(old))
        open(p,'w').write(s.replace(old,new))
    print('applied',len(M))
elif cmd=='restore':
    for f,_,_,_ in M:
        p=B+f; b=BAK+f.replace('/','__')
        if os.path.exists(b): shutil.copy(b,p); os.remove(b)
    for f,_,_,_ in M:
        print(f, 'same' if not os.path.exists(BAK+f.replace('/','__')) else 'bak-left')
elif cmd=='check':
    log=open(sys.argv[2],errors='replace').read()
    for f,_,_,t in M:
        caught=any(('FAILED' in l and t in l) for l in log.splitlines())
        print(('CAUGHT  ' if caught else 'SURVIVED'),t)
