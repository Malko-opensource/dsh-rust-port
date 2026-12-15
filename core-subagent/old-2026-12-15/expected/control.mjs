import {realpathSync as factoryRealpath} from 'node:fs';
import {fileURLToPath as factoryFilePath} from 'node:url';
const FACTORY=factoryRealpath(factoryFilePath(import.meta.url).replace(/\/[^/]*$/,'')+'/../../..');  // parent folder of dsh-rust-port and dsh-rust-port-checks
const P = FACTORY+'/dsh-rust-port-checks/original-841f76d/packages'
const { validateControlRequest } = await import(P + '/subagent/subagent/src/control.ts')
const cases = {
  'subagent.prompt': [
    { childSessionId: 'c', delivery: 'queue' },
    { childSessionId: '', delivery: 'queue' },
    { childSessionId: 'c', delivery: 'later' },
    { childSessionId: '', delivery: 'later' },
    { delivery: 'steer' },
    { childSessionId: 5, delivery: 'queue' },
    {},
    null,
    'text',
    [],
    { childSessionId: 'c', delivery: 'queue', extra: 1 },
  ],
  'subagent.interrupt': [
    { childSessionId: '' },
    { childSessionId: 'x' },
    {},
    { childSessionId: null },
  ],
  'subagent.selectModel': [
    { childSessionId: 'c', provider: 'p', model: 'm' },
    { childSessionId: 'c', provider: 'p', model: 'm', reasoningEffort: '' },
    { childSessionId: 'c', provider: '', model: '', reasoningEffort: 'high' },
    { childSessionId: '', provider: 'p', model: 'm' },
    { childSessionId: 'c', provider: 'p' },
    { childSessionId: 'c', provider: 'p', model: 'm', reasoningEffort: 3 },
    { childSessionId: 'c', provider: true, model: [], reasoningEffort: null },
    { childSessionId: [1], provider: { length: 0 }, model: { length: '' }, reasoningEffort: { length: 2 } },
    { childSessionId: { length: null }, provider: { length: [] }, model: { length: [3] }, reasoningEffort: { size: 0 } },
    { childSessionId: { length: true }, provider: { length: false }, model: { length: 'x' }, reasoningEffort: [] },
  ],
}
const out = []
for (const [method, payloads] of Object.entries(cases)) {
  for (const payload of payloads) {
    try {
      validateControlRequest(method, payload)
      out.push({ method, payload, ok: true })
    } catch (e) {
      out.push({ method, payload, error: { code: e.code, message: e.message, details: e.details } })
    }
  }
}
process.stdout.write(JSON.stringify(out, null, 1))
