// Records pinned session/control frames and session/projections results for the Rust session_host tests.
// Run: node --import <original>/node_modules/tsx/dist/esm/index.mjs record-control.mjs > ../session_host_src/testdata/control.json
import { createRequire } from 'node:module'
import { pathToFileURL } from 'node:url'
import {realpathSync as factoryRealpath} from 'node:fs';
import {fileURLToPath as factoryFilePath} from 'node:url';
const FACTORY=factoryRealpath(factoryFilePath(import.meta.url).replace(/\/[^/]*$/,'')+'/../../..');  // parent folder of dsh-rust-port and dsh-rust-port-checks
const ROOT = FACTORY+'/dsh-rust-port-checks/original-841f76d/packages'
const PKG = ROOT + '/api/session-controller'
const require = createRequire(PKG + '/package.json')
const load = name => import(pathToFileURL(require.resolve(name)).href)
const { Context } = await load('@deepseek-ai/cordis')
const SessionStore = (await load('@deepseek-ai/dsh-session')).default
const SessionProjectionRegistry = (await load('@deepseek-ai/dsh-session-projection')).default
const { createMessage } = await load('@deepseek-ai/dsh-llm')
const { z: zod } = await load('zod')
// Inline copy of session-title's titleProjectionDefinition (its module needs a newer cordis export).
const titleViewSchema = zod.string().min(1).nullable()
const titleProjectionDefinition = {
  key: 'title', stateVersion: 1, stateSchema: titleViewSchema, init: () => null,
  apply: (state, event) => (event.type === 'session/title' ? event.data.title : state),
  wire: { viewSchema: titleViewSchema, view: state => state },
}
const { agentPresetProjectionDefinition } = await import(ROOT + '/preset/agent-preset-registry/src/session.ts')
const { modelSelectionProjectionDefinition } = await import(ROOT + '/core/agent/src/model-selection.ts')
// agent-loop registers modelSelection, then inbox.
const { inboxProjectionDefinition } = await import(ROOT + '/core/agent-loop/src/inbox.ts')
const { SessionControlController } = await import(PKG + '/src/control.ts')
const { HistoryController } = await import(PKG + '/src/history/controller.ts')

const json = value => JSON.parse(JSON.stringify(value))
const settle = async promise => {
  try { return { ok: true, value: json(await promise) } } catch (error) {
    return { ok: false, error: { code: error.code, message: error.message, details: json(error.details ?? {}) } }
  }
}
const ctx = new Context()
await ctx.plugin(SessionStore)
new SessionProjectionRegistry(ctx)
const { Service } = await load('@deepseek-ai/cordis')
const SessionQueryEngine = (await load('@deepseek-ai/dsh-session-query')).default
class TestSessionQuery extends SessionQueryEngine { initialize() { return this[Service.init]() } }
// The query engine registers sessionListMetadata itself.
await new TestSessionQuery(ctx).initialize()
for (const def of [titleProjectionDefinition, agentPresetProjectionDefinition, modelSelectionProjectionDefinition, inboxProjectionDefinition]) {
  await ctx.sessionProjections.register(def)
}
const control = new SessionControlController(ctx)
const history = new HistoryController(ctx)
const user = text => createMessage({ role: 'user', content: [{ type: 'text', text }], source: { kind: 'user' } })

const first = ctx.sessions.create('first', { meta: { cwd: '/w' } })
first.append('session/title', { title: 'Before', messageSeqs: [], source: { kind: 'user' } })
const abort = new AbortController()
const stream = control.control(abort.signal)[Symbol.asyncIterator]()
const frames = [json((await stream.next()).value)]
const pending = []
const pump = async count => { for (let i = 0; i < count; i++) pending.push(json((await stream.next()).value)) }

const script = []
const step = (session, type, data, options) => { const event = session.append(type, data, options); script.push({ sessionId: session.id, type, data: json(data), options: options ?? null, seq: event.seq }); return event }
step(first, 'turn/start', { turn: 1 })
step(first, 'user/message', user('hello'), { surfaceOp: 'append' })
step(first, 'session/title', { title: 'After', messageSeqs: [], source: { kind: 'user' } })
step(first, 'session/title', { title: 'After', messageSeqs: [], source: { kind: 'user' } })
step(first, 'model/selection', { provider: 'p', model: 'm' })
step(first, 'model/selection', { provider: 'p', model: 'm' })
step(first, 'turn/end', { turn: 1, reason: { kind: 'completed' } })
const second = ctx.sessions.create('second', { meta: { cwd: '/w', agentPreset: 'preset-a' } })
step(second, 'turn/start', { turn: 1 })
step(second, 'session/title', { title: 'Second', messageSeqs: [], source: { kind: 'user' } })
// Drain whatever the appends produced: count by a sentinel append on a third session.
const sentinel = ctx.sessions.create('sentinel', { meta: { cwd: '/w' } })
step(sentinel, 'session/title', { title: 'End', messageSeqs: [], source: { kind: 'user' } })
for (;;) {
  const frame = json((await stream.next()).value)
  frames.push(frame)
  if (frame.sessionId === 'sentinel') break
}
abort.abort()
await stream.return?.()

const projections = []
for (const request of [{ sessionId: 'first' }, { sessionId: 'second' }, { sessionId: 'missing' }, { sessionId: '' }]) {
  projections.push({ request, result: await settle(history.projections(request, new AbortController().signal)) })
}
console.log(JSON.stringify({
  headers: { first: json(first.header), second: json(second.header), sentinel: json(sentinel.header) },
  firstEvents: json(first.snapshotEvents()),
  script,
  frames,
  projections,
}, null, 1))
await ctx.fiber.dispose()
