import { it } from 'vitest'
import { Config } from '/Users/potato-m6/factory/dsh-rust-port-checks/original-841f76d/packages/deliverables/tool-present/src/index.ts'
import { resolveSessionTitleLlmConfig as r } from '/Users/potato-m6/factory/dsh-rust-port-checks/original-841f76d/packages/session/session-title-llm/src/index.ts'
const t = (f: () => unknown) => { try { return JSON.stringify(f()) } catch (e) { return 'ERR ' + (e as Error).message } }
it('record', () => {
  console.log('REC maxFiles null', t(() => Config({ maxFiles: null } as never)))
  console.log('REC maxFiles "3"', t(() => Config({ maxFiles: '3' } as never)))
  const base = { maxInputBytes: 1, maxOutputTokens: 1, timeoutMs: 1 }
  console.log('REC both null', t(() => r({ ...base, provider: null, model: null } as never)))
  console.log('REC provider null', t(() => r({ ...base, provider: null } as never)))
  console.log('REC provider undefined', t(() => r({ ...base, provider: undefined, model: undefined } as never)))
})
