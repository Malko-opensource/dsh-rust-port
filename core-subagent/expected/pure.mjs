import {realpathSync as factoryRealpath} from 'node:fs';
import {fileURLToPath as factoryFilePath} from 'node:url';
const FACTORY=factoryRealpath(factoryFilePath(import.meta.url).replace(/\/[^/]*$/,'')+'/../../..');  // parent folder of dsh-rust-port and dsh-rust-port-checks
const P = FACTORY+'/dsh-rust-port-checks/original-841f76d/packages'
const S = P + '/subagent/subagent/src'
const names = await import(S + '/names.ts')
const desc = await import(S + '/descriptor.ts')
const cat = await import(S + '/catalog.ts')
const life = await import(S + '/lifecycle.ts')
const cw = await import(P + '/core/agent/src/consumed-work.ts')
const oop = await import(S + '/out-of-process.ts')
const cap = (f) => { try { const v = f(); return { ok: v === undefined ? null : v } } catch (e) { return { err: e.message, code: e.code ?? e.name } } }
const out = {}
out.isAgentName = ['a', 'lead', 'Lead', 'agent-1', '1a', '-a', 'a_b', 'a'.repeat(32), 'a'.repeat(33), 'é', '', 'abc-DEF', 'reviewer', 'a-', 'x9-9'].map(v => [v, names.isAgentName(v)])
out.join = [['', 'a'], ['a', 'b'], ['a/b', 'c'], [undefined, 'a'], ['a', undefined]].map(([p, n]) => [p ?? null, n ?? null, names.joinAgentPath(p, n) ?? null])
out.address = [['', 'id'], ['a/b', 'id'], [undefined, 'id']].map(([p, i]) => [p ?? null, i, names.agentAddress(p, i)])
out.parentPath = ['a', 'a/b', 'a/b/c'].map(p => [p, names.parentAgentPath(p)])
{
  const r = new names.SiblingNameReservations()
  const parent = {}, other = {}
  const seq = []
  const take = (p, committed, req) => { try { const x = r.reserve(p, new Set(committed), req); seq.push({ ok: x.name }); return x } catch (e) { seq.push({ err: e.message, code: e.code }) } }
  const a = take(parent, ['agent-1'], undefined)
  take(parent, ['agent-1'], undefined)
  take(parent, [], 'agent-2')
  take(parent, [], 'Bad')
  take(parent, [], 'lead')
  take(parent, ['reviewer'], 'reviewer')
  take(other, [], undefined)
  a.release(); a.release()
  take(parent, ['agent-1'], undefined)
  take(parent, [], 'x'.repeat(33))
  out.reserve = seq
}
const payloads = [
  { version: 3, mode: 'continuable', provider: 'spawn', label: 'L' },
  { version: 3, mode: 'one-shot', provider: 'spawn' },
  { version: 3, mode: 'one-shot', provider: 'spawn', label: 'x' },
  { version: 2, mode: 'whatever' },
  { version: '3', mode: 'continuable' },
  null, [], 'x',
  { version: 3, mode: 'bad', provider: 'p' },
  { version: 3, mode: 'one-shot', provider: 'p', agentModel: 'm' },
  { version: 3, mode: 'continuable', provider: 'p' },
  { version: 3, mode: 'continuable', provider: 'p', label: 1 },
  { version: 3, mode: 'continuable', provider: 5, label: 'l' },
  { version: 3, mode: 'continuable', provider: 'p', label: 'l', agentProvider: 'ap', agentModel: 'am', agentReasoningEffort: 'high', persona: 'P', toolFilter: { allow: ['a'], deny: [] } },
  { version: 3, mode: 'continuable', provider: 'p', label: 'l', toolFilter: {} },
  { version: 3, mode: 'continuable', provider: 'p', label: 'l', toolFilter: { allow: 'a' } },
  { version: 3, mode: 'continuable', provider: 'p', label: 'l', toolFilter: { allow: [1] } },
  { version: 3, mode: 'continuable', provider: 'p', label: 'l', toolFilter: { allow: [], extra: 1 } },
  { version: 3, mode: 'continuable', provider: 'p', label: 'l', toolFilter: [] },
  { version: 3, mode: 'continuable', provider: 'p', label: 'l', persona: null },
  { version: 3, mode: 'continuable', provider: 'p', label: 'l', other: 1 },
]
out.descriptor = payloads.map(p => [p, cap(() => desc.foldSubagentDescriptor([{ type: 'x', data: {} }, { type: 'subagent/descriptor', seq: 1, data: p }, { type: 'subagent/descriptor', seq: 2, data: { version: 3, mode: 'one-shot', provider: 'later' } }]))])
out.snapshot = desc.snapshotSubagentDescriptor({ mode: 'continuable', provider: 'spawn', label: 'child' })
const header = { version: 4, id: 'p', createdAt: 0, isSeeded: false }
const facts = [
  { version: 0, childId: 'a', childCreatedAt: 1, mode: 'one-shot' },
  { version: 1, childId: 'b', childCreatedAt: 2, mode: 'one-shot', label: 'x' },
  { version: 0, childId: 'c', childCreatedAt: 3, mode: 'continuable', label: 'y' },
  { version: 1, childId: 'd', childCreatedAt: 4, mode: 'unknown' },
  { version: 1, childId: 'd2', childCreatedAt: 4, mode: 'unknown', label: 'u' },
  { version: 2, childId: 'e', childCreatedAt: 5, mode: 'external' },
  { version: 2, childId: 'f', childCreatedAt: 6, mode: 'external', label: 'z' },
  { version: 3, childId: 'g', childCreatedAt: 7, mode: 'continuable', label: 'w', name: 'reviewer' },
  { name: 'auditor', mode: 'external', childCreatedAt: 8, childId: 'h', version: 3 },
  { label: 'q', version: 3, mode: 'continuable', name: 'n1', childId: 'i', childCreatedAt: 9 },
]
const invalid = [
  { version: 0, childId: 'child', childCreatedAt: 0, mode: 'unknown' },
  { version: 1, childId: 'child', childCreatedAt: 0, mode: 'unknown', external: true },
  { version: 1, childId: 'child', childCreatedAt: 0, mode: 'continuable', label: 'child', external: true },
  { version: 1, childId: 'child', childCreatedAt: 0, mode: 'one-shot', external: true },
  { version: 2, childId: 'child', childCreatedAt: 0, mode: 'external', external: true },
  { version: 0, childId: 'child', childCreatedAt: 0, mode: 'external' },
  { version: 1, childId: 'child', childCreatedAt: 0, mode: 'external' },
  { version: 2, childId: 'child', childCreatedAt: 0, mode: 'one-shot' },
  { version: 2, childId: 'child', childCreatedAt: 0, mode: 'unknown' },
  { version: 9, childId: 'child', childCreatedAt: 0, mode: 'one-shot' },
  { version: 0, childId: 'child', childCreatedAt: 0, mode: 'continuable' },
  { version: 0, childId: 'child', childCreatedAt: -1, mode: 'one-shot' },
  { version: 3, childId: 'child', childCreatedAt: 0, mode: 'continuable', label: 'child' },
  { version: 3, childId: 'child', childCreatedAt: 0, mode: 'continuable', label: 'child', name: 'lead' },
  { version: 3, childId: 'child', childCreatedAt: 0, mode: 'continuable', label: 'child', name: 'Reviewer' },
  { version: 3, childId: 'child', childCreatedAt: 0, mode: 'one-shot', name: 'reviewer' },
  { version: 3, childId: 'child', childCreatedAt: 0, mode: 'unknown', name: 'reviewer' },
  { version: 2, childId: 'child', childCreatedAt: 0, mode: 'external', name: 'reviewer' },
  { version: 0, childId: 'child', childCreatedAt: 0, mode: 'continuable', label: 'child', name: 'reviewer' },
  { version: 0, childId: 'child', childCreatedAt: 1.5, mode: 'one-shot' },
  { version: 0, childId: 7, childCreatedAt: 1, mode: 'one-shot' },
  { version: 0, childId: 'c', childCreatedAt: 1, mode: 'one-shot', label: 3 },
  { version: 3, childId: 'c', childCreatedAt: 1, mode: 'external' },
]
const def = cat.subagentCatalogProjectionDefinition
const foldCat = (events, inherited = 0) => { let s = def.init(header, inherited); for (const e of events) s = def.apply(s, e); return s }
out.catalogView = JSON.parse(JSON.stringify(def.wire.view(foldCat(facts.map((data, seq) => ({ type: 'subagent/catalog', seq, time: 0, data }))))))
out.catalogViewOrder = def.wire.view(foldCat(facts.map((data, seq) => ({ type: 'subagent/catalog', seq, time: 0, data })))).map(e => Object.keys(e))
out.catalogInherited = def.wire.view(foldCat(facts.map((data, seq) => ({ type: seq % 2 ? 'subagent/catalog' : 'x', seq, time: 0, data })), 4))
out.catalogInvalid = invalid.map(data => [data, cap(() => def.wire.view(foldCat([{ type: 'subagent/catalog', seq: 0, time: 0, data }])))].map((x, i) => i === 1 ? ('ok' in x ? 'accepted' : 'rejected') : x))
out.catalogNames = [...cat.catalogNames(def.wire.view(foldCat(facts.map((data, seq) => ({ type: 'subagent/catalog', seq, time: 0, data })))))]
// consumed work and epoch stop reasons
const ev = (type, data) => ({ type, seq: 0, time: 0, data })
const sp = (o) => ev('agent/inbox/spliced', { target: 'next-turn', start: 0, inserted: [], ...o })
const scenarios = {
  empty: [],
  completed: [ev('turn/start', { turn: 1 }), sp({ removedCount: 1 }), ev('step/start', { turn: 1 }), ev('turn/end', { turn: 1, reason: { kind: 'completed' } })],
  maxTokens: [ev('turn/start', { turn: 1 }), ev('step/start', { turn: 1 }), ev('turn/end', { turn: 1, reason: { kind: 'max-tokens' } })],
  interrupted: [ev('turn/start', { turn: 1 }), ev('step/start', { turn: 1 }), ev('turn/end', { turn: 1, reason: { kind: 'interrupted' } })],
  aborted: [ev('turn/start', { turn: 1 }), ev('step/start', { turn: 1 }), ev('turn/end', { turn: 1, reason: { kind: 'aborted' } })],
  error: [ev('turn/start', { turn: 1 }), ev('step/start', { turn: 1 }), ev('turn/end', { turn: 1, reason: { kind: 'error', message: 'x' } })],
  blockedClaim: [ev('turn/start', { turn: 1 }), sp({ removedCount: 1 }), ev('turn/end', { turn: 1, reason: { kind: 'blocked' } })],
  completedClaimOnly: [ev('turn/start', { turn: 1 }), sp({ removedCount: 1 }), ev('turn/end', { turn: 1, reason: { kind: 'completed' } })],
  droppedBefore: [sp({ removedCount: 1, outcome: 'canceled' })],
  droppedReplaced: [sp({ removedCount: 1, outcome: 'canceled', inserted: [{ id: 'm' }] })],
  droppedAfterTurn: [ev('turn/start', { turn: 1 }), ev('step/start', { turn: 1 }), ev('turn/end', { turn: 1, reason: { kind: 'completed' } }), sp({ removedCount: 1, outcome: 'canceled' })],
  droppedThenTurn: [sp({ removedCount: 1, outcome: 'canceled' }), ev('turn/start', { turn: 2 }), ev('step/start', { turn: 2 }), ev('turn/end', { turn: 2, reason: { kind: 'completed' } })],
  noRemovedCount: [ev('turn/start', { turn: 1 }), sp({}), ev('turn/end', { turn: 1, reason: { kind: 'aborted' } })],
  unknownKind: [ev('turn/start', { turn: 1 }), ev('step/start', { turn: 1 }), ev('turn/end', { turn: 1, reason: { kind: 'forked' } })],
  emptyTurn: [ev('turn/start', { turn: 1 }), ev('turn/end', { turn: 1, reason: { kind: 'error' } })],
  twoTurns: [ev('turn/start', { turn: 1 }), ev('step/start', { turn: 1 }), ev('turn/end', { turn: 1, reason: { kind: 'error' } }), ev('turn/start', { turn: 2 }), ev('step/start', { turn: 2 }), ev('turn/end', { turn: 2, reason: { kind: 'completed' } })],
  claimOutsideTurn: [sp({ removedCount: 1 }), ev('turn/start', { turn: 1 }), ev('turn/end', { turn: 1, reason: { kind: 'aborted' } })],
}
out.consumed = Object.fromEntries(Object.entries(scenarios).map(([k, events]) => {
  const w = cw.foldConsumedWork(events)
  return [k, { endTurn: w.end?.data.turn ?? null, droppedUnrun: w.droppedUnrun, stop: life.epochStopReason(w) }]
}))
// diagnostic limit
const long = 'é'.repeat(3000)
const lim = async (d) => (await oop.settleRunResult({ attempt: async () => ({ output: [], stopReason: 'completed', diagnostic: d }), collectOutput: () => [], cancelled: () => false, signal: new AbortController().signal, onAbort: () => {} })).diagnostic
out.diagnostic = { short: await lim('ok'), exact: (await lim('x'.repeat(4096))).length, long: await lim(long), ascii: (await lim('y'.repeat(5000))) }
out.errorDiag = await oop.settleRunResult({ attempt: async () => { throw new Error('boom') }, collectOutput: () => [{ type: 'text', text: 'p' }], collectDiagnostic: () => 'z'.repeat(5000), cancelled: () => false, signal: new AbortController().signal, onAbort: () => {} })
process.stdout.write(JSON.stringify(out, null, 1))
