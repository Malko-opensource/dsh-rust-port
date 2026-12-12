// Records the original assistant-stream fold (SessionAssistantStreamAccumulator via
// SessionAssistantStreamsListener) and the follow listener's wire frames and opening cut,
// for the Rust SessionSignals replay.
// Run: node --import <original>/node_modules/tsx/dist/esm/index.mjs record-assistant.mjs > ../overrides/runtime/src/testdata/assistant_stream.json
import { createRequire } from 'node:module'
import { pathToFileURL } from 'node:url'
import {realpathSync as factoryRealpath} from 'node:fs';
import {fileURLToPath as factoryFilePath} from 'node:url';
const FACTORY=factoryRealpath(factoryFilePath(import.meta.url).replace(/\/[^/]*$/,'')+'/../../..');  // parent folder of dsh-rust-port and dsh-rust-port-checks
const PKG = FACTORY+'/dsh-rust-port-checks/original-841f76d/packages/api/session-controller'
const require = createRequire(PKG + '/package.json')
const load = name => import(pathToFileURL(require.resolve(name)).href)
const { Context } = await load('@deepseek-ai/cordis')
const { ListenerBuffer } = await import(PKG + '/src/history/listener.ts')
const { SessionAssistantStreamsListener } = await import(PKG + '/src/history/assistant-stream.ts')

const json = value => JSON.parse(JSON.stringify(value))
const text = (index, t) => ({ type: 'text-delta', index, text: t })
const reasoning = (index, t) => ({ type: 'reasoning-delta', index, text: t })
const tool = (index, id, args, name) => ({ type: 'tool-call-delta', index, id, ...(name === undefined ? {} : { name }), argumentsDelta: args })

// [session.seq at emission, frame]; session.seq is the next durable seq, so the cursor is seq - 1.
let rev = 0
const start = (attemptId, turn, step, revision = ++rev) => ({ type: 'start', attemptId, revision, turn, step })
const chunk = (attemptId, index, time, c, revision = ++rev) => ({ type: 'chunk', attemptId, revision, index, time, chunk: c })
const end = (attemptId, index, outcome, revision = ++rev) => ({ type: 'end', attemptId, revision, index, outcome })
const steps = [
  [0, start('a1', 1, 1)],
  [0, chunk('a1', 0, 100, { type: 'block-start', index: 0, blockType: 'reasoning' })],
  [0, chunk('a1', 1, 101, reasoning(0, 'think'))],
  [0, chunk('a1', 2, 103, reasoning(0, 'ing'))],
  [0, chunk('a1', 3, 103, text(1, 'he'))],
  [0, chunk('a1', 4, 105, text(1, 'llo'))],
  [0, chunk('a1', 5, 104, text(1, ' back'))],
  [0, chunk('a1', 6, 106, text(2, 'other index'))],
  [0, chunk('a1', 7, 107, tool(3, 'call-1', '{"a"', 'read'))],
  [0, chunk('a1', 8, 109, tool(3, 'call-1', ':1}', 'read'))],
  [0, chunk('a1', 9, 110, tool(3, 'call-1', '!'))],
  [0, chunk('a1', 10, 111, tool(4, '', 'raw'))],
  [0, chunk('a1', 12, 112, text(1, 'index gap'))],
  [0, chunk('a1', 11, 113, text(1, 'after drop'))],
  [2, end('a1', 11, { kind: 'committed', eventType: 'assistant/message', seq: 1 })],
  [2, start('a2', 1, 2)],
  [2, chunk('other', 0, 120, text(0, 'wrong attempt'))],
  [3, start('a3', 2, 1)],
  [3, chunk('a3', 0, 130, text(0, 'x'), rev + 2)],
  [3, start('a4', 2, 2, 1)],
  [3, chunk('a4', 0, 140, text(0, 'fresh'), 2)],
  [4, end('a4', 1, { kind: 'abandoned' }, 3)],
]

const ctx = new Context()
const streams = new SessionAssistantStreamsListener(ctx)
const abort = new AbortController()
const buffer = new ListenerBuffer(ctx, abort.signal)
const listener = streams.bind('s', abort.signal, buffer)
const session = { id: 's', seq: 0 }
const agent = { id: 's', session }
const CUT = 7
const folds = []
let opening
for (const [index, [seq, frame]] of steps.entries()) {
  session.seq = seq
  ctx.emit('agent/assistant-stream', { agent, frame })
  folds.push(json(streams.bind('s', abort.signal, new ListenerBuffer(ctx, abort.signal)).snapshot().baseline))
  if (index === CUT - 1) {
    const { baseline, ordinal } = listener.snapshot()
    listener.setOrdinalCut(ordinal)
    opening = json(baseline)
  }
}
const frames = []
const items = buffer.items()[Symbol.asyncIterator]()
for (;;) {
  const next = await Promise.race([items.next(), new Promise(resolve => setTimeout(() => resolve(undefined), 50))])
  if (next === undefined || next.done) break
  frames.push(json(next.value))
}
abort.abort()
console.log(JSON.stringify({ steps: steps.map(([seq, frame]) => ({ seq, frame })), folds, cut: CUT, opening, frames }, null, 1))
process.exit(0)
