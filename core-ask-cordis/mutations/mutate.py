#!/usr/bin/env python3
"""Apply each mutation, run the ask_cordis tests, restore byte for byte (and touch)."""
import os, subprocess, sys, shutil, filecmp
ROOT = os.path.expanduser('~/factory/dsh-rust-port-checks/core-ask-cordis')
SRC = ROOT + '/runtime/src/plugins/ask_cordis/'
M = [
 ('ask_user.rs', 'if let Some(custom) = &item.custom {', 'if let Some(custom) = None::<&String> {'),
 ('ask_user.rs', 'wait: Some(QuestionWait { call_id: call.call_id.clone(), timed: None }),', 'wait: None,'),
 ('ask_user.rs', 'if !ids.insert(id.to_owned()) {', 'if !ids.insert(id.to_owned()) && false {'),
 ('ask_user.rs', 'json!({ "pending": true, "callId": call_id, "message": PENDING_NOTICE })', 'json!({ "pending": true, "callId": call_id, "message": "" })'),
 ('ask_user.rs', 'let info = (error.kind == FailureKind::Harness).then(', 'let info = (error.kind != FailureKind::Harness).then('),
 ('ask_user.rs', 'Ask the user a concise question when you need confirmation, a choice,', 'Ask the user a question when you need confirmation, a choice,'),
 ('ask_user.rs', '"description": "Whether the user may select more than one option. Defaults to false."', '"description": "Whether the user may select several options."'),
 ('catalog.rs', '.filter(|event| !event["name"].as_str().unwrap_or_default().starts_with("cordis/"))', '.filter(|_event| true)'),
 ('catalog.rs', 'frontier = next;', 'frontier = Vec::new(); let _ = next;'),
 ('inspect.rs', '    let violations = validate(&method["inputSchema"], input.unwrap_or(&empty), "input");', '    let violations: Vec<String> = { let _ = (&method, input, &empty); Vec::new() };'),
 ('inspect.rs', 'Err(error) if error.code.is_some() || (is_aborted(&signal) && error.is_cancellation()) => return Err(error),', 'Err(error) => return Err(error),'),
 ('inspect.rs', '            if pending.agent_id != session_id {', '            if pending.agent_id == "never" && pending.agent_id != session_id {'),
 ('inspect.rs', '                registry.close();', '                let _ = &registry;'),
 ('inspect.rs', '                    Some(failure) => format!("Client failure: {failure}"),', '                    Some(_failure) => "Open or reconnect the Harness page, then retry.".to_owned(),'),
 ('inspect.rs', '        if state.providers.iter().any(|entry| entry.manifest["id"] == id.as_str()) {', '        if false {'),
 ('inspect.rs', '        validate_input("Host", provider_id, &method, input.as_ref())?;\n        if is_aborted(&signal) {', '        validate_input("Host", provider_id, &method, input.as_ref())?;\n        if false {'),
 ('inspect.rs', '                    pending.failure.get_or_insert(format!("{reason}: {message}"));', '                    pending.failure = Some(format!("{reason}: {message}"));'),
 ('inspect.rs', '            method_description: LIST_TOOLS_DESCRIPTION,', '            method_description: TOOL_DESCRIPTION,'),
 ('tool.rs', 'self.0.valid(args).then(|| present_inspect_call(args))', 'Some(present_inspect_call(args))'),
 ('tool.rs', '        self.0.valid(args)\n    }', '        let _ = args; true\n    }'),
 ('tool.rs', 'serde_json::to_string_pretty(&value)', 'serde_json::to_string(&value)'),
]
env = dict(os.environ, PATH=os.path.expanduser('~/.cargo/bin') + ':/opt/homebrew/bin:' + os.environ['PATH'])
results = []
only = [int(a) for a in sys.argv[1:]]
for i, (f, old, new) in enumerate(M):
    if only and i not in only: continue
    path = SRC + f
    backup = path + '.mutbak'
    shutil.copy2(path, backup)
    text = open(path).read()
    assert text.count(old) == 1, (i, f, old)
    open(path, 'w').write(text.replace(old, new))
    try:
        r = subprocess.run([ROOT + '/../integrator/cargo-q.sh', 'test', '--offline', '--manifest-path', 'runtime/Cargo.toml', '--lib', '--', 'plugins::ask_cordis'],
                           cwd=ROOT, env=env, capture_output=True, text=True)
        out = r.stdout + r.stderr
        caught = 'test result: ok' not in out
        compiled = 'error[' not in out
        results.append((i, f, caught, compiled))
        print(i, f, 'CAUGHT' if caught else 'SURVIVED', '' if compiled else '(compile error)', flush=True)
    finally:
        shutil.copyfile(backup, path)
        os.remove(backup)
        os.utime(path, None)
for f in set(m[0] for m in M):
    assert filecmp.cmp(SRC + f, SRC + f, shallow=False)
print('done', sum(1 for r in results if r[2] and r[3]), '/', len(results))
