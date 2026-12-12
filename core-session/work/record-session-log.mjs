// Records the pinned session-log-deepseek prepare/accept outcomes for the Rust tests.
// Run: node --import <original>/node_modules/tsx/dist/esm/index.mjs record-session-log.mjs > <runtime>/src/plugins/session/testdata/session-log.json
import { createRequire } from 'node:module'
import { pathToFileURL } from 'node:url'
import {realpathSync as factoryRealpath} from 'node:fs';
import {fileURLToPath as factoryFilePath} from 'node:url';
const FACTORY=factoryRealpath(factoryFilePath(import.meta.url).replace(/\/[^/]*$/,'')+'/../../..');  // parent folder of dsh-rust-port and dsh-rust-port-checks
const PKG = FACTORY+'/dsh-rust-port-checks/original-841f76d/packages/session/session-log-deepseek'
const require = createRequire(PKG + '/package.json')
const load = name => import(pathToFileURL(require.resolve(name)).href)
const { Context } = await load('@deepseek-ai/cordis')
const SessionStore = (await load('@deepseek-ai/dsh-session')).default
const Registry = (await load('@deepseek-ai/dsh-deepseek-llm-api-extensions')).default
const SessionLog = await import(PKG + '/src/index.ts')
const SIGNAL = new AbortController().signal
const body = { messages: [{ role: 'user', content: 'x' }] }

const cases = []
async function scenario(name, maxBytes, build, requests = 3, seed) {
  const ctx = new Context()
  await ctx.plugin(SessionStore)
  await ctx.plugin(Registry)
  const warnings = []
  const warn = ctx.logger.warn.bind(ctx.logger)
  await ctx.plugin(SessionLog, maxBytes === undefined ? { enabled: true } : { enabled: true, maxBytes })
  const session = seed === undefined ? ctx.sessions.create(name) : ctx.sessions.create(name, { seed })
  ctx.logger.warn = (...args) => { warnings.push(String(args[0])); }
  build(session)
  const steps = []
  for (let i = 0; i < requests; i++) {
    const events = session.snapshotEvents().map(e => JSON.parse(JSON.stringify(e)))
    const prepared = await ctx.deepseekLlmApiExtensions.prepare({ body, signal: SIGNAL, sessionId: session.id })
    const value = prepared.fields.dsh_session_log
    const before = session.seq
    await prepared.accept()
    const accepted = session.seq > before ? JSON.parse(JSON.stringify(session.snapshotEvents().at(-1).data)) : null
    steps.push({ events, value: value === undefined ? null : JSON.parse(JSON.stringify(value)), accepted })
  }
  cases.push({ name, maxBytes: maxBytes ?? null, header: JSON.parse(JSON.stringify(session.header)), inherited: Number(session.inheritedEventCount), steps, warnings })
  await ctx.fiber.dispose()
}
const users = texts => texts.map((text, index) => ({ type: 'user/message', seq: index, time: index + 1, data: { content: [{ type: 'text', text }], source: { kind: 'user' }, role: 'user', id: 'm' + index }, surfaceOp: 'append' }))
await scenario('incremental', undefined, s => { s.append('turn/start', { turn: 1 }); s.append('step/start', { turn: 1, step: 1 }) })
await scenario('bounded', 1100, () => {}, 4, users(['a'.repeat(200), 'b'.repeat(200), 'c'.repeat(200)]))
await scenario('utf8', 1100, () => {}, 3, users(['界'.repeat(100), '界'.repeat(100)]))
await scenario('oversized', 500, s => { s.append('turn/start', { turn: 1 }) }, 2, users(['x'.repeat(1000)]))
await scenario('opaque', undefined, s => { s.append('turn/start', { turn: 1 }) }, 1, [{ type: 'extension/event', seq: 0, time: 1, data: { nested: [null, true] }, ignorable: true, surfaceOp: 'append', sourceEventSeqs: [0] }])
process.stdout.write(JSON.stringify(cases, null, 1) + '\n')
