// Records session/page (HistoryController.events) and the follow opening for Sessions with an
// origin ('side', 'subagent'), so the Rust page endpoint can be checked for what it admits.
// Run: node --import <original>/node_modules/tsx/dist/esm/index.mjs record-origin.mjs > ../session_host_src/testdata/origin.json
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
const SUBAGENT = FACTORY+'/dsh-rust-port-checks/original-841f76d/packages/subagent/subagent/src'
const { subagentIdentityProjectionDefinition } = await import(SUBAGENT + '/projection.ts')
const { SUBAGENT_DESCRIPTOR_VERSION } = await import(SUBAGENT + '/descriptor.ts')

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
// The deployed Host mounts dsh-subagent, which registers the identity unit.
await ctx.sessionProjections.register(subagentIdentityProjectionDefinition)
const history = new HistoryController(ctx)
const user = text => createMessage({ role: 'user', content: [{ type: 'text', text }], source: { kind: 'user' } })

const parent = ctx.sessions.create('origin-parent', { meta: { cwd: '/w' } })
parent.append('user/message', user('parent'), { surfaceOp: 'append' })
const side = ctx.sessions.create('origin-side', { meta: { cwd: '/w', origin: 'side', parentSession: parent.id } })
side.append('user/message', user('side'), { surfaceOp: 'append' })
const child = ctx.sessions.create('origin-subagent', { meta: { cwd: '/w', origin: 'subagent', parentSession: parent.id } })
child.append('user/message', user('child'), { surfaceOp: 'append' })
const described = ctx.sessions.create('origin-described', { meta: { cwd: '/w', origin: 'subagent', parentSession: parent.id } })
described.append('subagent/descriptor', { version: SUBAGENT_DESCRIPTOR_VERSION, mode: 'one-shot', provider: 'test', label: 'child' })
described.append('user/message', user('described'), { surfaceOp: 'append' })
// A forked child whose only descriptor is inherited from the fork source.
const inherited = ctx.sessions.create('origin-inherited', {
  seed: described.snapshotEvents(),
  inheritedEventCount: described.snapshotEvents().length,
  meta: { cwd: '/w', origin: 'subagent', parentSession: parent.id, isSeeded: true },
})
inherited.append('user/message', user('inherited'), { surfaceOp: 'append' })
const signal = new AbortController().signal

const addresses = [
  { kind: 'session', sessionId: side.id },
  { kind: 'session', sessionId: child.id },
  { kind: 'subagent', parentSessionId: parent.id, childSessionId: child.id, mode: 'unknown' },
  { kind: 'subagent', parentSessionId: parent.id, childSessionId: side.id, mode: 'unknown' },
  { kind: 'subagent', parentSessionId: 'other', childSessionId: child.id, mode: 'unknown' },
  { kind: 'session', sessionId: described.id },
  { kind: 'subagent', parentSessionId: parent.id, childSessionId: described.id, mode: 'unknown' },
  { kind: 'subagent', parentSessionId: parent.id, childSessionId: described.id, mode: 'one-shot' },
  { kind: 'subagent', parentSessionId: parent.id, childSessionId: described.id, mode: 'continuable' },
  { kind: 'subagent', parentSessionId: parent.id, childSessionId: inherited.id, mode: 'unknown' },
]
const pages = []
for (const address of addresses) pages.push({ request: { address }, result: await settle(history.events({ address }, signal)) })

// The same Sessions in a Host that does not mount dsh-subagent: no identity unit.
const bare = new Context()
await bare.plugin(SessionStore)
new SessionProjectionRegistry(bare)
await new TestSessionQuery(bare).initialize()
const bareHistory = new HistoryController(bare)
for (const session of [parent, described]) {
  bare.sessions.create(session.id, { seed: session.snapshotEvents(), meta: json(session.header) })
}
const withoutUnit = []
for (const address of [
  { kind: 'subagent', parentSessionId: parent.id, childSessionId: described.id, mode: 'unknown' },
  { kind: 'subagent', parentSessionId: parent.id, childSessionId: described.id, mode: 'one-shot' },
  { kind: 'session', sessionId: described.id },
]) withoutUnit.push({ request: { address }, result: await settle(bareHistory.events({ address }, signal)) })

const all = [parent, side, child, described, inherited]
console.log(JSON.stringify({
  headers: all.map(session => json(session.header)),
  inherited: Object.fromEntries(all.map(session => [session.id, session.inheritedEventCount])),
  events: Object.fromEntries(all.map(session => [session.id, json(session.snapshotEvents())])),
  pages,
  withoutUnit,
}, null, 1))
