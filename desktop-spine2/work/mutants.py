# Runtime mutants for stage 2: apply one, run its tests, restore byte for byte.
import subprocess, shutil, filecmp, os, sys
F = os.path.expanduser('~/factory/dsh-rust-port-checks/desktop-spine2')
Q = os.path.expanduser('~/factory/dsh-rust-port-checks/integrator/cargo-q.sh')
env = dict(os.environ, PATH=os.path.expanduser('~/.cargo/bin') + ':' + os.environ['PATH'])
M = [
 ('M1 account origin check', 'runtime/src/desktop_account.rs', 'if destination.origin().ascii_serialization() != self.config.inference_origin\n            ||', 'if false\n            ||', 'desktop_account'),
 ('M2 signed-out signal', 'runtime/src/desktop_account.rs', 'let _ = previous.send(true);', 'let _ = previous;', 'desktop_account'),
 ('M3 credentials facts cwd/env', 'runtime/src/plugins/credentials/local.rs', 'let spec = resolve_spec_in(&config, Path::new(&facts.cwd), env_home.as_deref())?;', 'let _ = (&facts, &env_home); let spec = resolve_spec(&config)?;', 'desktop_root::tests::a_key_the_welcome'),
 ('M4 hide recorded shapes', 'runtime/src/desktop_root.rs', 'if crate::plugins::recorded_only(name) {', 'if false && crate::plugins::recorded_only(name) {', 'desktop_root::tests::the_root_provides'),
 ('M5 refuse segmented store', 'runtime/src/desktop_root.rs', 'if profile.segmented_sessions {', 'if false && profile.segmented_sessions {', 'desktop_root::tests::a_segmented'),
 ('M6 prompt receipts', 'runtime/src/desktop_sessions.rs', 'if session.has_prompt_receipt(prompt.request_id).map_err(busy)? {\n            return Ok(());\n        }\n        if session_is_archived', 'if session_is_archived', 'desktop_sessions'),
 ('M7 continuation gate', 'runtime/src/desktop_sessions.rs', 'if parts.is_empty() && !self.can_continue(agent, prompt.target)? {', 'if false && !self.can_continue(agent, prompt.target)? {', 'desktop_sessions'),
 ('M8 cancel', 'runtime/src/desktop_sessions.rs', 'agent.cancel(crate::agent_inbox_driver::CancelCause::User, true)?;', 'let _ = &agent;', 'desktop_sessions::tests::cancel'),
 ('M9 selection validation', 'runtime/src/desktop_sessions.rs', '        provider\n            .validate_selection(choice)', '        Ok::<(), crate::deepseek_messages::ProviderFailure>(())', 'desktop_sessions::tests::model_selection'),
 ('M10 create flush', 'runtime/src/desktop_sessions.rs', 'agent.session().flush(None).await.map_err(busy)?;', 'let _ = &agent;', 'desktop_sessions::tests::create_reuses'),
 ('M11 roster running', 'runtime/src/desktop_sessions.rs', '.map(|agent| (WireText::from(agent.id().as_str()), agent.status() == AgentStatusKind::Running))', '.map(|agent| (WireText::from(agent.id().as_str()), false))', 'desktop_sessions::tests::cancel'),
 ('M12 prompt part reader', 'runtime/src/live_agents/owner_prompt.rs', '"file" => Self::File {', '"files" => Self::File {', 'desktop_sessions::tests::owner_prompt_parts'),
 ('M14 reminder wake', 'runtime/src/desktop_sessions.rs', '        agent.wake();\n        true', '        let _ = &agent;\n        true', 'desktop_sessions::tests::a_reminder'),
 ('M15 upload bind before dispatch', 'runtime/src/desktop_sessions.rs', '.or_default().bind_returning(&admission.receipt_ids, prompt.request_id);', '.or_default().bind_returning(&[], prompt.request_id);', 'desktop_sessions'),
 ('M16 prompt route', 'runtime/src/desktop_sessions.rs', 'let api_key_route = provider.filter(|provider| provider.route_id() == selected.provider);', 'let api_key_route = provider;', 'desktop_sessions::tests::another_route'),
 ('M17 select route', 'runtime/src/desktop_sessions.rs', 'match provider.filter(|provider| provider.route_id() == selected.provider) {', 'match provider {', 'desktop_sessions::tests::another_route'),
 ('M18 call config', 'runtime/src/desktop_sessions.rs', '                self.llm\n                    .resolve_call_config(&config, &crate::plugin_host::registries::never())\n                    .map_err(|failure| PromptFailure::new("session/model-unavailable", failure.message, None))?;', '                let _ = &config;', 'desktop_sessions::tests::another_route'),
 ('M13 steer target', 'runtime/src/desktop_sessions.rs', 'InboxTarget::NextStep => agent.steer(message),', 'InboxTarget::NextStep => agent.followup(message),', 'desktop_sessions'),
]
only = sys.argv[1:]
for name, path, old, new, filt in M:
    if only and name.split()[0] not in only: continue
    p = os.path.join(F, path); bak = p + '.mutbak'
    src = open(p).read()
    if src.count(old) != 1:
        print(name, 'PATTERN', src.count(old)); continue
    shutil.copy2(p, bak)
    open(p, 'w').write(src.replace(old, new))
    r = subprocess.run([Q, 'test', '--offline', '--manifest-path', 'runtime/Cargo.toml', '--lib', '--', filt], cwd=F, env=env, capture_output=True, text=True)
    shutil.copyfile(bak, p); os.remove(bak)
    same = filecmp.cmp(p, p) and open(p).read() == src
    out = r.stdout + r.stderr
    status = 'CAUGHT' if 'test result: FAILED' in out else ('BUILD-FAIL' if 'error[' in out or 'error:' in out and 'test result' not in out else 'SURVIVED')
    print(name, status, 'restored' if same else 'NOT RESTORED', flush=True)
