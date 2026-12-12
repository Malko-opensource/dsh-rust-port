import {realpathSync as factoryRealpath} from 'node:fs';
import {fileURLToPath as factoryFilePath} from 'node:url';
const FACTORY=factoryRealpath(factoryFilePath(import.meta.url).replace(/\/[^/]*$/,'')+'/../../..');  // parent folder of dsh-rust-port and dsh-rust-port-checks

type Step = 'now' | 'hop' | 'hop2' | 'twice'
async function order(kinds: Step[]) {
  const f = fixture()
  const log: string[] = []
  kinds.forEach((kind, index) => {
    const name = String.fromCharCode(97 + index)
    const request = () => f.client.requestCleanup('releaseHeldKeys', { runId: name })
    f.client.registerCleanup(async () => {
      log.push('start ' + name)
      if (kind === 'now') await request()
      // held-inputs.ts:41/60: `await this.close()` where close = Promise.resolve().then(async () => requestCleanup)
      if (kind === 'hop') await Promise.resolve().then(async () => request())
      if (kind === 'hop2') { await Promise.resolve(); await Promise.resolve().then(async () => request()) }
      if (kind === 'twice') { await request(); await f.client.requestCleanup('releaseHeldKeys', { runId: name + '2' }) }
    })
  })
  const closing = f.client.dispose()
  for (let i = 0; i < 6; i++) {
    await new Promise(resolve => setTimeout(resolve, 5))
    if (f.requests.length > i) f.reply({ id: f.id(i), result: [] })
  }
  f.finish()
  await closing
  return [...log, ...f.requests.map(request => String(request.params.runId))].join(' ')
}

describe('b7 probe', () => {
  it('records', async () => {
    for (const kinds of [['hop', 'now'], ['now', 'hop'], ['now', 'now'], ['hop2', 'hop', 'now'], ['twice', 'now'], ['hop', 'hop']] as Step[][]) {
      (await import('node:fs')).appendFileSync(FACTORY+'/dsh-rust-port-checks/expB-worker/probes/b7-order-results.txt', JSON.stringify(kinds) + ' ' + await order(kinds) + '\n')
    }
  })
})
