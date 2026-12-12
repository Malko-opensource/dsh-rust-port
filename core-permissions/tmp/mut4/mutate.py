import os as _factory_os
# Parent folder of dsh-rust-port and dsh-rust-port-checks, from this file's location; run as text
# (python3 - / exec) it comes from DSH_FACTORY, which the calling shell script sets.
_factory_file = globals().get('__file__')
FACTORY = (_factory_os.path.realpath(_factory_os.path.join(_factory_os.path.dirname(_factory_os.path.abspath(_factory_file)), '../../../..'))
           if _factory_file and _factory_os.path.isfile(_factory_file) else _factory_os.environ['DSH_FACTORY'])
import sys, shutil, os, re
root=f'{FACTORY}/dsh-rust-port-checks/core-permissions/runtime/src/plugins/permissions/'
bak=f'{FACTORY}/dsh-rust-port-checks/core-permissions/tmp/mut4/orig/'
files=['user_questions/timed_wait.rs','user_questions/mod.rs','sandbox_local/mod.rs','sandbox.rs','permission_presets.rs']
M=[
 ('user_questions/timed_wait.rs',"self.watcher = Some(wait.watch_release(claim, &self.signal));","let _ = &self.watcher;"),
 ('user_questions/mod.rs',"""        let (waits, owner, call_id) = (self.waits.clone(), Arc::downgrade(agent), call_id.to_owned());
        Ok(WaitClaim::lookup(
            move || {
                let agent = owner.upgrade()?;
                wait_in(&waits.lock().unwrap(), &agent, &call_id)
            },
            signal,
        ))""","""        let found = self.wait_of(agent, call_id);
        Ok(WaitClaim::lookup(move || found, signal))"""),
 ('user_questions/mod.rs',"            if waits.closed {","            if false && waits.closed {"),
 ('user_questions/mod.rs',"        self.0.iter_mut().find(|(owner, _)| same_instance(owner, agent)).map(|(_, calls)| calls)","        self.0.iter_mut().find(|(owner, _)| owner.upgrade().is_some_and(|live| live.id() == agent.id())).map(|(_, calls)| calls)"),
 ('user_questions/mod.rs',"        let index = match self.0.iter().position(|(owner, _)| same_instance(owner, agent)) {","        let index = match self.0.iter().position(|(owner, _)| owner.upgrade().is_some_and(|live| live.id() == agent.id())) {"),
 ('user_questions/mod.rs',"""            if calls.contains_key(call_id) {
                return Err(queued_error());
            }
            calls.insert(call_id.to_owned(), QueuedReply { message_id: message_id.clone(), claimed_turn: None });""","""            calls.insert(call_id.to_owned(), QueuedReply { message_id: message_id.clone(), claimed_turn: None });"""),
 ('sandbox_local/mod.rs',"        .and_then(raw_error_code)","        .and_then(|_: i32| None::<&'static str>)"),
 ('sandbox.rs',"""    raw.into_string().map_err(|raw| {
        std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            format!("{what} is not valid Unicode: {}", raw.to_string_lossy()),
        )
    })""","""    let _ = what;
    Ok(raw.to_string_lossy().into_owned())"""),
 ('permission_presets.rs',"        let _switching = self.switches.enter();","""        let gate: &'static SwitchGate = {
            static GATES: std::sync::OnceLock<Mutex<std::collections::HashMap<String, &'static SwitchGate>>> = std::sync::OnceLock::new();
            *GATES.get_or_init(Default::default).lock().unwrap().entry(session.id()).or_insert_with(|| Box::leak(Box::default()))
        };
        let _switching = gate.enter();"""),
]
if sys.argv[1]=='apply':
    os.makedirs(bak+'user_questions',exist_ok=True); os.makedirs(bak+'sandbox_local',exist_ok=True)
    for f in files: shutil.copy(root+f,bak+f)
    for f,a,b in M:
        s=open(root+f).read(); assert s.count(a)==1,(f,a); open(root+f,'w').write(s.replace(a,b))
    print('applied',len(M))
else:
    for f in files: shutil.copy(bak+f,root+f)
    print('reverted')
