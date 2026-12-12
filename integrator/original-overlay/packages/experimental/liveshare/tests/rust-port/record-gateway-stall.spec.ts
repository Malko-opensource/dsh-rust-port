// Records the gateway worker's heartbeat after a stalled event loop, with REAL Node timers (no fake
// timers: their advance fires every missed interval tick, Node's loop does not). For the Rust port
// (gateway_worker.rs timer model). One share is opened, then the loop is blocked for STALL_MS
// inside a callback; snapshots are taken at fixed points after it. Output:
// $OUT_DIR/gateway_stall.json. Takes about two minutes.
import { writeFileSync } from 'node:fs'
import { it, vi } from 'vitest'
import { runGatewayWorker } from '../../src/owner-gateway/worker.ts'
import { FakeWebSocket } from '../gateway-worker-fake-ws.ts'

vi.mock('ws', async () => {
  const { FakeWebSocket: Fake } = await import('../gateway-worker-fake-ws.ts')
  return { WebSocket: Fake }
})

const STALL_MS = 80_000
const sleep = (ms: number): Promise<void> => new Promise(resolve => { setTimeout(resolve, ms) })

it('record', { timeout: 300_000 }, async () => {
  const consoleLines: [string, string, number][] = []
  const t0 = Date.now()
  const at = (): number => Math.round((Date.now() - t0) / 1000)
  vi.spyOn(console, 'log').mockImplementation((...args: unknown[]) => { consoleLines.push(['log', args.map(String).join(' '), at()]) })
  vi.spyOn(console, 'warn').mockImplementation((...args: unknown[]) => { consoleLines.push(['warn', args.map(String).join(' '), at()]) })
  const events: unknown[] = []
  Object.defineProperty(process, 'send', { configurable: true, writable: true, value: (event: unknown) => { events.push(event); return true } })
  const before = new Set(process.listeners('message'))
  runGatewayWorker()
  const message = process.listeners('message').find(l => !before.has(l)) as (value: unknown) => void
  message({ type: 'add-share', registrationToken: '11111111-1111-4111-8111-111111111111', share: {
    shareId: 'share', sessionId: 'session', sessionTitle: 'Session', accessMode: 'open',
    relay: 'http://relay.invalid', gatewayToken: 'gateway-token', ownerDisplayName: 'Owner', allowedSubjectIds: [],
  } })
  const socket = FakeWebSocket.instances.at(-1)!
  socket.open()
  const snapshots: Record<string, unknown>[] = []
  const snap = (label: string): void => {
    snapshots.push({ label, at: at(), pings: socket.pingCount, terminated: socket.terminated, readyState: socket.readyState, events: events.length })
  }
  // Block the loop from inside a callback, as a busy host would.
  await new Promise<void>((resolve) => {
    setTimeout(() => {
      const end = Date.now() + STALL_MS
      while (Date.now() < end) { /* stalled */ }
      resolve()
    }, 0)
  })
  snap('stall ended')
  await sleep(5_000)
  snap('stall + 5s')
  await sleep(25_000)
  snap('stall + 30s')
  await sleep(25_000)
  snap('stall + 55s')
  writeFileSync(`${process.env.OUT_DIR!}/gateway_stall.json`, JSON.stringify({ stallMs: STALL_MS, snapshots, console: consoleLines, events }, null, 1))
  for (const id of [...FakeWebSocket.instances.keys()]) FakeWebSocket.instances[id]?.close()
  delete process.send
})
