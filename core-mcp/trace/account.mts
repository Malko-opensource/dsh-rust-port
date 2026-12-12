const L = await import('/Volumes/Backup/dsh-rust-port-checks/original-841f76d/packages/mcp/mcp-account/src/locales.ts')
const keys = ['status.checking','status.disconnected','status.waiting-browser','status.authorizing','status.connecting','status.connected','status.reconnect','status.unavailable','detail.reconnect.expired','detail.reconnect.binding','detail.unavailable','hostBrowser','failed','action.reconnect','action.open','action.cancel','action.signOut','action.reauthorize','action.retry','badge.connected','badge.disconnected','badge.reconnect','badge.unavailable','badge.connecting']
const table = Object.fromEntries(keys.map(k => [k, L.text(k)]))
const out: Record<string, unknown> = { locales: table }
try {
  const A = await import('/Volumes/Backup/dsh-rust-port-checks/core-mcp/trace/acct/account.ts')
  const t = (s: string) => ({ en: s })
  const copy = { title: t('T'), connect: t('C'), activation: { title: t('AT'), body: t('AB') }, detail: { disconnected: t('dd'), waitingBrowser: t('dw'), authorizing: t('da'), connecting: t('dc'), connected: t('dk'), rejected: t('dr'), scope: t('ds') }, signOut: { title: t('ST'), body: t('SB') }, notice: { connected: t('NC'), signedOut: t('NS') } }
  const statuses = [
    { state: 'connected', toolCount: 1, connectedAt: 1 }, { state: 'connecting', attempt: 0 }, { state: 'reconnecting', attempt: 1, maxAttempts: 3, nextRetryAt: 1, lastError: 'x' },
    { state: 'waiting-authorization', reason: 'missing', lastError: 'x' }, { state: 'waiting-authorization', reason: 'expired', lastError: 'x' }, { state: 'waiting-authorization', reason: 'rejected', lastError: 'x' },
    { state: 'closed', result: { closeConfirmed: true } }, { state: 'waiting-credentials', lastError: 'x' }, { state: 'disabled' },
    { state: 'failed', reason: 'load', lastError: 'x' }, { state: 'failed', reason: 'cleanup', result: { closeConfirmed: false } }, { state: 'failed', reason: 'gave-up', lastError: 'x' },
  ]
  out.present = statuses.map(status => ({ status, display: A.present({ account: { name: 's', configured: true, status } }, copy) }))
  out.checking = A.present({ account: undefined }, copy)
  out.failedAttempt = A.present({ account: { name: 's', configured: true, status: { state: 'closed', result: { closeConfirmed: true } }, authorization: { id: 'a', phase: 'failed' } } }, copy)
  out.waiting = A.present({ account: { name: 's', configured: true, status: { state: 'connecting', attempt: 0 }, authorization: { id: 'a', phase: 'waiting-browser' } } }, copy)
  out.sectionCopy = A.sectionCopy(copy)
} catch (e) { out.error = String(e) }
console.log(JSON.stringify(out))
