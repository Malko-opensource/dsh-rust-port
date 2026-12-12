// Records the host's tunnel worker supervisor (src/host/tunnel-worker.ts) for the Rust port
// (runtime/src/experimental/liveshare/tunnel_worker.rs): scripted steps against the real
// `TunnelWorker` with tunnel-worker-supervisor.spec.ts's fake child process and fake timers.
// `randomUUID` is replaced by a counter so registration tokens are reproducible.
// Output: $OUT_DIR/tunnel_worker.json.
import { writeFileSync } from 'node:fs'
import { it, vi } from 'vitest'
import { FakeTunnelChild } from '../tunnel-worker-fake-child.ts'

let uuids = 0
vi.mock('node:crypto', async (original) => ({
  ...(await original<typeof import('node:crypto')>()),
  randomUUID: () => `00000000-0000-4000-8000-${String(++uuids).padStart(12, '0')}`,
}))
vi.mock('node:child_process', async () => {
  const { FakeTunnelChild: Fake } = await import('../tunnel-worker-fake-child.ts')
  return { spawn: (executable: string, args: readonly string[]) => new Fake(executable, args) }
})

type Step = Record<string, unknown>
const share = (shareId = 'share-1', extra: Record<string, unknown> = {}): Record<string, unknown> => ({
  shareId, sessionId: `session-${shareId}`, sessionTitle: shareId, accessMode: 'open',
  relay: 'http://relay.invalid', gatewayToken: 'gateway-token', ownerDisplayName: 'Owner',
  allowedSubjectIds: [], ...extra,
})
const add = (shareId = 'share-1', extra: Record<string, unknown> = {}): Step => ({ send: { type: 'add-share', share: share(shareId, extra) } })
const ready = (i: number): Step => ({ msg: [i, { type: 'ready' }] })
const connected = (i: number, shareId = 'share-1'): Step => ({ msg: [i, { type: 'share-connected', registrationToken: `$reg:${String(i)}:${shareId}`, shareId }] })
const T1 = 'aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa'
const T2 = 'bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb'
const request = (i: number, token: string, id: number, shareId = 'share-1'): Step => ({ msg: [i, {
  type: 'share-rpc-request', registrationToken: `$reg:${String(i)}:${shareId}`, token, id, shareId, body: { op: 'read' },
  actor: { providerId: 'p', tenantId: 't', subjectId: 'alice' },
}] })
const state = (i: number, version: number, extra: Record<string, unknown> = {}, shareId = 'share-1'): Step => ({ msg: [i, {
  type: 'share-access-state', registrationToken: `$reg:${String(i)}:${shareId}`, shareId, version,
  accessMode: 'selected', allowedSubjectIds: ['bob'], sessionMode: 'view', ...extra,
}] })

const scenarios: Record<string, Step[]> = {
  'lazy start and queued replay': [add(), { spawn: 0 }, ready(0), add('share-2'), connected(0)],
  'unreadable events and replaced process': [
    add(), { spawn: 0 }, ready(0), connected(0), { msg: [0, { type: 'not-a-worker-event' }] }, { msg: [0, 'text'] },
    { exit: [0, 1] }, { advance: 500 }, ready(0), { exit: [0, 0] },
  ],
  'foreign registration': [add(), { spawn: 0 }, ready(0), { msg: [0, { type: 'share-connected', registrationToken: '99999999-9999-4999-8999-999999999999', shareId: 'share-1' }] }],
  'access state applied to the replay': [
    add('share-1', { expiresAt: '2030-01-01T00:00:00Z', sessionMode: 'write', allowsFork: true }), { spawn: 0 }, ready(0), connected(0),
    state(0, 2, { allowsFork: true, expiresAt: '2030-02-01T00:00:00Z' }), state(0, 1, { sessionMode: 'write' }), state(0, 2, { sessionMode: 'write' }),
    state(0, 3, { accessMode: 'open', allowedSubjectIds: [] }),
    { exit: [0, 1] }, { advance: 500 }, { spawn: 1 }, ready(1),
  ],
  'access state before connection is ignored': [add(), { spawn: 0 }, ready(0), state(0, 5), connected(0), state(0, 1)],
  'request answer correlation': [
    add(), { spawn: 0 }, ready(0), connected(0), request(0, T1, 7),
    { send: { type: 'share-rpc-response', token: T1, id: 8, shareId: 'share-1', status: 200 } },
    { send: { type: 'share-rpc-response', token: T1, id: 7, shareId: 'other', status: 200 } },
    { send: { type: 'share-rpc-response', token: T2, id: 7, shareId: 'share-1', status: 200 } },
    { send: { type: 'share-rpc-response', token: T1, id: 7, shareId: 'share-1', status: 200, body: { v: 1 } } },
    { send: { type: 'share-rpc-response', token: T1, id: 7, shareId: 'share-1', status: 200 } },
  ],
  'cancel matching': [
    add(), { spawn: 0 }, ready(0), connected(0), request(0, T1, 7),
    { msg: [0, { type: 'share-rpc-cancel', registrationToken: '$reg:0:share-1', token: T2, id: 7, shareId: 'share-1' }] },
    { msg: [0, { type: 'share-rpc-cancel', registrationToken: '$reg:0:share-1', token: T1, id: 8, shareId: 'share-1' }] },
    { msg: [0, { type: 'share-rpc-cancel', registrationToken: '$reg:0:share-1', token: T1, id: 7, shareId: 'share-1' }] },
    { send: { type: 'share-rpc-response', token: T1, id: 7, shareId: 'share-1', status: 200 } },
  ],
  'socket loss keeps the registration': [
    add(), { spawn: 0 }, ready(0), connected(0),
    { msg: [0, { type: 'share-closed', registrationToken: '$reg:0:share-1', shareId: 'share-1' }] },
    { msg: [0, { type: 'share-error', registrationToken: '$reg:0:share-1', shareId: 'share-1', message: 'boom' }] },
    { exit: [0, 1] }, { advance: 500 },
  ],
  'queue until ready, drop when gone': [
    add(), { spawn: 0 }, { connected: [0, false] }, ready(0), { connected: [0, true] }, add('share-2'),
    { exitCodeOnly: [0, 1] }, add('share-3'),
  ],
  'child error': [add(), { spawn: 0 }, ready(0), { error: [0, 'ipc broken'] }, { advance: 500 }],
  'late spawn and error from a replaced process': [add(), { exit: [0, 0] }, { spawn: 0 }, { error: [0, 'late failure'] }, { advance: 500 }],
  'traffic after stop began': [add(), { spawn: 0 }, ready(0), connected(0), { stop: true }, ready(0), { exit: [0, 0] }, { flush: true }, { send: { type: 'remove-share', shareId: 'share-1' } }],
  'restart with backoff': [
    add(), { spawn: 0 }, ready(0), connected(0), { exit: [0, 1] }, add('share-2'), { send: { type: 'remove-share', shareId: 'share-1' } },
    { advance: 499 }, { advance: 1 }, { spawn: 1 }, ready(1), { exit: [1, 1] }, { advance: 1000 }, { exit: [2, 1] }, { advance: 2000 },
  ],
  'direct start clears the pending restart': [add(), { spawn: 0 }, ready(0), { exit: [0, 1] }, { start: true }, { advance: 1000 }],
  'replay past a non-registration command': [
    add(), { spawn: 0 }, ready(0), { exit: [0, 1] }, { send: { type: 'remove-share', shareId: 'other' } }, { advance: 500 }, ready(1),
  ],
  'stable process resets the delay': [
    add(), { spawn: 0 }, ready(0), { exit: [0, 1] }, { advance: 500 }, { spawn: 1 }, ready(1), connected(1),
    { advance: 30_000 }, { exit: [1, 1] }, { advance: 500 }, { spawn: 2 }, { exit: [2, 1] }, { advance: 1000 },
  ],
  'no share, no restart; stop cancels a pending restart': [
    add(), { spawn: 0 }, ready(0), { send: { type: 'remove-share', shareId: 'share-1' } }, { exit: [0, 1] }, { advance: 10_000 },
    add(), { spawn: 1 }, { exit: [1, 1] }, { stop: true }, { flush: true }, { advance: 10_000 },
  ],
  'stop before start': [{ stop: true }, { flush: true }, add()],
  'stop waits and kills a hung worker': [
    add(), { spawn: 0 }, ready(0), { stop: true }, { advance: 999 }, { advance: 1 }, { advance: 1000 }, { exit: [0, 0] }, { flush: true },
  ],
  'stop on a disconnected channel': [add(), { spawn: 0 }, ready(0), { connected: [0, false] }, { stop: true }, { exit: [0, 0] }, { flush: true }],
  'stop cancels requests once': [add(), { spawn: 0 }, ready(0), connected(0), request(0, T1, 3), { stop: true }, { exit: [0, 0] }, { flush: true }],
  'exit cancels requests and drops late answers': [
    add(), { spawn: 0 }, ready(0), connected(0), request(0, T1, 3), { exit: [0, 7] },
    { send: { type: 'share-rpc-response', token: T1, id: 3, shareId: 'share-1', status: 200 } },
  ],
  'remove cancels requests; re-add cancels the old ones': [
    add(), add('share-2'), { spawn: 0 }, ready(0), connected(0), connected(0, 'share-2'), request(0, T1, 1), request(0, T2, 2, 'share-2'),
    add(), { send: { type: 'remove-share', shareId: 'share-2' } },
  ],
  'removed registration events after a same-process add': [
    add(), { spawn: 0 }, ready(0), connected(0), { send: { type: 'remove-share', shareId: 'share-1' } }, add(),
    { msg: [0, { type: 'share-connected', registrationToken: '00000000-0000-4000-8000-000000000001', shareId: 'share-1' }] },
    { msg: [0, { type: 'share-access-state', registrationToken: '00000000-0000-4000-8000-000000000001', shareId: 'share-1', version: 9, accessMode: 'open', allowedSubjectIds: [], sessionMode: 'view' }] },
    connected(0), { exit: [0, 1] }, { advance: 500 }, { spawn: 1 }, ready(1),
  ],
}

it('record', async () => {
  vi.useFakeTimers({ now: 1_700_000_000_000 })
  const { TunnelWorker } = await import('../../src/host/tunnel-worker.ts')
  const out: Record<string, unknown>[] = []
  for (const [name, steps] of Object.entries(scenarios)) {
    uuids = 0
    FakeTunnelChild.spawned.length = 0
    const warns: string[] = []
    const warnSpy = vi.spyOn(console, 'warn').mockImplementation((...args: unknown[]) => { warns.push(args.map(String).join(' ')) })
    const worker = new TunnelWorker({ command: { executable: 'node', args: [] } })
    const events: unknown[] = []
    worker.onEvent((event) => { events.push(event) })
    const stops: number[] = []
    const resolve = (value: unknown): unknown => {
      if (typeof value === 'string' && value.startsWith('$reg:')) {
        const [, index, shareId] = value.split(':')
        const child = FakeTunnelChild.spawned[Number(index)]
        const command = child?.sent.find(v => (v as { type?: string }).type === 'add-share'
          && (v as { share?: { shareId?: string } }).share?.shareId === shareId) as { registrationToken?: string } | undefined
        return command?.registrationToken ?? 'unregistered'
      }
      if (Array.isArray(value)) return value.map(resolve)
      if (typeof value === 'object' && value !== null) return Object.fromEntries(Object.entries(value).map(([k, v]) => [k, resolve(v)]))
      return value
    }
    for (const step of steps) {
      const [kind, arg] = Object.entries(step)[0]!
      const a = arg as unknown[]
      const child = (i: number): FakeTunnelChild => FakeTunnelChild.spawned[i]!
      switch (kind) {
        case 'send': worker.send(arg as never); break
        case 'start': worker.start(); break
        case 'spawn': child(arg as number).emit('spawn'); break
        case 'msg': child(a[0] as number).emit('message', resolve(a[1])); break
        case 'exit': child(a[0] as number).exit(a[1] as number); break
        case 'exitCodeOnly': child(a[0] as number).exitCode = a[1] as number; break
        case 'error': child(a[0] as number).emit('error', new Error(a[1] as string)); break
        case 'connected': child(a[0] as number).connected = a[1] as boolean; break
        case 'advance': vi.advanceTimersByTime(arg as number); break
        case 'stop': void worker.stop().then(() => { stops.push(stops.length) }); break
        case 'flush': for (let i = 0; i < 5; i++) await Promise.resolve(); break
        default: throw new Error(`unknown step ${kind}`)
      }
    }
    for (let i = 0; i < 5; i++) await Promise.resolve()
    out.push({
      name, steps, events, warns, stops: stops.length,
      children: FakeTunnelChild.spawned.map(c => ({ sent: c.sent, kills: c.kills })),
    })
    warnSpy.mockRestore()
    vi.clearAllTimers()
  }
  vi.useRealTimers()
  writeFileSync(`${process.env.OUT_DIR!}/tunnel_worker.json`, JSON.stringify(out, null, 1))
})
