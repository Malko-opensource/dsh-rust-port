// Generate integrator/thread-policy/spine.patch: debug_assert_host_thread!() at host entry points.
// Usage: node gen.mjs <shared runtime/src> <work dir>; writes work/a, work/b and prints nothing.
import {readFileSync, writeFileSync, mkdirSync, cpSync} from 'node:fs';
import {dirname, join} from 'node:path';
const [src, work] = process.argv.slice(2);
// [file, anchor (regex the search starts after), fn names]
const spec = [
  ['plugin_host/context.rs', /^impl Root \{/m, ['refresh', 'spawn_cleanup']],
  ['plugin_host/context.rs', /^impl Context \{/m, ['provide', 'effect', 'effect_async', 'plugin', 'owned_plugin']],
  ['plugin_host/events.rs', /^impl Context \{/m, ['on', 'on_prepend', 'listeners', 'listeners_for']],
  ['plugin_host/events.rs', null, ['waterfall']],
  ['plugin_host/fiber.rs', /^impl Fiber \{/m, ['stop', 'stop_and_settle']],
  ['plugin_host/fiber.rs', null, ['run_disposer']],
  ['plugin_host/loader.rs', null, ['mount']],
  ['plugin_host/registries/tools.rs', /^impl Tools \{/m, ['register', 'execute']],
  ['plugin_host/registries/commands.rs', /^impl Commands \{/m, ['register', 'execute']],
  ['plugin_host/registries/llm.rs', /^impl Llm \{/m, ['register_adapter', 'stream']],
  ['plugin_host/registries/skills.rs', /^impl Skills \{/m, ['register']],
  ['plugin_host/registries/projections.rs', /^impl SessionProjections \{/m, ['register', 'forget']],
  ['plugin_host/registries/projections.rs', /^impl<P: ProjectionDefinition> ProjectionHandle<P> \{/m, ['state_of']],
  ['plugin_host/registries/system_prompt.rs', /^impl SystemPrompt \{/m, ['section', 'context', 'variable', 'assemble']],
  ['plugins/agent_loop.rs', /^impl Agent \{/m, ['pump', 'deliver', 'send', 'wake', 'cancel', 'when_idle', 'set_status', 'emit_frame']],
  ['plugins/agent_loop.rs', /^impl AgentHandle for Agent \{/m, ['append', 'messages', 'inject']],
  ['plugins/agent_loop.rs', /^impl Agents \{/m, ['get', 'list', 'adopt', 'publish', 'create', 'resume', 'dispose_agent', 'dispose_all']],
  ['plugins/session_persistence_jsonl.rs', /^impl SessionPersistence \{/m, ['create', 'open', 'dispose']],
  ['sqlite_sessions/live.rs', /^impl LiveSqliteSessions \{/m, ['open', 'create', 'fork', 'dispose', 'flush', 'close']],
  ['sqlite_sessions/buffer.rs', /^impl BufferedSessionEvents \{/m, ['publish', 'append', 'append_inbox', 'splice_inbox', 'replace_inbox', 'claim_inbox', 'clear_inbox', 'return_inbox_claims', 'flush', 'close']],
];
const files = new Map();
for (const [file] of spec) if (!files.has(file)) files.set(file, readFileSync(join(src, file), 'utf8'));
let count = 0;
for (const [file, anchor, names] of spec) {
  let text = files.get(file);
  const base = anchor ? text.search(anchor) : 0;
  if (base < 0) throw new Error(`${file}: anchor ${anchor} not found`);
  for (const name of names) {
    const re = new RegExp(`\\n(\\s*)(?:pub(?:\\([^)]*\\))? )?(?:async )?fn ${name}\\b`, 'g');
    re.lastIndex = base;
    const m = re.exec(text);
    if (!m) throw new Error(`${file}: fn ${name} not found after anchor`);
    // The body's `{`: the first `{` after the signature outside parentheses.
    let j = m.index + m[0].length, depth = 0;
    for (; j < text.length; j++) {
      const ch = text[j];
      if (ch === '(' || ch === '<' && text[j - 1] !== '-') depth += ch === '(' ? 1 : 0;
      if (ch === '(') {} else if (ch === ')') depth--;
      if (ch === '{' && depth === 0) break;
    }
    const indent = m[1].replace(/^\n*/, '') + '    ';
    text = text.slice(0, j + 1) + `\n${indent}crate::debug_assert_host_thread!();` + text.slice(j + 1);
    count++;
  }
  files.set(file, text);
}
for (const [file, text] of files) {
  for (const side of ['a', 'b']) mkdirSync(dirname(join(work, side, 'runtime/src', file)), {recursive: true});
  cpSync(join(src, file), join(work, 'a', 'runtime/src', file));
  writeFileSync(join(work, 'b', 'runtime/src', file), text);
}
console.log(`${count} assertions in ${files.size} files`);
