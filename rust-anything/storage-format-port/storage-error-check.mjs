// The StorageError contract of `parse`, which the recording keeps only as name + message: for
// every recorded parse case that throws, the original's error and the port's must both be
// `instanceof` their StorageError (the original's from @deepseek-ai/dsh-storage, the port's as
// exported by storage-error.cjs) with the same name, code and message, or both be the same
// built-in error. On 'file is not valid JSON' both must carry a `SyntaxError` `cause` with the
// same message (format.ts:52). `StorageError` is the class format.ts itself imports
// (@deepseek-ai/dsh-storage through its package entry), the one its consumers check.
// Run: node --import <original>/node_modules/tsx/dist/esm/index.mjs --import ./storage-error-hook.mjs storage-error-check.mjs
import { createRequire } from 'node:module'
import { readFileSync } from 'node:fs'
import { parse } from '/Volumes/Backup/dsh-rust-port-checks/original-841f76d/packages/storage/storage-json/src/format.ts'
const port = createRequire(import.meta.url)('./index.cjs')
// The StorageError format.ts itself imports (its package specifier, resolved from format.ts).
const { StorageError } = await import('@deepseek-ai/dsh-storage', { with: {} }).catch(() => import(
  createRequire('/Volumes/Backup/dsh-rust-port-checks/original-841f76d/packages/storage/storage-json/src/format.ts').resolve('@deepseek-ai/dsh-storage')))
const decode = v => Array.isArray(v) ? v.map(decode)
  : v && typeof v === 'object'
    ? Object.keys(v).length === 1 && '$undefined' in v ? undefined
      : Object.keys(v).length === 1 && '$utf16' in v ? String.fromCharCode(...v.$utf16)
        : Object.keys(v).length === 1 && '$num' in v ? Number(v.$num)
          : Object.fromEntries(Object.entries(v).map(([k, x]) => [k, decode(x)]))
    : v
const outcome = f => { try { f(); return null } catch (e) { return e } }
let checked = 0, storage = 0, failed = 0, causes = 0
for (const line of readFileSync(new URL('./cases.jsonl', import.meta.url), 'utf8').split('\n')) {
  if (!line) continue
  const c = JSON.parse(line)
  if (c.fn !== 'parse' || c.error === undefined) continue
  const args = c.args.map(decode)
  const original = outcome(() => parse(...args))
  const rust = outcome(() => port.parse(...args))
  checked++
  let ok
  if (original instanceof StorageError) {
    storage++
    ok = rust instanceof StorageError && port.StorageError === StorageError && rust instanceof Error
      && rust.name === original.name && rust.code === original.code && rust.message === original.message
      && (original.cause === undefined
        ? rust.cause === undefined
        : original.cause instanceof SyntaxError && rust.cause instanceof SyntaxError && rust.cause.message === original.cause.message)
    if (original.cause !== undefined) causes++
  } else {
    ok = original !== null && rust !== null && original.constructor === rust.constructor && original.message === rust.message
  }
  if (!ok) { failed++; console.log('MISMATCH', line.slice(0, 160), original?.code, rust?.code, rust?.message, String(original?.cause), String(rust?.cause)) }
}
console.log(`${checked - failed}/${checked} parse failures match (${storage} StorageError: both instanceof the pinned StorageError, name, code, message; ${causes} with a SyntaxError cause compared)`)
if (failed > 0 || checked === 0) process.exitCode = 1
