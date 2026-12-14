# Apply one mutant, run the named tests, restore byte for byte (checked with cmp).
import subprocess, sys, shutil, filecmp, os
R = os.path.expanduser('~/factory/dsh-rust-port-checks/core-jsbridge/runtime')
MUTANTS = {
 'm1-cancel-effect': ('resources/sdk-cli-js-host.mjs', "        active.effects.push({ agent: snapshot.id, cancel: cause ?? null, keepInbox })\n", "", 'sdk_cli::js_host::tests::ptc_cancel'),
 'm2-output-schema': ('src/sdk_cli/js_host.rs', 'output_schema: entry.get("outputSchema").cloned(),', 'output_schema: None,', 'sdk_cli::js_host::tests::literal_sdk'),
 'm3-validate': ('resources/sdk-cli-js-host.mjs', "  if (violations.length > 0) throw new ToolOutputError(definition.name, violations)\n", "", 'sdk_cli::js_host::tests::a_javascript_tool_value'),
 'm4-error-info': ('resources/sdk-cli-js-host.mjs', "  return { message: toolErrorMessage(error), ...info === undefined ? {} : { info } }", "  return { message: toolErrorMessage(error) }", 'sdk_cli::js_host::tests::literal_sdk'),
 'm5-parent-token': ('resources/sdk-cli-js-host.mjs', "    ...snapshot.parent === undefined ? {} : { parent: tokenOf(snapshot.parent) },\n", "", 'sdk_cli::js_host::tests::ptc_cancel'),
 'm6-existing-agents': ('src/plugins/context/file_reference.rs', "            service.install_prompt(&agent)?;\n", "", 'plugins::context::tests::file_reference_prompt'),
 'm7-retirement': ('src/plugins/context/file_reference.rs', "retirement: Some(FILE_REFERENCE_RETIREMENT.into()),", "retirement: None,", 'plugins::context::tests::file_reference_prompt'),
 'm8-deferred': ('src/plugins/context/file_reference.rs', 'Inject::required(&["systemPrompt"])', 'Inject::required(&[])', 'plugins::context::tests::file_reference_prompt::defers'),
 'm9-clock-frame': ('resources/sdk-cli-js-host.mjs', "    channel(`${JSON.stringify({ type: 'clock', replaced })}\\n`)\n", "", 'sdk_cli::js_host::tests::a_plugin_that_replaces_date_now'),
 'm11-render-array': ('resources/sdk-cli-js-host.mjs', "  if (!Array.isArray(content)) throw", "  if (false) throw", 'sdk_cli::js_host::tests::a_javascript_tool_value'),
 'm12-cancel-scope': ('resources/sdk-cli-js-host.mjs', "      if (active?.effects === undefined || active.closed) {", "      if (active?.closed) {", 'sdk_cli::js_host::tests::agent_cancel_outside'),
 'm14-event-time': ('src/sqlite_sessions/write.rs', "    u64::try_from(crate::plugins::now_ms()).map_err(|error| error.to_string())", "    SystemTime::now().duration_since(UNIX_EPOCH).map(|elapsed| elapsed.as_millis() as u64).map_err(|error| error.to_string())", 'sdk_cli::js_host::tests::a_plugin_that_replaces_date_now'),
 'm13-clock-owner': ('src/sdk_cli/js_host.rs', "    hosts.retain(|entry| entry.strong_count() > 0 && !std::ptr::eq(entry.as_ptr(), Arc::as_ptr(host)));", "    hosts.clear();", 'sdk_cli::js_host::tests::a_failing_date_now'),
 'm10-errors-contained': ('src/sdk_cli/js_host.rs', "        for effect in reply[\"effects\"].as_array().into_iter().flatten() {", "        for effect in reply[\"effects\"].as_array().into_iter().flatten().skip(1) {", 'sdk_cli::js_host::tests::tools_result_listeners'),
}
name = sys.argv[1]
path, old, new, test = MUTANTS[name]
target = os.path.join(R, path); backup = target + '.mutorig'
shutil.copyfile(target, backup)
text = open(target).read()
assert text.count(old) == 1, (name, text.count(old))
open(target, 'w').write(text.replace(old, new))
try:
    env = dict(os.environ, PATH=os.path.expanduser('~/.cargo/bin') + ':' + os.environ['PATH'])
    out = subprocess.run([os.path.join(R, '../../integrator/cargo-q.sh'), 'test', '--offline', '--lib', test], cwd=R, env=env, capture_output=True, text=True)
    log = out.stdout + out.stderr
    open(os.path.join(os.path.dirname(__file__), name + '.log'), 'w').write(log)
    result = [l for l in log.splitlines() if l.startswith('test result')]
    print(name, 'CAUGHT' if out.returncode != 0 and 'FAILED' in log else 'SURVIVED', result[-1] if result else log[-300:])
finally:
    shutil.copyfile(backup, target)
    assert filecmp.cmp(backup, target, shallow=False)
    os.remove(backup)
    print(name, 'restored (cmp equal)')
