import sys, os, shutil, filecmp
B='/Volumes/Backup/dsh-rust-port-checks/core-plugin-manager/runtime/src/plugins/'
BAK='/Volumes/Backup/dsh-rust-port-checks/core-plugin-manager/work/mut/bak/'
M=[
 ('plugin_manager/service.rs','                Err(Failure::Cancelled) => {\n                    result.insert("application".into(), json!("cancelled"));\n                }\n','                Err(Failure::Cancelled) => {\n                    result.insert("application".into(), json!("cancelled"));\n                }\n                Err(Failure::Manager { code, message }) => return Err(Failure::Manager { code, message }),\n','service_tests::a_profile_read_failure_in_remove'),
 ('plugin_manager/process.rs','            if super::run_tree::tree_alive(tree, &mut Default::default()) {\n                kill(pid, true, true);','            if super::run_tree::tree_alive(tree, &mut Default::default()) {\n                let _ = pid;','escalation_tests::kills_a_descendant'),
 ('plugin_manager/process.rs','            if outcome.failure.is_none() {\n                outcome.failure = Some(error);\n            }','            let _ = error;','escalation_tests::a_failing_consumer'),
 ('plugin_manager/profile.rs','    layers.into_iter().map(|layer| layer.package).collect()','    let _ = layers;\n    bundle_selection(&manifest)','service_tests::started_bundles_are_the_layers'),
 ('plugin_manager/profile.rs','    patches.extend(read_patch_file(&profile.home.join("cordis.patch.yml"))?);\n','','service_tests::the_composition_reads_the_home_patch'),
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
