// The DetailFailure contract of `detailPath`, which the recording keeps only as name + message.
// The port's error must be `instanceof` the `DetailFailure` the pinned caller imports through the
// package entry (packages/boot/plugin-market/src/index.ts:16-17, `instanceof` at :344, resolved to
// packages/util/plugin-detail/lib/index.js). `detailPath` itself is not exported there (the
// caller meets it through `readPackageDocument`), so the original runs from src/document.ts, whose
// errors are its sibling src/files.ts class. Name, reason and message must be equal.
// Run: node --import <original>/node_modules/tsx/dist/esm/index.mjs --import ./detail-failure-hook.mjs detail-failure-check.mjs
import { createRequire } from 'node:module'
import { pathToFileURL } from 'node:url'
import { readFileSync } from 'node:fs'
import {realpathSync as factoryRealpath} from 'node:fs';
import {fileURLToPath as factoryFilePath} from 'node:url';
const FACTORY=factoryRealpath(factoryFilePath(import.meta.url).replace(/\/[^/]*$/,'')+'/../../..');  // parent folder of dsh-rust-port and dsh-rust-port-checks
const CALLER = FACTORY+'/dsh-rust-port-checks/original-841f76d/packages/boot/plugin-market/src/index.ts'
const { DetailFailure } = await import(pathToFileURL(createRequire(CALLER).resolve('@deepseek-ai/dsh-plugin-detail')).href)
const SRC = FACTORY+'/dsh-rust-port-checks/original-841f76d/packages/util/plugin-detail/src'
const { detailPath } = await import(SRC + '/document.ts')
const { DetailFailure: SourceDetailFailure } = await import(SRC + '/files.ts')
const port = createRequire(import.meta.url)('./index.cjs')
const decode = v => v && typeof v === 'object' && !Array.isArray(v) && Object.keys(v).length === 1
  ? ('$undefined' in v ? undefined : '$utf16' in v ? String.fromCharCode(...v.$utf16) : v) : v
const outcome = f => { try { f(); return null } catch (e) { return e } }
let checked = 0, failed = 0
for (const line of readFileSync(new URL('./cases.jsonl', import.meta.url), 'utf8').split('\n')) {
  if (!line) continue
  const c = JSON.parse(line)
  if (c.fn !== 'detailPath' || c.error === undefined) continue
  const args = c.args.map(decode)
  const original = outcome(() => detailPath(...args))
  const rust = outcome(() => port.detailPath(...args))
  checked++
  const ok = original instanceof SourceDetailFailure && rust instanceof DetailFailure && !(rust instanceof SourceDetailFailure && SourceDetailFailure !== DetailFailure)
    && rust.name === original.name && rust.reason === original.reason && rust.message === original.message
  if (!ok) { failed++; console.log('MISMATCH', line.slice(0, 160), original?.reason, rust?.reason) }
}
console.log(`${checked - failed}/${checked} detailPath failures: port instanceof the caller's DetailFailure, name, reason and message match`)
if (failed > 0 || checked === 0) process.exitCode = 1
