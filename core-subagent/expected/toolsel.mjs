import {realpathSync as factoryRealpath} from 'node:fs';
import {fileURLToPath as factoryFilePath} from 'node:url';
const FACTORY=factoryRealpath(factoryFilePath(import.meta.url).replace(/\/[^/]*$/,'')+'/../../..');  // parent folder of dsh-rust-port and dsh-rust-port-checks
const P = FACTORY+'/dsh-rust-port-checks/original-841f76d/packages'
const m = await import(P + '/subagent/tool-subagent/src/model-selection.ts')
const cap = (f) => { try { const v = f(); return { ok: v === undefined ? null : v } } catch (e) { return { err: e.message, code: e.code ?? e.name, issues: e.issues } } }
const out = {}
out.routes = [
  'x', null, [], [{ provider: 'p', model: 'm' }], [{ provider: 'p', model: 'm' }, { provider: 'p', model: 'm' }],
  [{ provider: '', model: 'm' }], [['p', 'm']], [{ provider: 'p' }], [{ provider: 'p', model: 3 }],
  [{ provider: 'a', model: 'b' }, { provider: 'a', model: 'c' }],
].map(r => ({ input: r, result: cap(() => { m.assertAllowedModelRoutes(r); return r }) }))
out.request = [
  {}, { provider: '', model: 'm' }, { provider: 'p', model: 'm', reasoning_effort: '' }, { provider: 'p', model: 'm', reasoning_effort: 'high' },
].map(a => ({ input: a, result: m.delegationModelRequest(a) }))
const parent = { provider: 'pp', model: 'pm', reasoningEffort: 'high', maxTokens: 9 }
const policy = { routes: [{ provider: 'a', model: 'b' }] }
const reqCases = [
  [undefined, {}, true, undefined],
  [{ maxTokens: 5 }, {}, false, undefined],
  [undefined, { provider: 'a' }, false, undefined],
  [undefined, { provider: 'a' }, true, undefined],
  [undefined, { reasoning_effort: 'low' }, true, undefined],
  [undefined, { model: 'b', reasoning_effort: 'low' }, true, policy],
  [undefined, { provider: 'a', model: 'b' }, true, policy],
  [{ maxTokens: 5 }, { provider: 'a', model: 'b', reasoning_effort: 'low' }, true, policy],
  [undefined, { provider: 'a', model: 'x' }, true, policy],
  [undefined, { provider: 'pp', model: 'pm' }, true, undefined],
  [undefined, { provider: 'a', model: 'b' }, true, undefined],
]
out.requested = reqCases.map(([c, r, e, p]) => ({ input: [c ?? null, r, e, p ?? null], result: cap(() => {
  const o = m.requestedAgentOptions(c, r, e, p, parent)
  return o === undefined ? '<undefined>' : JSON.parse(JSON.stringify(o, (k, v) => v === undefined ? '<undefined>' : v))
}) }))
const calls = []
const llm = { resolveCallConfig: async (s) => { calls.push(s) } }
const pre = [
  [parent, undefined, true], [parent, { model: 'x' }, true], [parent, { reasoningEffort: 'low' }, true],
  [parent, undefined, false], [{}, undefined, true], [{ provider: 'p' }, { model: 'm' }, true],
]
out.preflight = []
for (const [p, r, inherit] of pre) {
  calls.length = 0
  try { await m.preflightChildLlmRoute(llm, p, r, new AbortController().signal, inherit); out.preflight.push({ input: [p, r ?? null, inherit], ok: calls[0] }) }
  catch (e) { out.preflight.push({ input: [p, r ?? null, inherit], err: e.message, code: e.name }) }
}
process.stdout.write(JSON.stringify(out, null, 1))
