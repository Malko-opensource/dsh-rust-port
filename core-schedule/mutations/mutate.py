#!/usr/bin/env python3
"""Apply one mutation at a time, run the schedule tests, restore byte for byte (cmp)."""
import subprocess, sys, shutil, filecmp, os
R = os.path.expanduser('~/factory/dsh-rust-port-checks/core-schedule/runtime')
M = [
 ('guidance-always', 'src/plugins/schedule/tool.rs', 'if available {\n                        MANAGEMENT_AUTHORIZATION.into()', 'if true {\n                        MANAGEMENT_AUTHORIZATION.into()'),
 ('code-filter', 'src/plugins/schedule/tool.rs', 'if codes.contains(&code.as_str()) =>', 'if !code.is_empty() =>'),
 ('id-first', 'src/plugins/schedule/tool.rs', '    if let Some(id) = entry.get("id") {\n        out.insert("id".into(), id.clone());\n    }\n', ''),
 ('child-refusal', 'src/plugins/schedule/tool.rs', 'Ok(depth) if depth > 0 =>', 'Ok(depth) if depth > 5 =>'),
 ('concurrency-kind', 'src/plugins/schedule/tool.rs', 'matches!(self.0.kind, Kind::List | Kind::View) && self.0.valid(args)', 'self.0.valid(args)'),
 ('card-validity', 'src/plugins/schedule/tool.rs', '        if !self.0.valid(args) {\n            return None;\n        }\n', ''),
 ('actor-involved', 'src/schedule_activity/management.rs', 'let mut involved: Vec<_> = actor.into_iter().collect();', 'let mut involved: Vec<WireText> = Vec::new(); drop(actor);'),
 ('update-actor', 'src/schedule_activity/management.rs', '    involved.extend(actor.cloned());\n', ''),
 ('notice-skips-actor', 'src/plugins/schedule/mod.rs', 'if Some(session.as_str()) == actor {', 'if Some(session.as_str()) == actor && false {'),
 ('notice-flush-idle', 'src/plugins/schedule/mod.rs', 'let needs_flush = agent.status() == AgentStatusKind::Idle;', 'let needs_flush = true;'),
 ('live-depth', 'src/schedule_activity/management.rs', '.or_else(|| self.live_depth.as_ref().and_then(|depth| depth(id)));', ';'),
 ('target-kind', 'src/schedule_activity.rs', '"new_once" => Target::NewOnce { session_id: session, create },', '"new_once" => Target::New { create },'),
 ('offset-round', 'src/plugins/schedule/local_time.rs', '(offset as f64 / 60.0).round() as i64', 'offset / 60'),
 ('canceled', 'src/plugins/schedule/mod.rs', "    if signal.is_some_and(|signal| *signal.borrow()) {", "    if signal.is_some_and(|signal| *signal.borrow() && false) {"),
 ('delete-notice', 'src/plugins/schedule/mod.rs', 'self.notify(&reply["id"], &removed.involved_session_ids, &removed.title, actor, ChangeKind::Deleted);', 'drop(removed);'),
 ('changed-hook', 'src/plugins/schedule/mod.rs', '    fn committed(&self, entry: &Value, actor: Option<&str>, change: ChangeKind) {\n        (self.hooks.changed)();', '    fn committed(&self, entry: &Value, actor: Option<&str>, change: ChangeKind) {'),
 ('output-validation', 'src/plugins/schedule/tool.rs', 'let violations = validate(self.kind.output(), &value, "");', 'let violations: Vec<String> = Vec::new();'),
 ('target-preset', 'src/plugins/schedule/tool.rs', 'create.insert("agentPreset".into(), preset.into());', 'drop(preset);'),
 ('notice-drain', 'src/plugins/schedule/mod.rs', '                notices.push(notice);', '                drop(notice);'),
 ('target-duplicate', 'src/schedule_activity.rs', '                    if fields.contains_key(&key) {', '                    if fields.contains_key(&key) && false {'),
]
only = sys.argv[1:]
for name, path, old, new in M:
    if only and name not in only: continue
    p = os.path.join(R, path); bak = p + '.mutbak'
    s = open(p).read()
    if s.count(old) != 1: print(name, 'ANCHOR', s.count(old)); continue
    shutil.copyfile(p, bak)
    pristine = open(p, 'rb').read()
    open(p, 'w').write(s.replace(old, new))
    try:
        r = subprocess.run(['../../integrator/cargo-q.sh', 'test', '--offline', '--lib', '--', 'plugins::schedule', 'schedule_activity::tests'], cwd=R, capture_output=True, text=True)
        out = r.stdout + r.stderr
        failed = [l.split()[1] for l in out.splitlines() if l.startswith('test ') and l.endswith('FAILED')]
        if 'error[' in out or 'error:' in out and 'could not compile' in out: print(name, 'COMPILE-ERROR')
        else: print(name, 'CAUGHT' if failed else 'SURVIVED', failed[:3])
    finally:
        shutil.move(bak, p); os.utime(p)
        print('  restored byte for byte:', open(p, 'rb').read() == pristine)
