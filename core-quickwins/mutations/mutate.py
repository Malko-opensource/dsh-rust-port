#!/usr/bin/env python3
"""Apply one mutation at a time, run its filtered tests, restore byte for byte."""
import subprocess, sys, os, shutil, filecmp
ROOT = os.path.expanduser('~/factory/dsh-rust-port-checks/core-quickwins')
SRC = ROOT + '/runtime/src/'
Q = os.path.expanduser('~/factory/dsh-rust-port-checks/integrator/cargo-q.sh')
M = [
 ('credentials notices delivered in place', 'plugins/credentials/local.rs',
  'match self.host.as_ref().filter(|_| !crate::host_thread::is_host_thread()) {', 'match None::<&crate::mailbox::Mailbox> {',
  'credentials::tests::change_notifications_run_on_the_host_thread'),
 ('prompt images not replaced by references', 'sdk_cli/server.rs',
  '        let store = crate::plugins::attachments::attachments(&self.ctx)\n            .ok_or("SDK image prompt requires an attachment store")?;',
  '        if true { return Ok(Value::Array(items)); }\n        let store = crate::plugins::attachments::attachments(&self.ctx)\n            .ok_or("SDK image prompt requires an attachment store")?;',
  'sdk_cli::server::tests::admits_sdk_images'),
 ('command attachments not admitted', 'plugin_host/registries/commands.rs',
  'Ok(blocks) => attachments = blocks,', 'Ok(_blocks) => {}',
  'sdk_cli::server::tests::admits_named_images'),
 ('refused admission thrown instead of settled', 'plugin_host/registries/commands.rs',
  'Err(Admission::Refused(text)) => return settle(CommandResult::Error { text }),', 'Err(Admission::Refused(text)) => return Err(text),',
  'sdk_cli::server::tests::a_refused_command_attachment'),
 ('resume preset not applied in setup', 'sdk_cli/server.rs',
  'Box::pin(async move { permissions.set(&agent, &mode) })', 'Box::pin(async move { let _ = (&permissions, &mode, &agent); Ok(()) })',
  'sdk_cli::server::tests::applies_an_explicit_permission_preset'),
 ('resume preset not resolved up front', 'sdk_cli/server.rs',
  '                permissions.resolve(mode)?;\n', '',
  'sdk_cli::server::tests::rejects_unsupported_permission_overrides'),
 ('mcp host hop runs in place', 'plugins/mcp/client/status.rs',
  '    pub async fn on_host<T: Send + \'static>(&self, job: impl FnOnce() -> T + Send + \'static) -> Result<T, String> {\n        if crate::host_thread::is_host_thread() {',
  '    pub async fn on_host<T: Send + \'static>(&self, job: impl FnOnce() -> T + Send + \'static) -> Result<T, String> {\n        if true {',
  'plugins::mcp::tests::manager_host_work_runs_on_the_host_thread'),
 ('mcp blocked apply lane ignored', 'plugins/mcp/client/status.rs',
  '        let lane = self.apply_lane.lock().unwrap();\n        let Some(sender) = lane.as_ref() else {',
  '        let lane = self.apply_lane.lock().unwrap();\n        let Some(sender) = lane.as_ref().filter(|_| false) else {',
  'plugins::mcp::tests::a_blocked_apply_registers'),
  ('credentials notices delivered per operation', 'plugins/credentials/local.rs',
  '        let notices = std::mem::take(&mut *self.notices.lock().unwrap());',
  '        let notices = { let mut all = self.notices.lock().unwrap(); let n = all.len(); all.drain(n.saturating_sub(1)..).collect::<Vec<_>>() };',
  'credentials::tests::notices_keep_operation_order'),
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
