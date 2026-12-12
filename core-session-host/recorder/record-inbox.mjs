// Records inboxProjectionDefinition transitions (scenarios from the original
// core/agent-loop tests/inbox-projection.spec.ts) for the Rust native inbox unit.
// Each `from` state is described by parts; the Rust test rebuilds it by events.
// Run: node --import <original>/node_modules/tsx/dist/esm/index.mjs record-inbox.mjs > ../session_host_src/testdata/inbox.json
import { createRequire } from 'node:module'
import { pathToFileURL } from 'node:url'
import {realpathSync as factoryRealpath} from 'node:fs';
import {fileURLToPath as factoryFilePath} from 'node:url';
const FACTORY=factoryRealpath(factoryFilePath(import.meta.url).replace(/\/[^/]*$/,'')+'/../../..');  // parent folder of dsh-rust-port and dsh-rust-port-checks
const ROOT = FACTORY+'/dsh-rust-port-checks/original-841f76d/packages'
const PKG = ROOT + '/core/agent-loop'
const require = createRequire(PKG + '/package.json')
const load = name => import(pathToFileURL(require.resolve(name)).href)
const { brandString } = await load('@deepseek-ai/dsh-brand')
const { createUserMessage } = await load('@deepseek-ai/dsh-llm')
const { Session } = await load('@deepseek-ai/dsh-session')
const { inboxProjectionDefinition: projection } = await import(PKG + '/src/inbox.ts')

const json = value => JSON.parse(JSON.stringify(value))
const message = (id, text) => ({ ...createUserMessage({ content: [{ type: 'text', text }], source: { kind: 'user' } }), id, time: 1 })
const a = message('msg-a', 'a')
const b = message('msg-b', 'b')
const c = message('msg-c', 'c')
const edited = { ...a, content: [{ type: 'text', text: 'a edited' }] }

const state = (parts = {}) => ({
  queues: { 'next-turn': parts.nextTurn ?? [], 'next-step': parts.nextStep ?? [] },
  claim: { pending: parts.pending ?? [], interrupted: parts.interrupted ?? [] },
})
const scratch = () => Session.create(brandString('inbox-transition'))
const splice = data => scratch().append('agent/inbox/spliced', { start: 0, inserted: [], ...data })
const stepStart = () => scratch().append('step/start', { turn: 1, step: 1 })
const turnEnd = reason => scratch().append('turn/end', { turn: 1, reason })
const fold = (events, initial = projection.init()) => events.reduce((current, event) => projection.apply(current, event), initial)

const transitions = [
  ['insert into next-turn extends the queue and leaves the claim alone', state({ nextTurn: [a], pending: [c] }), splice({ target: 'next-turn', start: 1, inserted: [b] })],
  ['insert into next-step extends that queue only', state({ nextTurn: [a] }), splice({ target: 'next-step', inserted: [b] })],
  ['removal without an outcome is a claim', state({ nextTurn: [a, b], pending: [c] }), splice({ target: 'next-turn', removedCount: 2 })],
  ['canceled removal discards from the queue and both claim lists', state({ nextTurn: [a, b], pending: [a], interrupted: [b] }), splice({ target: 'next-turn', removedCount: 2, outcome: 'canceled' })],
  ['canceled replacement under the same identity keeps the claim lists', state({ nextTurn: [a], interrupted: [a] }), splice({ target: 'next-turn', removedCount: 1, inserted: [edited], outcome: 'canceled' })],
  ['canceled replacement under a new identity discards the claim', state({ nextTurn: [a], interrupted: [a] }), splice({ target: 'next-turn', removedCount: 1, inserted: [b], outcome: 'canceled' })],
  ['step/start settles the pending claim and keeps the interrupted one', state({ nextTurn: [b], pending: [a], interrupted: [c] }), stepStart()],
  ['turn/end interrupted moves the pending claim to interrupted', state({ pending: [a], interrupted: [c] }), turnEnd({ kind: 'interrupted' })],
  ['turn/end with any other reason drops both claim lists', state({ nextTurn: [b], pending: [a], interrupted: [c] }), turnEnd({ kind: 'aborted', reason: { kind: 'user' } })],
  ['an inherited seed cut keeps the parent queue and drops the parent claims', state({ nextTurn: [b], pending: [a], interrupted: [c] }), scratch().append('session/end-seed', { inherited: true })],
  ['step/start without a pending claim', state({ interrupted: [a] }), stepStart()],
  ['turn/end without any claim', state({ nextTurn: [a] }), turnEnd({ kind: 'completed' })],
  ['an inherited seed cut without claims', state({ nextTurn: [a] }), scratch().append('session/end-seed', { inherited: true })],
  ['a resume seed marker', state({ interrupted: [a] }), scratch().append('session/end-seed', {})],
  ['an unrelated event', state({ nextTurn: [a], pending: [b] }), scratch().append('turn/start', { turn: 1 })],
  ['start past the queue end', state({ nextTurn: [a] }), splice({ target: 'next-turn', start: 2 })],
  ['removal past the queue end', state({ nextTurn: [a] }), splice({ target: 'next-turn', removedCount: 2 })],
  ['a negative start', state(), splice({ target: 'next-turn', start: -1 })],
  ['an identity already pending in the other queue', state({ nextStep: [a] }), splice({ target: 'next-turn', inserted: [a] })],
  ['a claim-only change keeps the queue object', state({ nextTurn: [b], pending: [a] }), stepStart()],
].map(([name, from, event]) => {
  try {
    const to = projection.apply(from, event)
    return {
      name, from: json(from), event: json(event), ok: true, to: json(to),
      sameState: Object.is(to, from),
      sameView: Object.is(projection.wire.view(to), projection.wire.view(from)),
    }
  } catch (error) {
    return { name, from: json(from), event: json(event), ok: false, error: error.message }
  }
})

function claimedInput() {
  const session = Session.create(brandString('inbox-claim'))
  const queued = message('msg-queued', 'queued')
  session.append('agent/inbox/spliced', { target: 'next-turn', start: 0, inserted: [queued] })
  session.append('turn/start', { turn: 1 })
  session.append('agent/inbox/spliced', { target: 'next-turn', start: 0, removedCount: 1, inserted: [] })
  return { session, message: queued }
}

const replays = []
{
  const { session } = claimedInput()
  session.append('step/start', { turn: 1, step: 1 })
  session.append('step/end', { turn: 1, step: 1 })
  const next = message('msg-next', 'next step')
  session.append('agent/inbox/spliced', { target: 'next-step', start: 0, inserted: [next] })
  session.append('agent/inbox/spliced', { target: 'next-step', start: 0, removedCount: 1, inserted: [] })
  session.append('turn/end', { turn: 1, reason: { kind: 'interrupted' } })
  replays.push({ name: 'interrupted turn recovers the claims after the last started step', events: json(session.snapshotEvents()), state: json(fold(session.snapshotEvents())) })
}
{
  const { session, message: queued } = claimedInput()
  session.append('turn/end', { turn: 1, reason: { kind: 'interrupted' } })
  session.append('agent/inbox/spliced', { target: 'next-turn', start: 0, inserted: [queued] })
  replays.push({ name: 'an interrupted claim returned to the queue', events: json(session.snapshotEvents()), state: json(fold(session.snapshotEvents())) })
}

console.log(JSON.stringify({
  node: process.version,
  key: projection.key,
  stateVersion: projection.stateVersion,
  summary: projection.wire.summary ?? true,
  init: json(projection.init()),
  transitions,
  replays,
}, null, 1))
