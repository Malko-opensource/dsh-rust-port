// Records SqliteSessionQueryEngine.searchSessions outcomes (scenarios from the original
// session-query-sqlite tests/sqlite.spec.ts) for the Rust session_query replay.
// Run: node --import <original>/node_modules/tsx/dist/esm/index.mjs record-search.mjs > ../session_host_src/testdata/search.json
import { createRequire } from 'node:module'
import { pathToFileURL } from 'node:url'
import { DatabaseSync } from 'node:sqlite'
import {realpathSync as factoryRealpath} from 'node:fs';
import {fileURLToPath as factoryFilePath} from 'node:url';
const FACTORY=factoryRealpath(factoryFilePath(import.meta.url).replace(/\/[^/]*$/,'')+'/../../..');  // parent folder of dsh-rust-port and dsh-rust-port-checks
const ROOT = FACTORY+'/dsh-rust-port-checks/original-841f76d/packages'
const PKG = ROOT + '/session-query/session-query-sqlite'
const require = createRequire(PKG + '/package.json')
const load = name => import(pathToFileURL(require.resolve(name)).href)
const { Context } = await load('@deepseek-ai/cordis')
const SessionStore = (await load('@deepseek-ai/dsh-session')).default
const SessionProjectionRegistry = (await load('@deepseek-ai/dsh-session-projection')).default
const { createUserMessage, createAssistantMessage } = await load('@deepseek-ai/dsh-llm')
const SqliteSessionQueryEngine = (await import(PKG + '/src/index.ts')).default

const json = value => JSON.parse(JSON.stringify(value))
const settle = async promise => {
  try { return { ok: true, value: json(await promise) } } catch (error) {
    return { ok: false, error: { code: error.code, message: error.message, string: String(error) } }
  }
}
const user = (seq, text, time, extra = {}) => ({
  type: 'user/message', seq, time,
  data: createUserMessage({ content: [{ type: 'text', text }], source: { kind: 'user' } }),
  surfaceOp: 'append', ...extra,
})

async function context(config) {
  const ctx = new Context()
  await ctx.plugin(SessionStore)
  await ctx.plugin(SessionProjectionRegistry)
  await ctx.plugin(SqliteSessionQueryEngine, { path: ':memory:', ...config })
  return ctx
}

const scenarios = []
async function scenario(name, config, sessions, requests) {
  const ctx = await context(config)
  for (const s of sessions) ctx.sessions.create(s.id, { seed: s.events, meta: { createdAt: 1, ...s.meta } })
  const recordedSessions = ctx.sessions.list().map(session => ({
    header: json(session.header),
    events: json(session.snapshotEvents()),
  })).sort((a, b) => a.header.id.localeCompare(b.header.id))
  const results = []
  for (const request of requests) {
    const outcome = await settle(ctx.sessionQuery.searchSessions(request))
    if (outcome.ok) {
      outcome.value.hasNext = outcome.value.nextCursor !== undefined
      delete outcome.value.nextCursor
      for (const item of outcome.value.items) item.header = item.header.id
    }
    results.push({ request, outcome })
  }
  scenarios.push({ name, config, sessions: recordedSessions, results })
  await ctx.fiber.dispose()
}

await scenario('phrase', { defaultLimit: 10, maxLimit: 10, snippetChars: 5 }, [
  { id: 'a', events: [user(0, '😀😀 alpha beta BRAID 😀😀', 10)] },
  { id: 'b', events: [user(0, 'alpha beta', 10)] },
  { id: 'c', events: [user(0, 'alpha middle beta', 10)] },
  { id: 'd', events: [user(0, 'alpha beta', 10)] },
  { id: 'operator', events: [user(0, 'needle OR absent', 10)] },
  { id: 'only', events: [user(0, 'needle only', 10)] },
  { id: 'quote', events: [user(0, 'say "needle" exactly', 10)] },
], [
  { query: 'alpha beta' }, { query: 'AI' }, { query: 'needle OR absent' }, { query: 'say "needle"' },
  { query: '*' }, { query: '  NEEDLE\n  only ' }, { query: 'needle' },
  // Unbalanced quotes: only exact doubling keeps these one literal phrase.
  { query: '"needle' }, { query: 'needle" exactly' },
])

await scenario('unicode-and-reasoning', { snippetChars: 20 }, [
  { id: 'live', events: [user(0, 'inherited context', 5), user(1, 'An AI helper', 6)], meta: { cwd: '/work', createdAt: 10 } },
  { id: 'reasoning', events: [{
    type: 'assistant/message', seq: 0, time: 7, surfaceOp: 'append',
    data: { stream: [], turn: 1, step: 1, message: createAssistantMessage({
      content: [{ type: 'reasoning', text: 'private-chain-marker' }, { type: 'text', text: 'visible-answer-marker' }],
      source: { provider: 'mock', model: 'mock' },
    }) },
  }] },
  { id: 'snippet', events: [user(0, 'long long long—café,\nnext value', 10)] },
  { id: 'cjk', events: [user(0, '日本語のテキスト 검색 테스트 ÉCOLE', 11)] },
], [
  { query: 'AI' }, { query: 'private-chain-marker' }, { query: 'visible-answer-marker' },
  { query: 'CAFE', limit: 5 }, { query: 'école' }, { query: '검색' }, { query: '日本語のテキスト' },
])

const parent = 'parent'
await scenario('surfaces-and-filters', { defaultLimit: 10, maxLimit: 20 }, [
  { id: 'a', meta: { cwd: '/a', parentSession: parent, createdAt: 20 }, events: [
    user(0, 'needle original', 10),
    { type: 'assistant/attempt', seq: 1, time: 11, data: { turn: 1, step: 1, stream: [{ type: 'text-chunks', time0: 11, index: 0, dt: [], texts: ['needle raw'] }] } },
    { type: 'user/message', seq: 2, time: 12, data: createUserMessage({ content: [{ type: 'text', text: 'needle summary' }], source: { kind: 'test' } }),
      surfaceOp: { op: 'replace', startSeq: 0, endSeq: 0 }, sourceEventSeqs: [0] },
    { type: 'turn/end', seq: 3, time: 13, data: { turn: 1, reason: { kind: 'error', error: { message: 'needle failure', code: 'UNKNOWN' } } } },
  ] },
  { id: 'b', meta: { createdAt: 20 }, events: [user(0, 'needle peer', 12)] },
  { id: 'c', meta: { cwd: '/c', createdAt: 30 }, events: [user(0, 'needle needle third', 14)] },
], [
  { query: 'needle' },
  { query: 'needle', eventFilters: [{ kind: 'surface', values: ['shadowed'] }] },
  { query: 'needle', eventFilters: [{ kind: 'surface', values: ['log-only'] }] },
  { query: 'needle', eventFilters: [{ kind: 'type', values: ['user/message', 'assistant/message'] }, { kind: 'surface', values: ['current'] }] },
  { query: 'needle', sessionFilters: [
    { kind: 'id', values: ['a'] }, { kind: 'cwd', values: ['/a'] }, { kind: 'created-at', from: 20, to: 20 },
    { kind: 'parent', values: [parent] }, { kind: 'availability', values: ['live'] },
  ], eventFilters: [{ kind: 'surface', values: ['shadowed'] }] },
  { query: 'needle', sessionFilters: [{ kind: 'cwd', values: [null] }] },
  { query: 'needle', sessionFilters: [{ kind: 'cwd', values: [null, '/c'] }] },
  { query: 'needle', sessionFilters: [{ kind: 'parent', values: [] }] },
  { query: 'needle', sessionFilters: [{ kind: 'availability', values: ['persisted'] }] },
  { query: 'needle', sessionFilters: [{ kind: 'availability', values: ['live', 'persisted'] }] },
  { query: 'needle', eventFilters: [{ kind: 'seq', from: 2 }, { kind: 'time', to: 13 }] },
  { query: 'needle', sessionFilters: [{ kind: 'created-at', from: 25 }] },
  // Refusals: exact codes and messages.
  { query: 'needle', sessionFilters: [{ kind: 'availability', values: ['remote'] }] },
  { query: 'needle', sessionFilters: [{ kind: 'future' }] },
  { query: 'needle', sessionFilters: [{}] },
  { query: 'needle', eventFilters: [{ kind: 'future' }] },
  { query: 'needle', eventFilters: [{}] },
  { query: 'needle', eventFilters: [{ kind: 'text', text: 'needle' }] },
  { query: 'needle', eventFilters: [{ kind: 'seq', from: 2, to: 1 }] },
  { query: 'needle', eventFilters: [{ kind: 'time', from: 5, to: 1 }] },
  { query: 'needle', sessionFilters: [{ kind: 'created-at', from: 5, to: 1 }] },
  { query: 'needle', eventFilters: [{ kind: 'surface', values: ['future'] }] },
  { query: 'needle', limit: 0 }, { query: 'needle', limit: 21 }, { query: 'needle', limit: 1.5 },
  { query: '' }, { query: ' \n ' }, { query: 'bad\0query' },
  { query: 'needle', eventFilters: Array.from({ length: 15 }, () => ({ kind: 'type', values: ['user/message'] })) },
  { query: 'needle', eventFilters: Array.from({ length: 14 }, () => ({ kind: 'type', values: ['user/message'] })) },
])

await scenario('ties-and-paging', { defaultLimit: 2, maxLimit: 5, snippetChars: 30 }, [
  { id: 'z', events: [user(0, 'tie word here', 10)] },
  { id: 'y', events: [user(0, 'tie word here', 10)] },
  { id: 'x', events: [user(0, 'tie word here', 20)] },
  { id: 'w', events: [user(0, 'tie word', 5)] },
  { id: 'v', events: [user(0, 'tie tie word', 5), user(1, 'tie', 6)] },
  { id: 'long', events: [user(0, `${'filler '.repeat(60)}tie ${'after '.repeat(60)}`, 30)] },
], [
  { query: 'tie', limit: 5 }, { query: 'tie' }, { query: 'tie word', limit: 5 },
  { query: 'tie', cursor: 'not-json' },
])

// Cursor continuation: the second page follows the first.
{
  const ctx = await context({ defaultLimit: 1, maxLimit: 5 })
  for (const [id, time] of [['p1', 10], ['p2', 20], ['p3', 30]]) {
    ctx.sessions.create(id, { seed: [user(0, 'page token', time)], meta: { createdAt: 1 } })
  }
  const first = await ctx.sessionQuery.searchSessions({ query: 'page' })
  const second = await ctx.sessionQuery.searchSessions({ query: 'page', cursor: first.nextCursor })
  const otherRequest = await settle(ctx.sessionQuery.searchSessions({ query: 'token', cursor: first.nextCursor }))
  ctx.sessions.get('p1').append('user/message', createUserMessage({ content: [{ type: 'text', text: 'unrelated' }], source: { kind: 'user' } }), { surfaceOp: 'append' })
  const stale = await settle(ctx.sessionQuery.searchSessions({ query: 'page', cursor: second.nextCursor }))
  scenarios.push({
    name: 'cursor',
    pages: [first, second].map(page => ({ ids: page.items.map(item => item.header.id), hasNext: page.nextCursor !== undefined })),
    otherRequest: otherRequest.ok ? 'ok' : otherRequest.error,
    stale: stale.ok ? 'ok' : stale.error,
  })
  await ctx.fiber.dispose()
}

const sqlite = new DatabaseSync(':memory:').prepare('select sqlite_version() AS v').get().v
console.log(JSON.stringify({ node: process.version, sqlite, scenarios }, null, 1))
