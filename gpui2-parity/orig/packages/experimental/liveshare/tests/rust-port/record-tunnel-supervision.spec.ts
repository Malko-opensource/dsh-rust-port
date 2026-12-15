// Records the owner host's tunnel supervision (src/host/tunnel-supervision.ts) for the Rust port
// (runtime/src/experimental/liveshare/tunnel_supervision.rs): the unit spec's harness and fake
// worker, a stubbed fetch that logs every Relay request, fake timers at a fixed clock.
// Output: $OUT_DIR/tunnel_supervision.json.
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { Context } from '@deepseek-ai/cordis'
import { it, vi } from 'vitest'
import { createTunnelSupervision } from '../../src/host/tunnel-supervision.ts'
import { FakeTunnelWorker } from '../tunnel-supervision-fake-worker.ts'

vi.mock('../../src/host/tunnel-worker.ts', async () => {
  const { FakeTunnelWorker: Fake } = await import('../tunnel-supervision-fake-worker.ts')
  return { TunnelWorker: Fake }
})

const RELAY = 'https://relay.example.test/liveshare'
const OTHER = 'https://other.example.test/liveshare'
const NOW = Date.parse('2026-01-01T00:00:00Z')
const ACTOR = { providerId: 'p', tenantId: 't', subjectId: 'alice' }

function share(overrides: Record<string, unknown> = {}): Record<string, unknown> {
  return {
    shareId: 'share-1', sessionId: 'session-1', sessionIds: ['session-1'], sessionTitle: 'Session', accessMode: 'open',
    link: `${RELAY}/?shareId=share-1`, relay: RELAY, gatewayToken: 'gateway-token',
    allowedSubjectIds: [], revision: 1, createdAt: '2026-01-01T00:00:00Z',
    allowsFork: false, sessionMode: 'view', online: false, ...overrides,
  }
}
function spec(overrides: Record<string, unknown> = {}): Record<string, unknown> {
  return {
    shareId: 'share-1', sessionId: 'session-1', sessionIds: ['session-1'], sessionTitle: 'Session', accessMode: 'open',
    relay: RELAY, gatewayToken: 'gateway-token', ownerDisplayName: 'Owner', allowedSubjectIds: [], ...overrides,
  }
}

type Log = unknown[]
interface Options {
  shares?: Record<string, unknown>[]
  pending?: [string, Record<string, unknown>][]
  credential?: Record<string, unknown>
}

function harness(log: Log, options: Options = {}) {
  const root = mkdtempSync(join(tmpdir(), 'liveshare-supervision-'))
  const ownerShares = new Map<string, Record<string, unknown>>()
  for (const entry of options.shares ?? []) ownerShares.set(String(entry.shareId), entry)
  const pendingRemovals = new Map(options.pending ?? [])
  const state = { disposed: false, credential: options.credential, answers: [] as ((...args: unknown[]) => Promise<unknown>)[], persistFails: false }
  const viewerRead = {
    answer: (shareId: string, request: unknown, actor: unknown, signal: AbortSignal) => {
      log.push(['answer', shareId, request, actor])
      signal.addEventListener('abort', () => { log.push(['aborted', shareId, String((signal.reason as Error).message)]) })
      const next = state.answers.shift()
      return next === undefined ? Promise.resolve({ status: 200, body: { ok: true } }) : next()
    },
    closeShare: (shareId: string) => { log.push(['closeShare', shareId]) },
  }
  const relay = {
    applyRelayAccess: (shareId: string, frame: unknown) => { log.push(['applyRelayAccess', shareId, frame]) },
    forgetRelayAccess: (shareId: string) => { log.push(['forgetRelayAccess', shareId]) },
    invalidateRelayAccess: (shareId: string) => { log.push(['invalidateRelayAccess', shareId]) },
  }
  const ctx = new Context()
  const supervision = createTunnelSupervision({
    ctx, ownerShares, pendingRemovals, instanceId: 'instance-1', allowedSubjectIds: ['deployment'],
    ownerContext: { ownerProviderId: 'owner-p', ownerTenantId: 'owner-t' }, ownerIdentity: undefined, relay,
    viewerRead: () => viewerRead,
    accessChanged: () => { log.push(['accessChanged']) },
    cancelShareTurn: (shareId: string) => { log.push(['cancelShareTurn', shareId]) },
    cancelChildTurns: (shareId: string) => { log.push(['cancelChildTurns', shareId]) },
    reconcileSourceAccess: (sessionId: string) => { log.push(['reconcileSourceAccess', sessionId]) },
    disposed: () => state.disposed,
    ownerCredentialFile: join(root, 'owner-credential.json'),
    storedCredential: () => state.credential,
    setStoredCredential: (credential: Record<string, unknown>) => { log.push(['setStoredCredential', credential]); state.credential = credential },
    persistOwnerState: async () => {
      log.push(['persist'])
      if (state.persistFails) throw new Error('disk full')
    },
  } as never)
  const worker = (): FakeTunnelWorker => {
    const instance = FakeTunnelWorker.instances.at(-1)
    if (instance === undefined) throw new Error('supervisor started no worker')
    return instance
  }
  const sent = (): unknown[] => FakeTunnelWorker.instances.flatMap((w, i) => w.sent.map(c => [i, c]))
  const shares = (): unknown[] => [...ownerShares.values()].map(s => ({
    shareId: s.shareId, online: s.online, reconnectStopped: s.reconnectStopped ?? null, sessionTitle: s.sessionTitle, revision: s.revision,
  }))
  const cleanup = (): void => { rmSync(root, { recursive: true, force: true }) }
  return { supervision, ownerShares, pendingRemovals, state, ctx, worker, sent, shares, root, cleanup }
}

type Reply = Response | Error | string | 'hang'
function stubFetch(log: Log, reply: (url: string, init: RequestInit) => Reply): void {
  vi.stubGlobal('fetch', (input: string | URL, init: RequestInit = {}) => {
    const url = String(input)
    log.push(['fetch', Date.now() - NOW, {
      url, method: init.method ?? 'GET', headers: init.headers ?? null, body: init.body ?? null,
      redirect: init.redirect ?? null, signal: init.signal !== undefined,
    }])
    const answer = reply(url, init)
    if (answer === 'hang') {
      return new Promise((_resolve, reject) => {
        init.signal?.addEventListener('abort', () => { reject(init.signal?.reason) })
      })
    }
    if (answer instanceof Response) return Promise.resolve(answer)
    return Promise.reject(answer)
  })
}

const flush = async (): Promise<void> => { for (let i = 0; i < 10; i += 1) await Promise.resolve() }

it('record', async () => {
  vi.useFakeTimers({ now: NOW })
  const out: Record<string, unknown> = {}
  const consoleLines: Log = []
  vi.spyOn(console, 'warn').mockImplementation((line: unknown) => { consoleLines.push(['warn', line]) })
  vi.spyOn(console, 'error').mockImplementation((line: unknown) => { consoleLines.push(['error', line]) })
  const scenario = async (name: string, run: (log: Log) => Promise<unknown>): Promise<void> => {
    FakeTunnelWorker.instances.length = 0
    consoleLines.length = 0
    const log: Log = []
    vi.setSystemTime(NOW)
    const result = await run(log)
    vi.clearAllTimers()
    vi.unstubAllGlobals()
    out[name] = { log, console: [...consoleLines], result: result ?? null, workers: FakeTunnelWorker.instances.map(w => ({ started: w.started, stopped: w.stopped })) }
  }

  await scenario('settlements', async (log) => {
    const h = harness(log, { shares: [share({ online: true })] })
    const results: unknown[] = []
    const first = h.supervision.waitForShare('share-1', 1_000)
    h.supervision.send({ type: 'add-share', share: spec() } as never)
    h.worker().emit({ type: 'share-connected', registrationToken: 'r', shareId: 'share-1' })
    results.push(await first)
    const refused = h.supervision.waitForShare('share-1', 1_000)
    h.worker().emit({ type: 'share-error', registrationToken: 'r', shareId: 'share-1', message: 'relay refused registration status=401' })
    results.push(await refused)
    const unexplained = h.supervision.waitForShare('share-1', 1_000)
    h.worker().emit({ type: 'share-error', registrationToken: 'r', shareId: 'share-1', message: '', reconnectStopped: true })
    results.push(await unexplained, h.shares())
    const closed = h.supervision.waitForShare('share-1', 1_000)
    h.worker().emit({ type: 'share-closed', registrationToken: 'r', shareId: 'share-1' })
    results.push(h.shares())
    await vi.advanceTimersByTimeAsync(999)
    results.push('999')
    await vi.advanceTimersByTimeAsync(1)
    results.push(await closed)
    // A second wait for the same share replaces the first entry; the first one's timer removes it.
    const a = h.supervision.waitForShare('share-1', 1_000)
    await vi.advanceTimersByTimeAsync(500)
    const b = h.supervision.waitForShare('share-1', 1_000)
    void b.then(value => { results.push(['b', Date.now() - NOW, value]) })
    await vi.advanceTimersByTimeAsync(500)
    results.push(['a', Date.now() - NOW, await a])
    h.worker().emit({ type: 'share-connected', registrationToken: 'r', shareId: 'share-1' })
    await flush()
    await vi.advanceTimersByTimeAsync(500)
    h.supervision.send({ type: 'remove-share', shareId: 'share-1' } as never)
    h.worker().emit({ type: 'share-error', registrationToken: 'r', shareId: 'absent', message: 'boom' })
    results.push(h.sent(), h.shares())
    h.cleanup()
    return results
  })

  await scenario('reconnect marker', async (log) => {
    const h = harness(log, { shares: [share()] })
    const results: unknown[] = []
    const stopped = { type: 'share-error', registrationToken: 'r', shareId: 'share-1', reconnectStopped: true, message: 'deadline reached' }
    h.supervision.send({ type: 'add-share', share: spec() } as never)
    h.worker().emit(stopped)
    results.push(h.shares())
    h.supervision.send({ type: 'add-share', share: spec() } as never)
    results.push(h.shares())
    h.worker().emit(stopped)
    h.worker().emit({ type: 'share-error', registrationToken: 'r', shareId: 'share-1', reconnectStopped: false, message: 'x' })
    results.push(h.shares())
    h.worker().emit(stopped)
    h.worker().emit({ type: 'share-connected', registrationToken: 'r', shareId: 'share-1' })
    results.push(h.shares())
    h.cleanup()
    return results
  })

  await scenario('viewer requests', async (log) => {
    const h = harness(log, { shares: [share()] })
    const access = { type: 'share-access-state', registrationToken: 'r', shareId: 'share-1', version: 1, accessMode: 'open', allowedSubjectIds: [], sessionMode: 'view' }
    const request = (token: string, id: number, body: unknown = { op: 'call', path: '/api/session/list', body: {} }) => ({
      type: 'share-rpc-request', registrationToken: 'r', token, id, shareId: 'share-1', body, actor: ACTOR,
    })
    const cancel = (token: string, id: number) => ({ type: 'share-rpc-cancel', registrationToken: 'r', token, id, shareId: 'share-1' })
    h.supervision.send({ type: 'add-share', share: spec() } as never)
    h.worker().emit(access)
    for (const body of [
      { op: 'nope' }, null, 'text', { op: 'call', path: 'relative', body: {} }, { op: 'call', path: '/x' },
      { op: 'stream-open', id: 1, endpoint: 'e' }, { op: 'stream-open', id: 0, endpoint: 'e', payload: {} },
      { op: 'stream-open', id: 1.5, endpoint: 'e', payload: {} }, { op: 'stream-open', id: 1, endpoint: '', payload: {} },
      { op: 'stream-next', id: -1 }, { op: 'stream-cancel', id: '1' }, { op: 'asset', path: 3 },
    ]) h.worker().emit(request('bad', 2, body))
    for (const [i, body] of [
      { op: 'call', path: '/api/session/list', body: null },
      { op: 'stream-open', id: 9007199254740991, endpoint: 'events', payload: { a: 1 }, extra: true },
      { op: 'stream-next', id: 3 }, { op: 'stream-cancel', id: 4 }, { op: 'asset', path: '' },
    ].entries()) h.worker().emit(request(`ok-${String(i)}`, 10 + i, body))
    await flush()
    // A rejected read with an Error and with a plain value.
    h.state.answers.push(async () => { throw new Error('boom') }, async () => { throw 'plain failure' })
    h.worker().emit(request('e1', 20))
    h.worker().emit(request('e2', 21))
    await flush()
    // Cancelled before the answer, answered late, failed late.
    let resolveLate: ((value: unknown) => void) | undefined
    let rejectLate: ((value: unknown) => void) | undefined
    h.state.answers.push(() => new Promise((resolve) => { resolveLate = resolve }), () => new Promise((_r, reject) => { rejectLate = reject }))
    h.worker().emit(request('late', 30))
    h.worker().emit(request('late-fail', 31))
    h.worker().emit(cancel('late', 30))
    h.worker().emit(cancel('late-fail', 31))
    h.worker().emit(cancel('unknown', 1))
    resolveLate?.({ status: 200, body: { late: true } })
    rejectLate?.(new Error('late failure'))
    await flush()
    // A replacement request under the same token: the older answer still reports its id, and a
    // cancel after that aborts the replacement.
    let resolveOld: ((value: unknown) => void) | undefined
    let resolveNew: ((value: unknown) => void) | undefined
    h.state.answers.push(() => new Promise((resolve) => { resolveOld = resolve }), () => new Promise((resolve) => { resolveNew = resolve }))
    h.worker().emit(request('same', 40))
    h.worker().emit(request('same', 41))
    resolveOld?.({ status: 201, body: { id: 40 } })
    await flush()
    h.worker().emit(cancel('same', 41))
    resolveNew?.({ status: 200, body: { id: 41 } })
    await flush()
    const results = [h.sent()]
    h.cleanup()
    return results
  })

  await scenario('registration payloads', async (log) => {
    const results: unknown[] = []
    const named = harness(log, { credential: { relay: RELAY, credential: 'relay-token', displayName: 'Credential Owner', subjectId: 'ou_1' } })
    results.push(named.supervision.shareSpec({ ...spec({ allowedSubjectIds: ['alice', 'deployment', 'alice'], expiresAt: '2030-01-01T00:00:00Z', allowsFork: true, sessionMode: 'write', sessionIds: ['session-1', 'session-2'] }) } as never, named.state.credential as never))
    results.push(named.supervision.shareSpec(spec({ relay: `${RELAY}/` }) as never, named.state.credential as never))
    results.push(named.supervision.shareSpec(spec({ relay: OTHER }) as never, named.state.credential as never))
    const subject = harness(log, { credential: { relay: RELAY, credential: 'token', subjectId: ' p:t:ou_123 ', displayName: '' } })
    results.push(subject.supervision.shareSpec(spec() as never, subject.state.credential as never))
    const host = harness(log)
    results.push(host.supervision.shareSpec(spec({ relay: 'https://relay.example.test:8443/liveshare' }) as never, undefined))
    results.push(host.supervision.shareSpec(spec({ relay: 'https://relay.example.test:443/liveshare' }) as never, undefined))
    // An expired credential still registers a held share.
    results.push(host.supervision.shareSpec(spec() as never, { relay: RELAY, credential: 'old', expiresAt: '2000-01-01T00:00:00Z' } as never))
    for (const bad of [{ sessionIds: [] }, { relay: 'not a url' }]) {
      try { host.supervision.shareSpec(spec(bad) as never, undefined) } catch (error) { results.push(['throws', String(error)]) }
    }
    vi.spyOn(process, 'platform', 'get').mockReturnValue('freebsd')
    results.push(host.supervision.shareSpec(spec() as never, undefined))
    vi.restoreAllMocks()
    vi.spyOn(console, 'warn').mockImplementation((line: unknown) => { consoleLines.push(['warn', line]) })
    vi.spyOn(console, 'error').mockImplementation((line: unknown) => { consoleLines.push(['error', line]) })
    for (const h of [named, subject, host]) h.cleanup()
    return results
  })

  await scenario('reregister offline shares', async (log) => {
    const h = harness(log, {
      shares: [
        share({ shareId: 'offline', online: false, reconnectStopped: true }),
        share({ shareId: 'online', online: true }),
        share({ shareId: 'other', relay: OTHER, online: false }),
        share({ shareId: 'second', online: false, expiresAt: '2030-01-01T00:00:00Z' }),
      ],
    })
    h.supervision.reregisterOfflineShares(RELAY, { relay: RELAY, credential: 'token', displayName: 'Owner' } as never)
    const results = [h.sent(), h.shares()]
    h.state.disposed = true
    h.supervision.reregisterOfflineShares(RELAY, { relay: RELAY, credential: 'token' } as never)
    results.push(h.sent().length)
    h.cleanup()
    return results
  })

  await scenario('credentials and identity', async (log) => {
    const results: unknown[] = []
    const h = harness(log, { credential: { relay: RELAY, credential: 'token', expiresAt: '2000-01-01T00:00:00Z' } })
    results.push(h.supervision.credentialForRelay(RELAY, h.state.credential as never) ?? null)
    results.push(h.supervision.credentialForRelay(`${RELAY}/?x=1`, { relay: RELAY, credential: 'fresh', expiresAt: '2030-01-01T00:00:00Z' } as never) ?? null)
    results.push(h.supervision.credentialForRelay(RELAY, { relay: RELAY, credential: 'forever' } as never) ?? null)
    results.push(h.supervision.credentialForRelay(OTHER, { relay: RELAY, credential: 'fresh' } as never) ?? null)
    results.push(h.supervision.claimableCredentialForRelay(`${RELAY}/`) ?? null)
    results.push(h.supervision.claimableCredentialForRelay(OTHER) ?? null)
    try { h.supervision.credentialForRelay('ftp://x', undefined) } catch (error) { results.push(['throws', String(error)]) }
    const c = { relay: RELAY, credential: 'token', displayName: 'Owner', subjectId: 's', avatarUrl: 'https://a/x.png', expiresAt: '2030-01-01T00:00:00Z' }
    results.push(h.supervision.ownerIdentityStatus(RELAY, {}, c as never))
    h.supervision.factsFor(`${RELAY}/`).supportsCredentials = false
    results.push(h.supervision.ownerIdentityStatus(RELAY, {}, c as never))
    h.supervision.factsFor(RELAY).supportsCredentials = true
    h.supervision.factsFor(RELAY).claim = { claimed: 2, skipped: 1 }
    results.push(h.supervision.ownerIdentityStatus(RELAY, { renewed: false }, c as never))
    results.push(h.supervision.ownerIdentityStatus(RELAY, { renewed: true, claim: { claimed: 1, skipped: 0 } }, c as never))
    results.push(h.supervision.ownerIdentityStatus(OTHER, {}, c as never))
    results.push(h.supervision.ownerIdentityStatus(RELAY, {}, { ...c, expiresAt: '2000-01-01T00:00:00Z' } as never))
    results.push(h.supervision.ownerIdentityStatus(RELAY, {}, undefined))
    h.cleanup()
    return results
  })

  await scenario('expiry', async (log) => {
    const h = harness(log, { shares: [share({ sessionIds: ['session-1', 'session-2'], expiresAt: '2026-01-01T00:01:00Z' })] })
    const results: unknown[] = []
    h.supervision.scheduleShareExpiry(h.ownerShares.get('share-1') as never)
    await vi.advanceTimersByTimeAsync(59_999)
    results.push(['at 59999', log.length])
    await vi.advanceTimersByTimeAsync(1)
    results.push(['at 60000', [...log]])
    // A deadline extended while armed re-arms to the new deadline.
    log.length = 0
    h.ownerShares.set('share-2', share({ shareId: 'share-2', expiresAt: '2026-01-01T00:02:00Z' }))
    h.supervision.scheduleShareExpiry(h.ownerShares.get('share-2') as never)
    h.ownerShares.set('share-2', share({ shareId: 'share-2', sessionIds: ['session-9'], expiresAt: '2026-01-01T00:03:00Z' }))
    await vi.advanceTimersByTimeAsync(60_000)
    results.push(['extended at 120000', log.length])
    await vi.advanceTimersByTimeAsync(60_000)
    results.push(['extended at 180000', [...log]])
    // Removed before it fired: the armed session ids are used.
    log.length = 0
    const removed = share({ shareId: 'gone', sessionIds: ['session-g'], expiresAt: '2026-01-01T00:04:00Z' })
    h.ownerShares.set('gone', removed)
    h.supervision.scheduleShareExpiry(removed as never)
    h.ownerShares.delete('gone')
    await vi.advanceTimersByTimeAsync(60_000)
    results.push(['removed', [...log]])
    // A past deadline fires at once; no deadline, a bad date, and a cleared one never fire.
    log.length = 0
    const past = share({ shareId: 'past', expiresAt: '2025-01-01T00:00:00Z' })
    h.ownerShares.set('past', past)
    h.supervision.scheduleShareExpiry(past as never)
    for (const [id, expiresAt] of [['none', undefined], ['bad', 'not a date'], ['cleared', '2026-01-01T00:05:00Z']] as const) {
      const entry = share({ shareId: id, sessionIds: [id], ...(expiresAt === undefined ? {} : { expiresAt }) })
      h.ownerShares.set(id, entry)
      h.supervision.scheduleShareExpiry(entry as never)
    }
    h.supervision.clearShareExpiry('cleared')
    h.supervision.clearShareExpiry('absent')
    await vi.advanceTimersByTimeAsync(0)
    results.push(['past at +0', [...log]])
    await vi.advanceTimersByTimeAsync(1)
    results.push(['past at +1', [...log]])
    await vi.advanceTimersByTimeAsync(3_600_000)
    results.push(['others', [...log]])
    // A far deadline waits in capped steps.
    log.length = 0
    const far = share({ shareId: 'far', expiresAt: '2030-01-01T00:00:00Z' })
    h.ownerShares.set('far', far)
    h.supervision.scheduleShareExpiry(far as never)
    const farAt = Date.parse('2030-01-01T00:00:00Z')
    await vi.advanceTimersByTimeAsync(farAt - Date.now() - 1)
    results.push(['far -1', log.length, vi.getTimerCount()])
    await vi.advanceTimersByTimeAsync(1)
    results.push(['far', [...log]])
    h.cleanup()
    return results
  })

  await scenario('relay rows', async (log) => {
    const results: unknown[] = []
    const h = harness(log, { pending: [['old', { relay: RELAY, shareId: 'old', gatewayToken: 't1' }], ['odd', { relay: RELAY, shareId: 'a b&c=d', gatewayToken: 't2' }]] })
    for (const reply of [new Response('', { status: 200 }), new Response(null, { status: 204 }), new Response('', { status: 404 }),
      new Response('', { status: 500 }), new Error('offline'), 'hang'] as Reply[]) {
      stubFetch(log, () => reply)
      const row = h.supervision.deleteRelayRow(RELAY, 'share 1/ü', 'token')
      await vi.advanceTimersByTimeAsync(5_000)
      results.push(await row)
    }
    stubFetch(log, () => new Response('', { status: 200 }))
    results.push(await h.supervision.deleteRelayRow('not a url', 'x', 'token'))
    results.push(await h.supervision.deleteRelayRow(`${RELAY}?q=1`, 'x', 'token'))
    results.push(['rows', [...log]])
    // Flush: one owed row fails, so the retry backs off 30 s, 60 s, ... capped at 30 min.
    log.length = 0
    let failures = 7
    stubFetch(log, (url) => url.includes('shareId=odd') ? new Response('', { status: 500 })
      : (failures-- > 0 ? new Response('', { status: 500 }) : new Response('', { status: 200 })))
    h.pendingRemovals.delete('odd')
    h.pendingRemovals.set('odd', { relay: RELAY, shareId: 'odd', gatewayToken: 't2' })
    await h.supervision.flushPendingRemovals()
    await vi.advanceTimersByTimeAsync(6 * 3_600_000)
    results.push(['backoff', [...log], [...h.pendingRemovals.keys()]])
    // A delivered row resets the wait; a failed persist is swallowed.
    log.length = 0
    h.state.persistFails = true
    h.pendingRemovals.set('third', { relay: RELAY, shareId: 'third', gatewayToken: 't3' })
    stubFetch(log, (url) => url.includes('shareId=odd') ? new Response('', { status: 500 }) : new Response('', { status: 200 }))
    await h.supervision.flushPendingRemovals()
    await vi.advanceTimersByTimeAsync(30_000)
    results.push(['reset', [...log], [...h.pendingRemovals.keys()]])
    // Arming twice keeps one timer; a disposed host arms none; nothing owed arms none.
    log.length = 0
    h.supervision.armPendingRemovalRetry()
    h.supervision.armPendingRemovalRetry()
    results.push(['armed twice', vi.getTimerCount()])
    h.state.disposed = true
    h.supervision.armPendingRemovalRetry()
    results.push(['disposed', vi.getTimerCount()])
    h.state.disposed = false
    h.pendingRemovals.clear()
    h.supervision.armPendingRemovalRetry()
    results.push(['empty', vi.getTimerCount()])
    await h.supervision.flushPendingRemovals()
    results.push(['flush empty', [...log]])
    h.cleanup()
    return results
  })

  await scenario('connected flushes', async (log) => {
    const h = harness(log, { shares: [share()], pending: [['old', { relay: RELAY, shareId: 'old', gatewayToken: 't' }]] })
    stubFetch(log, () => new Response('', { status: 200 }))
    h.supervision.send({ type: 'add-share', share: spec() } as never)
    h.worker().emit({ type: 'share-connected', registrationToken: 'r', shareId: 'share-1' })
    await flush()
    const results = [h.shares(), [...h.pendingRemovals.keys()]]
    h.cleanup()
    return results
  })

  await scenario('titles', async (log) => {
    const results: unknown[] = []
    const missing = harness(log, { shares: [share()] })
    await missing.supervision.reconcileShareTitles()
    missing.ctx.provide('sessions', { get: () => ({ id: 'x' }) } as never)
    await missing.supervision.reconcileShareTitles()
    results.push(missing.shares())
    const h = harness(log, {
      shares: [share(), share({ shareId: 'share-2', sessionIds: ['session-2'] }), share({ shareId: 'share-3', sessionIds: ['session-3'] }),
        share({ shareId: 'share-4', sessionIds: ['session-4'] }), share({ shareId: 'share-5', sessionIds: ['absent'] })],
    })
    const titles: Record<string, unknown> = { 'session-1': { title: 'Renamed' }, 'session-2': { title: 'Session' }, 'session-3': { title: 42 }, 'session-4': undefined }
    h.ctx.provide('sessions', { get: (id: string) => id === 'absent' ? undefined : { id } } as never)
    h.ctx.provide('sessionTitle', { get: (session: { id: string }) => titles[session.id] } as never)
    await h.supervision.reconcileShareTitles()
    results.push(h.shares(), h.sent())
    h.state.persistFails = true
    titles['session-2'] = { title: 'Second' }
    titles['session-3'] = { title: 'Third' }
    try { await h.supervision.reconcileShareTitles() } catch (error) { results.push(['throws', String(error)]) }
    results.push(h.shares(), h.sent().length)
    missing.cleanup()
    h.cleanup()
    return results
  })

  await scenario('credential probe', async (log) => {
    const results: unknown[] = []
    const h = harness(log, { credential: { relay: RELAY, credential: 'token', expiresAt: '2030-01-01T00:00:00.000Z' } })
    for (const reply of [
      Response.json({ supported: true, ownerCredentialExpiresAt: '2030-03-17T17:46:40Z' }),
      Response.json({ supported: true }),
      Response.json({ supported: 'yes', ownerCredentialExpiresAt: '2030-03-17T17:46:40.000Z' }),
      Response.json({ supported: true, ownerCredentialExpiresAt: 'not a date' }),
      Response.json(null), Response.json(7), new Response('not json', { status: 200 }), new Response('', { status: 503 }),
      new Error('offline'), 'hang',
    ] as Reply[]) {
      stubFetch(log, () => reply)
      h.supervision.factsFor(RELAY).supportsCredentials = undefined as never
      const probe = h.supervision.probeRelayCredentialSupport(`${RELAY}/`)
      await vi.advanceTimersByTimeAsync(5_000)
      await probe
      results.push([h.supervision.factsFor(RELAY).supportsCredentials ?? null, h.state.credential])
    }
    // No credential for this address: no header.
    const bare = harness(log, { credential: { relay: OTHER, credential: 'other-token' } })
    stubFetch(log, () => Response.json({ supported: true, ownerCredentialExpiresAt: '2031-01-01T00:00:00Z' }))
    await bare.supervision.probeRelayCredentialSupport(RELAY)
    results.push([bare.supervision.factsFor(RELAY).supportsCredentials ?? null, bare.state.credential])
    // Unwritable file keeps the horizon.
    rmSync(join(h.root, 'owner-credential.json'), { force: true })
    mkdirSync(join(h.root, 'owner-credential.json'))
    stubFetch(log, () => Response.json({ supported: true, ownerCredentialExpiresAt: '2031-01-01T00:00:00Z' }))
    await h.supervision.probeRelayCredentialSupport(RELAY)
    results.push(h.state.credential)
    // Disposed while in flight.
    const d = harness(log)
    stubFetch(log, () => { d.state.disposed = true; return Response.json({ supported: true }) })
    await d.supervision.probeRelayCredentialSupport(RELAY)
    results.push(d.supervision.factsFor(RELAY).supportsCredentials ?? null)
    try { await d.supervision.probeRelayCredentialSupport('ftp://x') } catch (error) { results.push(['throws', String(error)]) }
    for (const x of [h, bare, d]) x.cleanup()
    return results
  })

  await scenario('claims', async (log) => {
    const h = harness(log, {
      shares: [share({ shareId: 'a' }), share({ shareId: 'b&c' }), share({ shareId: 'c', relay: OTHER }), share({ shareId: 'd', relay: `${RELAY}/` }),
        share({ shareId: 'e' }), share({ shareId: 'f' }), share({ shareId: 'g' })],
      credential: { relay: RELAY, credential: 'token', expiresAt: '2030-01-01T00:00:00.000Z' },
    })
    const results: unknown[] = []
    stubFetch(log, (url) => {
      if (url.includes('shareId=a')) return Response.json({ claimed: true, ownerCredentialExpiresAt: '2032-01-01T00:00:00Z' })
      if (url.includes('shareId=b')) return Response.json({ claimed: false })
      if (url.includes('shareId=d')) return Response.json({ claimed: 'yes' })
      if (url.includes('shareId=e')) return Response.json(null)
      if (url.includes('shareId=f')) return new Response('nope', { status: 200 })
      return new Response('', { status: 500 })
    })
    results.push(await h.supervision.claimOwnedShares(RELAY, 'token'), h.state.credential)
    results.push(await h.supervision.claimOwnedShares(RELAY, undefined))
    results.push(await h.supervision.claimOwnedShares(RELAY, 'other-token'), h.state.credential)
    stubFetch(log, () => { h.state.disposed = true; return Response.json({ claimed: true }) })
    results.push(await h.supervision.claimOwnedShares(RELAY, 'token'))
    results.push(await h.supervision.claimOwnedShares(RELAY, 'token'))
    h.cleanup()
    return results
  })

  await scenario('connectivity', async (log) => {
    const h = harness(log)
    const results: unknown[] = []
    for (const reply of [new Response('', { status: 401 }), new Response('', { status: 302, headers: { location: '/x' } }),
      Object.assign(new Error('fetch failed'), { cause: Object.assign(new Error('getaddrinfo ENOTFOUND relay.example.test'), { code: 'ENOTFOUND' }) }),
      'plain failure', new Error('no cause'), 'hang'] as Reply[]) {
      stubFetch(log, () => reply)
      const probe = h.supervision.probeRelayConnectivity(RELAY)
      await vi.advanceTimersByTimeAsync(5_000)
      results.push(await probe)
    }
    h.cleanup()
    return results
  })

  await scenario('registration check', async (log) => {
    const h = harness(log)
    const results: unknown[] = []
    const replies: Reply[] = [
      Response.json({ ok: true }), Response.json({ ok: true, extra: 1 }),
      Response.json({ ok: false, code: 'owner credential required', reason: 'signature-invalid' }),
      Response.json({ ok: false, code: 'owner credential invalid' }),
      Response.json({ ok: false, code: 'gateway authentication required' }),
      Response.json({ ok: false, code: 'share withdrawn' }), Response.json({ ok: false, code: '' }),
      new Response('', { status: 503 }), new Response('', { status: 500 }), new Response('{"ok":true}', { status: 201 }), new Response('', { status: 302 }),
      Object.assign(new Error('fetch failed'), { cause: Object.assign(new Error('dns'), { code: 'ENOTFOUND' }) }),
      new Response('not json', { status: 200 }), new Response('', { status: 200 }),
      Response.json({}), Response.json([]), Response.json({ ok: false }), Response.json({ ok: false, code: 7 }),
      Response.json({ verdict: 'accepted' }), Response.json(null), Response.json('accepted'), 'hang',
    ]
    for (const reply of replies) {
      stubFetch(log, () => reply)
      const probe = h.supervision.probeRelayPublish(RELAY, spec({ ownerCredential: 'owner-token' }) as never)
      await vi.advanceTimersByTimeAsync(5_000)
      results.push(await probe)
    }
    stubFetch(log, () => Response.json({ ok: true }))
    for (const overrides of [{}, { ownerCredential: '' }, { gatewayToken: 'ü-token', sessionId: 'session-x', accessMode: 'selected' }]) {
      results.push(await h.supervision.probeRelayPublish(RELAY, spec(overrides) as never))
    }
    results.push(FakeTunnelWorker.instances.length)
    h.cleanup()
    return results
  })

  await scenario('dispose', async (log) => {
    const h = harness(log, { pending: [['old', { relay: RELAY, shareId: 'old', gatewayToken: 't' }]], shares: [share({ expiresAt: '2026-01-01T00:01:00Z' })] })
    const results: unknown[] = []
    let resolveRead: ((value: unknown) => void) | undefined
    h.state.answers.push(() => new Promise((resolve) => { resolveRead = resolve }))
    h.supervision.send({ type: 'add-share', share: spec() } as never)
    h.worker().emit({ type: 'share-rpc-request', registrationToken: 'r', token: 't', id: 1, shareId: 'share-1', body: { op: 'asset', path: '/a' }, actor: ACTOR })
    const waiting = h.supervision.waitForShare('share-1', 10_000)
    h.supervision.scheduleShareExpiry(h.ownerShares.get('share-1') as never)
    h.supervision.armPendingRemovalRetry()
    let disposed = false
    const disposal = h.supervision.dispose(() => { log.push(['closeViewer']) }).then(() => { disposed = true })
    await flush()
    results.push(['before read settles', disposed, vi.getTimerCount()])
    resolveRead?.({ status: 200, body: {} })
    await disposal
    results.push(await waiting, disposed, vi.getTimerCount(), h.sent())
    await vi.advanceTimersByTimeAsync(3_600_000)
    // A second dispose with no worker.
    await h.supervision.dispose(() => { log.push(['closeViewer again']) })
    h.supervision.send({ type: 'remove-share', shareId: 'share-1' } as never)
    results.push(FakeTunnelWorker.instances.length)
    h.cleanup()
    return results
  })

  vi.useRealTimers()
  const dir = process.env.OUT_DIR
  if (dir === undefined) throw new Error('set OUT_DIR')
  writeFileSync(join(dir, 'tunnel_supervision.json'), `${JSON.stringify(out, null, 1)}\n`)
}, 120_000)
