import sys
root='/Volumes/Backup/dsh-rust-port-checks/rust-spine/work/runtime/src/'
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
