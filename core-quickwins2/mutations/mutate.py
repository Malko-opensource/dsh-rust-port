#!/usr/bin/env python3
"""Apply one mutation at a time, run its filtered tests, restore byte for byte."""
import subprocess, sys, os, shutil, filecmp
ROOT = os.path.expanduser('~/factory/dsh-rust-port-checks/core-quickwins2')
SRC = ROOT + '/runtime/src/'
Q = os.path.expanduser('~/factory/dsh-rust-port-checks/integrator/cargo-q.sh')
M = [
 ('restore marker not appended', 'plugins/agent_loop.rs',
  '            .and_then(|()| session.end_restored_seed())\n', '',
  'resume_marks_the_restored_seed'),
 ('restore marker appended even after a marker', 'sqlite_sessions/buffer.rs',
  '        if !marked {\n            self.append_locked(', '        if !marked || true {\n            self.append_locked(',
  'resume_marks_the_restored_seed'),
 ('route not re-selected on resume', 'sdk_cli/server.rs',
  '                    agent.model_select(&resumed_selection(selected, agent.model_current()))',
  '                    { let _ = (selected, &agent); Ok(()) }',
  'resume_marks_the_restored_seed'),
 ('restored effort not carried', 'sdk_cli/server.rs',
  '            selection.reasoning_effort = previous.reasoning_effort;', '            let _ = previous;',
  'applies_the_initialized_route_and_effort_on_resume'),
 ('restored effort carried across models', 'sdk_cli/server.rs',
  '            previous.provider == selection.provider && previous.model == selection.model',
  '            previous.provider == selection.provider',
  'applies_the_initialized_route_and_effort_on_resume'),
 ('series flag ignored by the agent loop', 'plugins/agent_loop.rs',
  '                starts_series: std::mem::take(&mut starts_series),', '                starts_series: { let _ = &mut starts_series; false },',
  'request_series'),
 ('goal round does not start a series', 'plugins/agentflow/goal_round_driver.rs',
  '        input.starts_request_series.store(true, Ordering::SeqCst);\n', '',
  'round_cap'),
 ('plan command only when commands precede plan mode', 'plugins/agentflow/plan_mode.rs',
  '        ctx.plugin(Arc::new(PlanCommand(controller.clone())), Value::Null, Default::default())?;',
  '        if ctx.get::<Commands>("commands").is_some() { ctx.plugin(Arc::new(PlanCommand(controller.clone())), Value::Null, Default::default())?; }',
  'plan_registers_only'),
]
env = dict(os.environ, PATH=os.path.expanduser('~/.cargo/bin') + ':/opt/homebrew/bin:' + os.environ['PATH'])
only = sys.argv[1:]
for i, (name, rel, old, new, flt) in enumerate(M):
    if only and str(i) not in only: continue
    path = SRC + rel; backup = ROOT + '/mutations/pristine.' + rel.replace('/', '_')
    shutil.copyfile(path, backup)
    text = open(path).read()
    assert text.count(old) == 1, (name, text.count(old))
    open(path, 'w').write(text.replace(old, new))
    try:
        r = subprocess.run([Q, 'test', '--offline', '--manifest-path', 'runtime/Cargo.toml', '--lib', '--', flt],
                           cwd=ROOT, env=env, capture_output=True, text=True)
        out = r.stdout + r.stderr
        caught = r.returncode != 0
        summary = [l for l in out.splitlines() if l.startswith('test result') or l.startswith('error[')][:2]
        print(f'M{i} {name}: {"CAUGHT" if caught else "SURVIVED"} {summary}', flush=True)
    finally:
        shutil.copyfile(backup, path)
        assert filecmp.cmp(backup, path, shallow=False)
        os.utime(path)
