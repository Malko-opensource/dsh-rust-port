// Records the owner gateway worker (src/owner-gateway/worker.ts) for the Rust port
// (runtime/src/experimental/liveshare/gateway_worker.rs). Each scenario is a list of steps run
// against the real `runGatewayWorker()` with the spec's `ws` double and captured IPC/console, as
// gateway-worker.spec.ts does. The steps and what the worker did are written to
// $OUT_DIR/gateway_worker.json; the Rust test replays the same steps against its fake socket.
import { writeFileSync } from 'node:fs'
import { it, vi } from 'vitest'
import { RELAY_TRANSIENT_ATTEMPT_LIMIT, RELAY_TRANSIENT_WINDOW_MS } from '../../src/owner-gateway/relay-refusal.ts'
import { INITIAL_RETRY_BACKOFF, RETRY_BACKOFF_MAX_MS } from '../../src/owner-gateway/retry-backoff.ts'
import { runGatewayWorker } from '../../src/owner-gateway/worker.ts'
import { FakeWebSocket } from '../gateway-worker-fake-ws.ts'

vi.mock('ws', async () => {
  const { FakeWebSocket: Fake } = await import('../gateway-worker-fake-ws.ts')
  return { WebSocket: Fake }
})

class ExitSignal extends Error {}

type Step = Record<string, unknown>

const R1 = '11111111-1111-4111-8111-111111111111'
const R2 = '22222222-2222-4222-9222-222222222222'
const R3 = '33333333-3333-4333-a333-333333333333'
const R4 = '44444444-4444-4444-b444-444444444444'
const actor = { providerId: 'p', tenantId: 't', subjectId: 'alice' }

function spec(overrides: Record<string, unknown> = {}): Record<string, unknown> {
  return {
    shareId: 'share', sessionId: 'session', sessionTitle: 'Session', accessMode: 'open',
    relay: 'http://relay.invalid', gatewayToken: 'gateway-token', ownerDisplayName: 'Owner',
    allowedSubjectIds: [], ...overrides,
  }
}
const add = (token: string, overrides: Record<string, unknown> = {}): Step => ({ cmd: { type: 'add-share', registrationToken: token, share: spec(overrides) } })

const scenarios: Record<string, Step[]> = {
  'handshake headers and connection': [add(R1, { ownerCredential: 'owner-credential' }), { open: -1 }],
  'platform': [add(R1, { platform: 'linux' }), add(R2)],
  'full spec in the url': [add(R1, { sessionMode: 'write', allowsFork: true, allowedSubjectIds: ['a', 'b'], accessMode: 'selected', expiresAt: '2030-01-01T00:00:00.000Z', ownerCredential: '' })],
  'identical registration': [add(R1), add(R1)],
  'replace and unknown removal': [
    add(R1), { open: 0 }, add(R2, { sessionTitle: 'Renamed' }), { open: 0 },
    { cmd: { type: 'remove-share', shareId: 'absent' } }, { cmd: { type: 'remove-share', shareId: 'share' } },
  ],
  'malformed command': [{ cmd: { type: 'add-shre' } }, { cmd: { type: 'add-share', registrationToken: 'nope', share: spec() } }],
  'shutdown': [add(R1), add(R2, { shareId: 'other' }), { cmd: { type: 'shutdown' } }, { cmd: { type: 'remove-share', shareId: 'share' } }],
  'disconnect': [add(R1), { disconnect: true }],
  'no ipc': [{ noIpc: true }, add(R1), { open: -1 }],
  'request routing': [
    add(R1), { open: -1 },
    { frame: [-1, { type: 'share-rpc', id: 5, body: { op: 'read', id: 9 }, actor }] },
    { advance: 7 },
    { respond: { request: 0, registrationToken: R1, id: 5, shareId: 'share', status: 200, body: { value: 'ok' } } },
    { frame: [-1, { type: 'share-rpc', id: 6, body: { op: 'read' }, actor }] },
    { respond: { request: 1, registrationToken: R1, id: 6, shareId: 'share', status: 204 } },
  ],
  'cancellation': [
    add(R1), { open: -1 },
    { frame: [-1, { type: 'share-rpc', id: 5, body: { op: 'read' }, actor }] },
    { frame: [-1, { type: 'share-rpc', id: 5, body: { op: 'read' }, actor }] },
    { frame: [-1, { type: 'share-rpc-cancel', id: 99 }] },
    { frame: [-1, { type: 'share-rpc-cancel', id: 5 }] },
    { frame: [-1, { type: 'share-rpc', id: 7, body: { op: 'read' }, actor }] },
    { close: [-1, 1000, 'done'] },
  ],
  'dropped answers': [
    add(R1), { open: -1 },
    { respond: { token: 'unknown', registrationToken: R1, id: 1, shareId: 'share', status: 200 } },
    { respond: { token: 'unknown', registrationToken: R1, id: 1, shareId: 'absent', status: 200 } },
    { frame: [-1, { type: 'share-rpc', id: 8, body: { op: 'read' }, actor }] },
    { respond: { request: 0, registrationToken: R2, id: 8, shareId: 'share', status: 200 } },
    { setReadyState: [-1, 2] },
    { respond: { request: 0, registrationToken: R1, id: 8, shareId: 'share', status: 200 } },
    { respond: { request: 0, registrationToken: R1, id: 8, shareId: 'share', status: 200 } },
  ],
  'access state replay': (() => {
    const newest = { type: 'share-access-state', version: 2, accessMode: 'selected', allowedSubjectIds: ['bob'], sessionMode: 'view', allowsFork: true, expiresAt: '2030-02-01T00:00:00Z' }
    return [
      add(R1, { expiresAt: '2030-01-01T00:00:00Z' }), { open: -1 },
      { frame: [-1, newest] },
      { frame: [-1, { ...newest, version: 1, sessionMode: 'write' }] },
      { frame: [-1, { ...newest, version: 2, sessionMode: 'write' }] },
      { frame: [-1, { type: 'share-access-state', version: 3, accessMode: 'open', allowedSubjectIds: ['carol'], sessionMode: 'write' }] },
      { close: [-1, 1000, 'reconnect'] }, { advance: 500 },
      { open: -1 }, { frame: [-1, { ...newest, version: 1 }] }, { close: [-1, 1000, 'again'] }, { advance: 1000 },
    ]
  })(),
  'explicit owner spec wins': [
    add(R1, { sessionMode: 'write', allowsFork: true, expiresAt: '2030-01-01T00:00:00Z' }), { open: -1 },
    { frame: [-1, { type: 'share-access-state', version: 20, accessMode: 'selected', allowedSubjectIds: ['x'], sessionMode: 'view' }] },
    { cmd: { type: 'remove-share', shareId: 'share' } },
    add(R2, { sessionMode: 'view', allowsFork: true, allowedSubjectIds: ['owner-choice'], expiresAt: '2030-01-01T00:00:00Z' }),
    { open: -1 },
    { frame: [-1, { type: 'share-access-state', version: 1, accessMode: 'open', allowedSubjectIds: [], sessionMode: 'view' }] },
  ],
  'refused registration': [add(R1), { open: -1 }, { refuse: [-1, 401] }, { advance: 60_000 }],
  'transient limit': (() => {
    const steps: Step[] = [add(R1)]
    for (let attempt = 1; attempt < RELAY_TRANSIENT_ATTEMPT_LIMIT; attempt += 1) {
      steps.push({ refuse: [-1, 503] }, { advance: RETRY_BACKOFF_MAX_MS })
    }
    steps.push({ refuse: [-1, 503] }, { advance: 3_600_000 }, add(R2))
    return steps
  })(),
  'stalled handshake deadline': [
    add(R1), { advance: RELAY_TRANSIENT_WINDOW_MS - 1 }, { advance: 1 },
    add(R2), { open: -1 }, { reportClose: [0] },
  ],
  'replaced deadline': [add(R1), { advance: RELAY_TRANSIENT_WINDOW_MS - 1 }, add(R2), { advance: 1 }, { open: -1 }],
  'capped delay': (() => {
    const steps: Step[] = [add(R1)]
    const firstCappedRetry = Math.ceil(Math.log2(RETRY_BACKOFF_MAX_MS / INITIAL_RETRY_BACKOFF.delayMs))
    for (let retry = 0; retry <= firstCappedRetry + 1; retry++) {
      const delay = Math.min(INITIAL_RETRY_BACKOFF.delayMs * 2 ** retry, RETRY_BACKOFF_MAX_MS)
      steps.push({ refuse: [-1, 503] }, { advance: delay - 1 }, { count: true }, { advance: 1 }, { count: true })
    }
    return steps
  })(),
  'admission ends the failure count': (() => {
    const steps: Step[] = [add(R1)]
    for (let attempt = 1; attempt < RELAY_TRANSIENT_ATTEMPT_LIMIT; attempt += 1) {
      steps.push({ refuse: [-1, 503] }, { advance: RETRY_BACKOFF_MAX_MS })
    }
    steps.push({ open: -1 }, { close: [-1, 1006, 'reconnect'] }, { advance: RETRY_BACKOFF_MAX_MS },
      { refuse: [-1, 503] }, { advance: RETRY_BACKOFF_MAX_MS })
    return steps
  })(),
  'deferred close after refusal': [
    add(R1), { open: -1 }, { deferClose: true }, { refuse: [-1, 500] }, { fail: [-1, 'socket hang up', true] },
    { flush: true }, { advance: 500 },
  ],
  'never opened at the limit': (() => {
    const steps: Step[] = [add(R1)]
    for (let attempt = 1; attempt < RELAY_TRANSIENT_ATTEMPT_LIMIT; attempt += 1) {
      steps.push({ fail: [-1, 'connect ECONNREFUSED 127.0.0.1:443', true] }, { advance: RETRY_BACKOFF_MAX_MS })
    }
    steps.push({ fail: [-1, 'connect ECONNREFUSED 127.0.0.1:443', true] }, { advance: 3_600_000 })
    return steps
  })(),
  'opened closes are not counted': (() => {
    const steps: Step[] = [add(R1)]
    for (let attempt = 1; attempt <= RELAY_TRANSIENT_ATTEMPT_LIMIT * 2; attempt += 1) {
      steps.push({ open: -1 }, { close: [-1, 1006, 'lost'] }, { advance: RETRY_BACKOFF_MAX_MS })
    }
    return steps
  })(),
  'socket failure backoff': [add(R1), { open: -1 }, { fail: [-1, 'boom', true] }, { advance: 499 }, { count: true }, { advance: 1 }],
  'non-error failure and retired connection': [
    add(R1), { open: 0 }, add(R2), { fail: [0, 'plain failure', false] }, { open: -1 }, { fail: [-1, 'plain failure', false] },
  ],
  'stable connection resets the schedule': [
    add(R1), { open: 0 }, { advance: 30_000 }, { close: [0, 1006, 'stable connection lost'] },
    { advance: 500 }, { open: 1 }, { reportClose: [0] }, { advance: 1_000 }, { close: [1, 1006, 'short connection lost'] },
    { advance: 999 }, { count: true }, { advance: 1 }, { open: 2 }, { advance: 30_000 }, { close: [2, 1006, 'stable again'] },
  ],
  'missed heartbeats': [add(R1), { open: -1 }, { advance: 25_000 }, { advance: 25_000 }, { advance: 25_000 }, { advance: 500 }],
  'heartbeat cleared by traffic': [
    add(R1), { open: -1 }, { advance: 25_000 }, { pong: -1 }, { advance: 25_000 },
    { frame: [-1, { type: 'share-access-state', version: 1, accessMode: 'open', allowedSubjectIds: [], sessionMode: 'view' }] },
    { advance: 25_000 },
  ],
  'no ping when not open': [add(R1), { open: -1 }, { setReadyState: [-1, 0] }, { advance: 25_000 }],
  'unsupported frames': [
    add(R1), { open: -1 }, { raw: [-1, '{not json'] }, { frame: [-1, { type: 'future-frame', id: 7 }] },
    { frame: [-1, { type: 'share-rpc', id: 8, body: {} }] }, { frame: [-1, { type: 'share-rpc-res', id: 9, status: 200 }] },
  ],
  'frames from a replaced socket': [
    add(R1), { open: 0 }, add(R2),
    { frame: [0, { type: 'share-access-state', version: 1, accessMode: 'open', allowedSubjectIds: [], sessionMode: 'view' }] },
    { raw: [0, JSON.stringify({ type: 'future-frame', id: 10 })] },
  ],
  'removal between attempts': [add(R1), { open: -1 }, { close: [-1, 1006, 'lost'] }, { cmd: { type: 'remove-share', shareId: 'share' } }, { advance: 60_000 }],
  'two shares and lone units': [
    add(R3, { shareId: 'a', sessionTitle: 'T\ud800x', relay: 'https://relay.example/base/' }), add(R4, { shareId: 'b' }),
    { open: 0 }, { open: 1 },
    { frame: [0, { type: 'share-rpc', id: 1, body: { op: 'r\udc00', id: 1e400 }, actor }] },
    { frame: [1, { type: 'share-rpc', id: 1, body: { op: 'read', id: 'x' }, actor }] },
    { respond: { request: 1, registrationToken: R4, id: 1, shareId: 'b', status: 500, body: { error: '\ud83d' } } },
    { respond: { request: 0, registrationToken: R3, id: 1, shareId: 'a', status: 200, body: [1, 2] } },
    { cmd: { type: 'shutdown' } },
  ],
}

it('record', async () => {
  vi.useFakeTimers({ now: 1_700_000_000_000 })
  const out: Record<string, unknown>[] = []
  for (const [name, steps] of Object.entries(scenarios)) {
    FakeWebSocket.instances.length = 0
    FakeWebSocket.deferClose = false
    const consoleLines: [string, string][] = []
    const logSpy = vi.spyOn(console, 'log').mockImplementation((...args: unknown[]) => { consoleLines.push(['log', args.map(String).join(' ')]) })
    const warnSpy = vi.spyOn(console, 'warn').mockImplementation((...args: unknown[]) => { consoleLines.push(['warn', args.map(String).join(' ')]) })
    const events: unknown[] = []
    const exits: number[] = []
    const counts: number[] = []
    const messageBefore = new Set(process.listeners('message'))
    const disconnectBefore = new Set(process.listeners('disconnect'))
    const sendDescriptor = Object.getOwnPropertyDescriptor(process, 'send')
    Object.defineProperty(process, 'send', { configurable: true, writable: true, value: (event: unknown) => { events.push(event); return true } })
    const exitSpy = vi.spyOn(process, 'exit').mockImplementation((code?: string | number | null): never => {
      exits.push(Number(code ?? 0))
      throw new ExitSignal('worker exited')
    })
    runGatewayWorker()
    const message = process.listeners('message').find(l => !messageBefore.has(l)) as (value: unknown) => void
    const disconnect = process.listeners('disconnect').find(l => !disconnectBefore.has(l)) as () => void
    const guarded = (run: () => void): void => {
      try { run() } catch (error) { if (!(error instanceof ExitSignal)) throw error }
    }
    const socket = (i: number): FakeWebSocket => {
      const s = FakeWebSocket.instances.at(i)
      if (s === undefined) throw new Error(`${name}: no socket ${String(i)}`)
      return s
    }
    const requests = (): { token: string }[] => events.filter(e => (e as { type: string }).type === 'share-rpc-request') as { token: string }[]
    for (const step of steps) {
      const [kind, arg] = Object.entries(step)[0]!
      const a = arg as unknown[]
      switch (kind) {
        case 'cmd': guarded(() => { message(arg) }); break
        case 'respond': {
          const { request, ...rest } = arg as { request?: number }
          const value = { type: 'share-rpc-response', ...(request === undefined ? {} : { token: requests()[request]!.token }), ...rest }
          guarded(() => { message(value) })
          break
        }
        case 'disconnect': guarded(() => { disconnect() }); break
        case 'noIpc': delete process.send; break
        case 'open': socket(arg as number).open(); break
        case 'frame': socket(a[0] as number).frame(a[1]); break
        case 'raw': socket(a[0] as number).raw(a[1] as string); break
        case 'close': socket(a[0] as number).close(a[1] as number, a[2] as string); break
        case 'reportClose': socket(a[0] as number).reportClose(); break
        case 'fail': socket(a[0] as number).fail(a[2] === true ? new Error(a[1] as string) : a[1] as string); break
        case 'refuse': socket(a[0] as number).refuseHandshake(a[1] as number); break
        case 'pong': socket(arg as number).emit('pong'); break
        case 'setReadyState': socket(a[0] as number).readyState = a[1] as number; break
        case 'deferClose': FakeWebSocket.deferClose = arg as boolean; break
        case 'flush': await Promise.resolve(); await Promise.resolve(); break
        case 'advance': guarded(() => { vi.advanceTimersByTime(arg as number) }); break
        case 'count': counts.push(FakeWebSocket.instances.length); break
        default: throw new Error(`unknown step ${kind}`)
      }
    }
    // Request tokens are random: name them by order of first appearance.
    const names = new Map<string, string>()
    const named = JSON.parse(JSON.stringify(events), (key, value: unknown) => {
      if (key === 'token' && typeof value === 'string' && value !== 'unknown') {
        if (!names.has(value)) names.set(value, `T${String(names.size)}`)
        return names.get(value)
      }
      return value
    }) as unknown[]
    out.push({
      name,
      steps,
      events: named,
      console: consoleLines,
      exits,
      counts,
      sockets: FakeWebSocket.instances.map(s => ({
        url: s.url.href, headers: s.options.headers, sent: s.sent, pings: s.pingCount, terminated: s.terminated, readyState: s.readyState,
      })),
    })
    process.removeListener('message', message)
    process.removeListener('disconnect', disconnect)
    exitSpy.mockRestore()
    logSpy.mockRestore()
    warnSpy.mockRestore()
    if (sendDescriptor === undefined) delete process.send
    else Object.defineProperty(process, 'send', sendDescriptor)
    // Clear leftover timers so one scenario's intervals never fire in the next.
    vi.clearAllTimers()
  }
  vi.useRealTimers()
  writeFileSync(`${process.env.OUT_DIR!}/gateway_worker.json`, JSON.stringify(out, null, 1))
})
