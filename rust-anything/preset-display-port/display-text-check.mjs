// Compares the product's presetDisplayText (through src/probe.rs) with the pinned original. The
// lookup `t` records `[typeof key, String(key)]` for each call and returns `t#<call number>`, so
// an `undefined` key and the string "undefined" stay distinct. Rows have the shapes the callers in
// packages/client/ui-agent-preset pass: roster rows with id, optional name/description (absent or
// explicitly undefined) and extra roster fields.
import { createRequire } from 'node:module'
import { isDeepStrictEqual } from 'node:util'
import { presetDisplayText } from '/Volumes/Backup/dsh-rust-port-checks/original-841f76d/packages/preset/agent-preset-registry/src/display.ts'
const native = createRequire(import.meta.url)('./display_rs.node')
// The bridge's JSON form: a string with a lone surrogate crosses as {"$utf16": [code units]}.
const wire = v => typeof v === 'string' && !v.isWellFormed() ? { $utf16: Array.from({ length: v.length }, (_, i) => v.charCodeAt(i)) } : v
const unwire = v => v && typeof v === 'object' && Array.isArray(v.$utf16) ? String.fromCharCode(...v.$utf16) : v
const ids = ['standard', 'ptc', 'minimal', 'cordis', 'constructor', '__proto__', 'toString', 'toLocaleString', 'valueOf',
  'hasOwnProperty', 'isPrototypeOf', 'propertyIsEnumerable', '__defineGetter__', '__defineSetter__', '__lookupGetter__',
  '__lookupSetter__', 'Standard', 'custom', '', 'prototype', 'name', 'length', 'undefined', '😀', 'hasOwn', 'my-preset.v2', 'a\uD800', '\uDC00']
const extras = [{}, { order: 3, plugins: [{ name: 'x' }] }, { source: 'user', path: '/p/preset.yaml', active: true }]
let total = 0, failed = 0
for (const id of ids) for (const name of [undefined, 'Mine', '', 'undefined', null, 'x\uD800']) for (const description of [undefined, 'Desc', '', null, '\uDC00d'])
  for (const extra of extras) for (const explicit of [false, true]) {
    if (name === null && description === null) continue
    const preset = { id, ...extra }
    if (explicit || name !== undefined) preset.name = name
    if (explicit || description !== undefined) preset.description = description
    if (name === null) delete preset.name // name is string | undefined: null only in description rows below
    const calls = []
    const t = key => { calls.push([typeof key, String(key)]); return `t#${calls.length}` }
    const expected = { result: { ...presetDisplayText(preset, t) }, calls }
    if (description === null) continue // not a declared shape; JSON would carry it but the type is string | undefined
    const wired = Object.fromEntries(Object.entries(preset).map(([k, v]) => [k, wire(v)]))
    const raw = JSON.parse(native.presetDisplayTextProbe(JSON.stringify(wired)))
    const got = { result: Object.fromEntries(Object.entries(raw.result).map(([k, v]) => [k, unwire(v)])), calls: raw.calls }
    total++
    if (!isDeepStrictEqual(expected, got)) { failed++; console.log('MISMATCH', JSON.stringify(preset), JSON.stringify(expected), JSON.stringify(got)) }
  }
console.log(`${total - failed}/${total} presetDisplayText probes match (result and every t call)`)
if (failed > 0 || total === 0) process.exitCode = 1
