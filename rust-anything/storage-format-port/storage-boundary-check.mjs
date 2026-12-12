// Inputs the recording cannot hold, run on the original (src/format.ts) and the port side by side:
// `toJSON` methods (they must receive the key of their position), object keys with lone
// surrogates (and a `"�"` key next to `"\uD800"`, which must stay distinct both ways),
// objects whose only key is `$entries`, and nesting far deeper than any recursion limit (a deep
// unused field must still parse).
// Run: node --import <original>/node_modules/tsx/dist/esm/index.mjs --import ./storage-error-hook.mjs storage-boundary-check.mjs
import { createRequire } from 'node:module'
import { isDeepStrictEqual } from 'node:util'
import * as original from '/Volumes/Backup/dsh-rust-port-checks/original-841f76d/packages/storage/storage-json/src/format.ts'
const port = createRequire(import.meta.url)('./index.cjs')
const outcome = f => { try { return { ok: f() } } catch (e) { return { error: `${e.name}: ${e.message}`, code: e.code } } }
let total = 0, failed = 0
const check = (label, fn, args) => {
  total++
  const keys = []
  const tag = () => ({ toJSON(key) { keys.push(key); return { seen: key } } })
  // One shared `toJSON` returning a call counter: the stored values show the call order.
  const counted = () => { let n = 0; return { toJSON(key) { keys.push(key); return ++n } } }
  const a = outcome(() => original[fn](...args(tag, counted)))
  const seenA = keys.splice(0)
  const b = outcome(() => port[fn](...args(tag, counted)))
  const seenB = keys.splice(0)
  const same = isDeepStrictEqual(a, b) && isDeepStrictEqual(seenA, seenB)
    && JSON.stringify(a) === JSON.stringify(b) && (a.ok === undefined || typeof a.ok !== 'object' || a.ok === null || isDeepStrictEqual(Object.keys(a.ok), Object.keys(b.ok)))
  if (!same) { failed++; console.log('MISMATCH', label, JSON.stringify(a).slice(0, 300), JSON.stringify(seenA), '\n  port', JSON.stringify(b).slice(0, 300), JSON.stringify(seenB)) }
}
const D = { name: 'u', version: 2, tables: ['t'], hasGlobal: true }
const lone = '\uD800', repl = '�'
// toJSON keys
check('record toJSON', 'serializeRecord', tag => [1, tag()])
check('nested toJSON', 'serializeRecord', tag => [1, { a: tag(), b: [tag(), { c: tag() }] }])
check('global/record toJSON', 'serialize', tag => ['u', { version: 2, global: tag(), tables: new Map([['t', new Map([['k1', tag()], ['k2', { x: tag() }]])]]) }])
const unit = tables => ['u', { version: 2, global: null, tables: new Map(tables) }]
check('counter record order', 'serialize', (_, counted) => { const c = counted(); return unit([['t', new Map([['2', c], ['1', c], ['b', c], ['a', c]])]]) })
check('counter table order', 'serialize', (_, counted) => { const c = counted(); return unit([['b', new Map([['k', c]])], ['10', new Map([['k', c]])], ['2', new Map([['k', c]])]]) })
check('counter __proto__ table', 'serialize', (_, counted) => { const c = counted(); return unit([['t', new Map([['k', c]])], ['__proto__', new Map([['k', c]])], ['u', new Map([['k', c]])]]) })
check('counter shared table map', 'serialize', (_, counted) => { const c = counted(); const m = new Map([['k', c]]); return unit([['b', m], ['a', m]]) })
check('counter non-index keys', 'serialize', (_, counted) => { const c = counted(); return unit([['t', new Map([['01', c], ['4294967295', c], ['4294967294', c], ['-1', c], ['0', c]])]]) })
check('date', 'serializeRecord', () => [1, { d: new Date(0), bad: new Date(NaN) }])
check('toJSON then bigint', 'serialize', tag => ['u', { version: 2, global: 5n, tables: new Map([['t', new Map([['k', tag()]])]]) }])
check('bigint after toJSON', 'serialize', tag => ['u', { version: 2, global: tag(), tables: new Map([['t', new Map([['k', 5n]])]]) }])
check('function members', 'serializeRecord', () => [1, { f() {}, a: [() => 1], s: Symbol('x') }])
check('function record', 'serializeRecord', () => [1, () => 1])
// keys with lone surrogates
check('lone key record', 'serializeRecord', () => [1, { [lone]: 1, [repl]: 2, ['a' + '\uDC00']: { [lone]: 3 } }])
check('lone key global', 'serialize', () => ['u', { version: 2, global: { [lone]: 1, [repl]: 2 }, tables: new Map([['t', new Map([[lone, { [lone]: 1 }], [repl, 2]])]]) }])
check('$entries key', 'serializeRecord', () => [1, { $entries: [[1, 2]] }])
check('parse lone keys', 'parse', () => ['{"unit":{"name":"u","version":2},"global":{"\\ud800":1,"\\ufffd":2},"tables":{"t":{"\\ud800":{"\\udc00x":1},"\\ufffd":2}}}', D])
check('parseRecord lone keys', 'parseRecord', () => ['{"version":1,"record":{"\\ud800":1,"\\ufffd":2,"$entries":3}}', [1]])
check('parseRecord $entries only', 'parseRecord', () => ['{"version":1,"record":{"$entries":[[1,2]]}}', [1]])
check('parse __proto__ key', 'parseRecord', () => ['{"version":1,"record":{"__proto__":{"a":1},"b":2}}', [1]])
// depth
const deep = n => '['.repeat(n) + ']'.repeat(n)
for (const n of [10000, 200000]) {
  check(`deep unused ${n}`, 'parse', () => [`{"unit":{"name":"u","version":2},"tables":{},"junk":${deep(n)}}`, D])
  check(`deep unused record ${n}`, 'parseRecord', () => [`{"version":1,"record":5,"junk":${deep(n)}}`, [1]])
  check(`deep broken ${n}`, 'parse', () => [`{"unit":{"name":"u","version":2},"tables":{},"junk":${'['.repeat(n)}}`, D])
}
console.log(`${total - failed}/${total} boundary cases match`)
if (failed > 0) process.exitCode = 1
