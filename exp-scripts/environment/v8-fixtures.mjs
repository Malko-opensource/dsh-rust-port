// Records node:v8 serialize() bytes for values the environment protocol carries. Usage: node v8-fixtures.mjs <out>
import { serialize, deserialize } from 'node:v8'
import { writeFileSync } from 'node:fs'
const cases = [
  'undefined', 'null', 'true', 'false', '0', '-0', '1', '-1', '63', '64', '-65', '2147483647', '-2147483648', '2147483648',
  '1.5', 'NaN', 'Infinity', '-Infinity', '9007199254740991',
  '0n', '1n', '-1n', '18446744073709551615n', '18446744073709551616n', '-(2n ** 130n)',
  "''", "'abc'", "'é'", "'ÿ'", "'Ā'", "'한글'", "'😀'", "'a\\ud800b'", "'x'.repeat(200)",
  '({})', '({ a: 1, b: "x" })', '({ 1: "one", b: 2, 0: "zero" })', '({ "4294967295": 1, "4294967294": 2 })',
  '[]', '[1, 2, 3]', '[1.5, 2]', '[1, "a", null, undefined]', '[1, , 3]', 'Object.assign([1, 2], { extra: true })',
  'new Array(5)', '(() => { const a = []; a[3] = "x"; return a })()',
  'new Date(0)', 'new Date(1700000000123)', '/ab+c/gi', '/x/dsuy', '/[\\u{1F600}]/v',
  'new Map([[1, "a"], ["k", { v: 2 }]])', 'new Set([1, "a", null])',
  'new Uint8Array([1, 2, 255])', 'new Uint8Array(0)', 'Buffer.from("hi")', 'new Uint8Array([9, 8, 7, 6]).subarray(1, 3)',
  'new Int8Array([-1])', 'new Uint16Array([1, 65535])', 'new Float64Array([1.5])', 'new BigInt64Array([-1n])', 'new DataView(new ArrayBuffer(2))',
  'new ArrayBuffer(3)',
  '(() => { const u = new Uint8Array([7]); return { a: u, b: u, c: [u] } })()',
  '(() => { const o = { n: 1 }; return [o, o, { o }] })()',
  '(() => { const o = { name: "self" }; o.self = o; return o })()',
  '(() => { const a = []; a.push(a); return a })()',
  '(() => { const m = new Map(); m.set(m, m); return m })()',
  'Object(1)', 'Object("s")', 'Object(true)', 'Object(false)', 'Object(1n)',
  '(() => { const e = new Error("boom"); e.stack = "S"; return e })()',
  '(() => { const e = new TypeError("t", { cause: 5 }); e.stack = "S2"; return e })()',
  '(() => { const e = new RangeError("r"); delete e.stack; return e })()',
  '(() => { const e = new Error(); e.stack = "only"; return e })()',
  '(() => { const e = new SyntaxError("s"); e.stack = "x"; e.code = "E1"; return e })()',
  '({ ab: "Ā" })', '({ "é": 1, "한": "글" })', '[["Ā"], "x", ["가나"]]', '({ a: Object(2), b: new Date(NaN) })',
  '(() => { const s = new Set(); s.add(s); return { s, t: [s] } })()',
  '(() => { const e = new Error("c"); e.stack = "s"; const f = new URIError("u", { cause: e }); f.stack = "t"; return [e, f] })()',
  '(() => { const e = new EvalError("v"); e.stack = "w"; return e })()',
  '(() => { const e = new ReferenceError("f"); e.stack = "g"; return e })()',
  '(() => { const e = new Error("m"); e.stack = 5; return e })()',
  '(() => { const e = new Error("m"); e.stack = "q"; e.cause = undefined; return e })()',
  '(() => { const b = new ArrayBuffer(2); return [b, b] })()',
  '[[[[[[[[[[1]]]]]]]]]]',
  '({ type: "request", id: 1, method: "run", params: { run: 1, hash: "ab", args: [1, { x: undefined }] } })',
  '({ type: "part", id: 9007199254740991, reply: false, size: 9007199254740991, data: new Uint8Array(0) })',
  '({ type: "error", id: 2, error: { name: "Error", message: "m", code: "X" } })',
  '({ "+1": 1, "01": 2, "1": 3, "1.0": 4, "-0": 5, "4294967295": 6, " 2": 7 })',
  '(() => { const b = new ArrayBuffer(3, { maxByteLength: 12 }); new Uint8Array(b).set([1, 2, 3]); return b })()',
  'new ArrayBuffer(0, { maxByteLength: 0 })',
  '(() => { const b = new ArrayBuffer(1, { maxByteLength: 4 }); return { a: b, b } })()',
  '(() => { let a = 1; for (let i = 0; i < 3000; i++) a = [a]; return a })()',
  '(() => { let o = {}; for (let i = 0; i < 3000; i++) o = { o }; return o })()',
]
const out = { node: process.version, cases: [] }
for (const expr of cases) {
  const value = (0, eval)(expr)
  const bytes = serialize(value)
  out.cases.push([expr, bytes.toString('hex')])
}
// Inputs Node refuses to decode, with the message.
out.refused = []
for (const hex of ['', 'ff', 'ff0f', 'ff0f6f', 'ff0f49', 'ff0f5e05', 'ff0f22ff', 'ff0f5a10', 'ff0f41027b', 'ff0f3f', 'ff0f6f7b01', 'ff0f6f22016149027b02', 'ff0e5f', 'ff105f', 'ff0f5f00', 'ff0f5c01', 'ff0f5c0103010203', 'ff0f5c0a0201', 'ff0f6322020061', 'ff0f7e0503010203', 'ff0f7e03', 'ff0f7e030c01', 'ff0f7e000000']) {
  try { const v = deserialize(Buffer.from(hex, 'hex')); out.refused.push([hex, 'ok: ' + String(typeof v)]) } catch (e) { out.refused.push([hex, e.message]) }
}
writeFileSync(process.argv[2], JSON.stringify(out, null, 1) + '\n')
