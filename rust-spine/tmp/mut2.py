import os as _factory_os
# Parent folder of dsh-rust-port and dsh-rust-port-checks, from this file's location; run as text
# (python3 - / exec) it comes from DSH_FACTORY, which the calling shell script sets.
_factory_file = globals().get('__file__')
FACTORY = (_factory_os.path.realpath(_factory_os.path.join(_factory_os.path.dirname(_factory_os.path.abspath(_factory_file)), '../../..'))
           if _factory_file and _factory_os.path.isfile(_factory_file) else _factory_os.environ['DSH_FACTORY'])
import sys
root=f'{FACTORY}/dsh-rust-port-checks/rust-spine/work/runtime/src/'
edits={
 'plugins/agent_loop.rs':[
  ("""            fn drop(&mut self) {
                self.agent.publication.send_replace(false);""","""            fn drop(&mut self) {
                if self.done {
                    self.agent.publication.send_replace(false);
                }"""),
  ("""if *self.caller.borrow() || activity.maintenance {""","""if *self.caller.borrow() {"""),
  ("""if activity.running && !activity.settling && !activity.maintenance {""","""if activity.running && !activity.settling {"""),
 ],
 'plugins/session_persistence_jsonl.rs':[
  ("""            let _ = holds.wait_for(|count| *count == 0).await;""","""            let _ = &mut holds;"""),
 ],
 'session_history.rs':[
  ("""        for LogicalEvent { row, name, record: (event, inherited, sources), .. } in events {
            self.commit(""","""        for LogicalEvent { row, name, record: (event, inherited, sources), .. } in events {
            self.project_image_offload(&row, &name)?;
            self.commit("""),
 ],
}
for f,reps in edits.items():
    p=root+f; s=open(p).read()
    for old,new in reps:
        assert s.count(old)==1,(f,old[:60]); s=s.replace(old,new)
    open(p,'w').write(s)
print("mutated")
