// Records pinned session-controller history outcomes (page/events, follow opening and increments)
// for the Rust session_host tests.
// Run: node --import <original>/node_modules/tsx/dist/esm/index.mjs record-history.mjs > ../session_host_src/testdata/history.json
import { createRequire } from 'node:module'
import { pathToFileURL } from 'node:url'
import {realpathSync as factoryRealpath} from 'node:fs';
import {fileURLToPath as factoryFilePath} from 'node:url';
const FACTORY=factoryRealpath(factoryFilePath(import.meta.url).replace(/\/[^/]*$/,'')+'/../../..');  // parent folder of dsh-rust-port and dsh-rust-port-checks
const PKG = FACTORY+'/dsh-rust-port-checks/original-841f76d/packages/api/session-controller'
const require = createRequire(PKG + '/package.json')
const load = name => import(pathToFileURL(require.resolve(name)).href)
const { Context, Service } = await load('@deepseek-ai/cordis')
const SessionStore = (await load('@deepseek-ai/dsh-session')).default
const SessionProjectionRegistry = (await load('@deepseek-ai/dsh-session-projection')).default
const SessionQueryEngine = (await load('@deepseek-ai/dsh-session-query')).default
const { createMessage } = await load('@deepseek-ai/dsh-llm')
const { HistoryController } = await import(PKG + '/src/history/controller.ts')
const { WebController } = await import(PKG + '/src/web/controller.ts')

class TestSessionQuery extends SessionQueryEngine {
  initialize() { return this[Service.init]() }
}
const json = value => JSON.parse(JSON.stringify(value))
const settle = async promise => {
  try { return { ok: true, value: json(await promise) } } catch (error) {
    return { ok: false, error: { code: error.code, message: error.message, details: json(error.details ?? {}) } }
  }
}

const ctx = new Context()
await ctx.plugin(SessionStore)
new SessionProjectionRegistry(ctx)
await new TestSessionQuery(ctx).initialize()
const history = new HistoryController(ctx)
const promoted = []
const web = new WebController(ctx, history, observation => { promoted.push(observation.header.id); observation[Symbol.dispose]() })
const session = ctx.sessions.create('history-target', { meta: { cwd: '/history-test' } })
const noCwd = ctx.sessions.create('no-cwd')
const model = { kind: 'model', provider: 'p', model: 'm' }
const user = text => createMessage({ role: 'user', content: [{ type: 'text', text }], source: { kind: 'user' } })
const assistant = text => createMessage({ role: 'assistant', content: [{ type: 'text', text }], source: model })
let time = 1000
const append = (type, data, options) => session.append(type, data, options)
append('turn/start', { turn: 1 })
append('user/message', user('hello'), { surfaceOp: 'append' })
append('assistant/message', { turn: 1, step: 1, message: assistant('first'), stream: [] }, { surfaceOp: 'append' })
append('turn/end', { turn: 1, reason: { kind: 'completed' } })
append('turn/start', { turn: 2 })
append('user/message', user('again'), { surfaceOp: 'append' })
const replaced = append('assistant/message', { turn: 2, step: 1, message: assistant('second'), stream: [] }, { surfaceOp: 'append' })
append('user/message', user('compacted'), { surfaceOp: { op: 'replace', startSeq: replaced.seq, endSeq: replaced.seq }, sourceEventSeqs: [replaced.seq] })
append('assistant/message', { turn: 2, step: 2, message: assistant('third'), stream: [] }, { surfaceOp: 'append' })
append('turn/end', { turn: 2, reason: { kind: 'completed' } })
append('turn/start', { turn: 3 })
append('user/message', user('third turn'), { surfaceOp: 'append' })

const address = { kind: 'session', sessionId: session.id }
const signal = new AbortController().signal
const windows = [
  {}, { maxMessages: 1 }, { maxMessages: 2 }, { maxMessages: 3, beforeSeq: 5 }, { throughSeq: 3 }, { throughSeq: -1 },
  { turnWindow: { minMessages: 1, minTurns: 1 } }, { maxMessages: 10, turnWindow: { minMessages: 1, minTurns: 2 } },
  { maxMessages: 10, turnWindow: { minMessages: 3, minTurns: 1 } }, { beforeSeq: 0 }, { beforeSeq: 99 },
  { throughSeq: 8, beforeSeq: 6, maxMessages: 2 }, { maxMessages: 4 }, { maxMessages: 5 },
  { throughSeq: 99 }, { throughSeq: -2 }, { throughSeq: 1.5 }, { throughSeq: -0 }, { beforeSeq: -1 }, { beforeSeq: 2.5 },
  { maxMessages: 0 }, { maxMessages: 1.5 }, { maxMessages: 2 ** 53 }, { turnWindow: { minMessages: 60, minTurns: 1 } },
  { maxMessages: 5, turnWindow: { minMessages: 6, minTurns: 1 } }, { turnWindow: { minMessages: 1, minTurns: 0 } },
  { turnWindow: { minMessages: 0, minTurns: 1 } },
]
const pages = []
for (const window of windows) pages.push({ request: { address, ...window }, result: await settle(history.events({ address, ...window }, signal)) })
const addresses = [
  { kind: 'session', sessionId: 'missing' },
  { kind: 'subagent', parentSessionId: session.id, childSessionId: 'missing-child', mode: 'continuable' },
  { kind: 'subagent', parentSessionId: 'other', childSessionId: session.id, mode: 'unknown' },
  { kind: 'session', sessionId: noCwd.id },
]
for (const other of addresses) pages.push({ request: { address: other }, result: await settle(history.events({ address: other }, signal)) })

// Follow: opening, then two live appends; activation is not requested for a live Session.
const abort = new AbortController()
const stream = web.follow({ address, maxMessages: 2, activate: true }, abort.signal)[Symbol.asyncIterator]()
const opening = json((await stream.next()).value)
delete opening.projections
append('assistant/message', { turn: 3, step: 1, message: assistant('live'), stream: [] }, { surfaceOp: 'append' })
append('turn/end', { turn: 3, reason: { kind: 'completed' } })
const increments = [json((await stream.next()).value), json((await stream.next()).value)]
abort.abort()
await stream.return?.()
const missingFollow = await settle(web.follow({ address: addresses[1] }, new AbortController().signal)[Symbol.asyncIterator]().next())

console.log(JSON.stringify({
  header: json(session.header),
  events: json(session.snapshotEvents()),
  pages,
  follow: { opening, increments, promoted, missing: missingFollow },
}, null, 1))
await ctx.fiber.dispose()
