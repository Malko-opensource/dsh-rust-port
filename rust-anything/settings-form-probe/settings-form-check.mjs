// Verifies the product's runtime/src/settings_form.rs (redact, volatile_form, is_volatile_path,
// project_form; run through the ported-runtime library by target/release/settings-form-probe)
// against the pinned original packages/settings/settings/src/{redact,schema}.ts.
// Schemas are built with the original's schemastery API, recorded as `schema.toJSON()` (the ref
// graph), rebuilt live with `new z(json)` for the original, and passed to Rust as the nested
// structural JSON (`type`, `meta`, `dict`, `inner`, `list`, `sKey`) its callers pass. Values are
// JSON data (what the Rust functions take): no `undefined` properties, functions or class instances.
// Run: node --import <original>/node_modules/tsx/dist/esm/index.mjs settings-form-check.mjs
import { createRequire } from 'node:module'
import { spawnSync } from 'node:child_process'
import { isDeepStrictEqual } from 'node:util'
import {realpathSync as factoryRealpath} from 'node:fs';
import {fileURLToPath as factoryFilePath} from 'node:url';
const FACTORY=factoryRealpath(factoryFilePath(import.meta.url).replace(/\/[^/]*$/,'')+'/../../..');  // parent folder of dsh-rust-port and dsh-rust-port-checks
const ORIGINAL = FACTORY+'/dsh-rust-port-checks/original-841f76d/packages/settings/settings'
const req = createRequire(ORIGINAL + '/src/schema.ts')
const zmod = req('@deepseek-ai/schemastery'); const Z = zmod.default ?? zmod
const { redactSecrets } = await import(ORIGINAL + '/src/redact.ts')
const { volatileForm, isVolatilePath, projectForm } = await import(ORIGINAL + '/src/schema.ts')
const { SettingsForms } = await import(ORIGINAL + '/src/index.ts')

const nested = json => {
  const expand = id => {
    const node = json.refs[id]
    const out = {}
    for (const [k, v] of Object.entries(node)) {
      if (k === 'dict') out.dict = Object.fromEntries(Object.entries(v).map(([key, ref]) => [key, expand(ref)]))
      else if (k === 'inner' || k === 'sKey') out[k] = expand(v)
      else if (k === 'list') out.list = v.map(expand)
      else out[k] = v
    }
    return out
  }
  return expand(json.uid)
}
const vol = s => { s.meta.volatile = true; return s }
const secret = () => Z.string().role('secret')
const schemas = {
  flat: Z.object({ token: secret(), name: Z.string() }),
  nested: Z.object({ a: Z.object({ key: secret(), x: Z.number() }), list: Z.array(secret()), dict: Z.dict(Z.object({ pw: secret(), label: Z.string() })) }),
  union: Z.union([Z.object({ token: secret() }), Z.object({ list: Z.array(secret()), accounts: Z.dict(Z.object({ key: secret() })) })]),
  intersect: Z.intersect([Z.object({ a: secret() }), Z.object({ b: secret(), c: Z.string() })]),
  transform: Z.transform(Z.object({ t: secret() }), v => v),
  rootSecret: secret(),
  arrayObj: Z.array(Z.object({ k: secret(), v: Z.string() })),
  volRoot: vol(Z.object({ a: Z.string().default('x'), s: secret().default('hidden'), o: Z.object({ p: secret() }).default({ p: 'q', r: 1 }) })),
  volNested: Z.object({ live: vol(Z.object({ x: Z.number().default(1), s: secret().required() })), dead: Z.string(), deep: Z.object({ inner: vol(Z.array(Z.object({ k: secret() })).default([{ k: 'a', j: 1 }])) }) }),
  volNone: Z.object({ a: Z.string(), b: Z.object({ c: Z.number() }) }),
  volUnion: Z.object({ u: vol(Z.union([Z.object({ t: secret() }), Z.string()]).default({ t: 'z', keep: 2 })) }),
  protoKeys: Z.object({ constructor: secret(), toString: Z.string(), ['__proto__']: Z.object({ s: secret() }), length: Z.number(), 0: Z.string(), 10: secret(), 2: Z.string() }),
  dictPlain: Z.dict(secret()),
  arrayPlain: Z.array(Z.number()),
  leaf: Z.string(),
  // Inherited `Object.prototype` members read through union/intersect/transform wrappers.
  wrappedProto: Z.object({ constructor: Z.union([secret()]), valueOf: Z.transform(secret(), v => v), toString: Z.intersect([secret(), Z.string()]),
    hasOwnProperty: Z.union([Z.object({ k: secret() }), Z.string()]), ['__proto__']: Z.union([Z.object({ s: secret(), ['__proto__']: Z.object({ t: secret() }) })]) }),
  // Repeated `__proto__` reads: Object.prototype, then its null prototype (Array.prototype, then Object.prototype).
  protoChain: Z.object({ ['__proto__']: Z.object({ ['__proto__']: Z.object({ x: Z.string(), s: secret() }), length: Z.number(), s: secret() }) }),
  protoChainLeaf: Z.object({ ['__proto__']: Z.object({ ['__proto__']: Z.any(), length: Z.any() }) }),
  protoChain3: Z.object({ ['__proto__']: Z.object({ ['__proto__']: Z.object({ ['__proto__']: Z.any() }) }) }),
  volDict: Z.object({ options: vol(Z.dict(Z.any())), live: vol(Z.object({ ['__proto__']: Z.object({ a: Z.any() }), constructor: Z.any(), n: Z.number() })) }),
}
const values = [undefined, null, 0, 'str', [], {}, [1, 2], { token: 't', name: 'n', extra: 1 }, { token: null }, 
  { a: { key: 'k', x: 1, y: 2 }, list: ['a', 'b'], dict: { d1: { pw: 'p', label: 'l', z: 0 }, d2: 5 } }, { list: 'notarray', dict: [] },
  { accounts: { a: { key: 7, label: 'yes' } }, list: [1, 2], kept: 0, token: 'x' }, { a: 1, b: 2, c: 3 }, { t: 's', u: 1 }, 'secretvalue',
  [{ k: 'a', v: 'b' }, { v: 'c' }, null, 3], { live: { x: 2, s: 'q', y: 3 }, dead: 'd', deep: { inner: [{ k: 1, j: 2 }] } },
  JSON.parse('{"constructor":"c","toString":"t","__proto__":{"s":1,"t":2},"length":4,"0":"z","10":"y","2":"w","b":1,"1":"v"}'),
  { __jsExpr: 'a + b' }, { __jsExpr: 1 }, { __jsExpr: 'x', other: 1 }, [{ __jsExpr: 'e' }], ['a', 'b', 'c'], { u: { t: 'z', keep: 2 } }, { u: 'plain' }]
const paths = [[], ['a'], ['live'], ['live', 'x'], ['dead'], ['deep', 'inner'], ['deep', 'inner', '0', 'k'], ['deep'], ['constructor'], ['toString'], ['__proto__'], ['u'], ['u', 't'], ['missing', 'x'], ['s']]

const cases = []
for (const [name, built] of Object.entries(schemas)) {
  const json = built.toJSON()
  const structural = nested(json)
  for (const value of values) {
    cases.push({ name, fn: 'redact', json, structural, value })
    cases.push({ name, fn: 'projectForm', json, structural, value })
  }
  cases.push({ name, fn: 'volatileForm', json, structural })
  for (const path of paths) cases.push({ name, fn: 'isVolatilePath', json, structural, path })
}
// The form-edit entry points (`update`, `replace`, `mutate`) against `edit`: the pinned methods run
// on a stand-in host whose config editor hands over `raw` and `inherited` and keeps the result.
const layers = [[{}, {}], [{ options: { a: 1, b: { c: 2 } }, live: { n: 1 } }, { options: {}, live: {} }],
  [JSON.parse('{"options":{"__proto__":{"x":1},"a":1}}'), JSON.parse('{"options":{"__proto__":{"y":2}}}')],
  [{ a: 'r', s: 'sec', o: { p: 'pp' }, live: { x: 4, s: 'q' }, dead: 'd', deep: { inner: [{ k: 'a' }, { k: 'b' }] }, u: { t: 'z' } }, { a: 'base', o: { p: 'bp' }, live: { x: 9 }, u: { t: 'y', keep: 1 } }]]
const set = (path, value) => ({ op: 'set', path, value })
const unset = path => ({ op: 'unset', path })
const edits = [
  ['mutate', [unset(['options', '__proto__'])]], ['mutate', [unset(['options', 'constructor'])]], ['mutate', [unset(['options', 'a'])]],
  ['mutate', [set(['options', 'x'], 1), unset(['options', 'x'])]], ['mutate', [set(['options', '__proto__'], { z: 1 })]],
  ['mutate', [unset(['live', '__proto__'])]], ['mutate', [unset(['live', '__proto__', 'a'])]], ['mutate', [unset(['live', 'constructor'])]], ['mutate', [set(['live', 'n'], 2)]],
  ['mutate', [set(['a'], 'y')]], ['mutate', [unset(['s'])]], ['mutate', [unset(['o', 'p'])]], ['mutate', [set(['live', 'x'], 5)]], ['mutate', [set(['dead'], 'z')]],
  ['mutate', [unset(['deep', 'inner', '0'])]], ['mutate', [set(['deep', 'inner', '5', 'k'], 1)]], ['mutate', [unset(['u', 't'])]], ['mutate', [unset([])]],
  ['update', { options: { q: 1 } }], ['update', JSON.parse('{"options":{"__proto__":{"q":1}}}')], ['update', { live: { n: 3 } }], ['update', { dead: 1 }], ['update', { a: 'n', live: { x: 3 } }],
  ['replace', { options: { q: 1 } }], ['replace', { live: { constructor: 1 } }], ['replace', { a: 'n' }], ['replace', {}],
]
const editSchemas = ['volDict', 'volRoot', 'volNested', 'volUnion', 'volNone']
for (const name of editSchemas) {
  const json = schemas[name].toJSON()
  const structural = nested(json)
  for (const [raw, inherited] of layers) for (const [op, input] of edits) cases.push({ name, fn: 'edit', json, structural, raw, inherited, op, input })
}
const viaHost = async (live, c) => {
  let written
  const host = {
    ownerContext: { configEditor: { entries: () => [{ options: { id: 'p' } }], edit: async (entry, change) => { written = change(structuredClone(c.raw), structuredClone(c.inherited)) } } },
    schema: () => live, describe: () => [{ ns: 'p', revision: 0 }], write: SettingsForms.prototype.write,
  }
  await SettingsForms.prototype[c.op].call(host, 'p', c.input)
  return written
}

const input = cases.map(c => JSON.stringify({ fn: c.fn, schema: c.structural, ...(c.value === undefined ? {} : { value: c.value }), ...(c.path ? { path: c.path } : {}),
  ...(c.fn === 'edit' ? { raw: c.raw, inherited: c.inherited, op: c.op, input: c.input } : {}) })).join('\n') + '\n'
const probe = spawnSync(new URL('./target/release/settings-form-probe', import.meta.url).pathname, { input, maxBuffer: 1 << 28 })
const replies = probe.stdout.toString().trim().split('\n').map(line => JSON.parse(line))
const outcome = f => { try { return { ok: f() } } catch (e) { return { error: `${e.name}: ${e.message}` } } }
// JSON view: what crosses the boundary (functions and undefined dropped, index keys first).
const view = v => v === undefined ? { undefined: true } : JSON.parse(JSON.stringify(v))
let failed = 0
const counts = {}
const outcomeAsync = async f => { try { return { ok: await f() } } catch (e) { return { error: `${e.name}: ${e.message}` } } }
let outside = 0
for (const [i, c] of cases.entries()) {
  const live = new Z(c.json)
  let expected
  if (c.fn === 'edit') {
    expected = await outcomeAsync(async () => view(await viaHost(live, c)))
    // Rust errors carry the message; the original's are `Error`/`TypeError` with that message.
    if (expected.error) expected = { error: expected.error.replace(/^(Type)?Error: /, '') }
  } else if (c.fn === 'redact') expected = outcome(() => view(redactSecrets(live, c.value)))
  else if (c.fn === 'projectForm') expected = outcome(() => view(projectForm(live, c.value)))
  else if (c.fn === 'isVolatilePath') expected = outcome(() => isVolatilePath(live, c.path))
  else expected = outcome(() => { const r = volatileForm(live); return r === undefined ? undefined : nested(r.toJSON()) })
  let got = replies[i]
  if (c.fn === 'volatileForm' && got.undefined) got = { ok: undefined }
  if (got.outsideSignature) { outside++; continue } // `project_form` takes a `&Value`: `undefined` is not an input
  const ok = isDeepStrictEqual(expected, got) && (c.fn === 'isVolatilePath' || c.fn === 'volatileForm' || JSON.stringify(expected) === JSON.stringify(got))
  counts[c.fn] ??= [0, 0]; counts[c.fn][1]++
  if (ok) counts[c.fn][0]++
  else { failed++; if (failed <= 400) console.log('MISMATCH', c.fn, c.name, JSON.stringify(c.value ?? c.path ?? [c.raw, c.inherited, c.op, c.input]), '\n  original', JSON.stringify(expected), '\n  rust    ', JSON.stringify(got)) }
}
for (const [fn, [ok, n]] of Object.entries(counts)) console.log(`${fn}: ${ok}/${n}`)
console.log(`${cases.length - outside - failed}/${cases.length - outside} match; ${outside} projectForm(undefined) cases outside the Rust signature, not compared`)
if (failed > 0) process.exitCode = 1
