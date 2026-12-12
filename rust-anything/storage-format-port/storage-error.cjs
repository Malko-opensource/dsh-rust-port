// The JS side of the storage-format port's boundary, kept out of the generated index.cjs.
// - Errors: the port reports `StorageError(<code>): {"message", "cause"}`; it is thrown as
//   `new StorageError(code, message, { cause: new SyntaxError(...) })` with the class the pinned
//   tree's consumers import (put on globalThis by storage-error-hook.mjs).
// - `toJSON`: JSON.stringify calls `value.toJSON(key)` with the key of the value's position
//   ("global", "record", a record's own key, an array index). The bridge cannot carry methods, so
//   the arguments are resolved here exactly as JSON.stringify would, in document order, stopping
//   at the first bigint (where the port's stringify throws), before they cross.
// - Keys: an object key with a lone surrogate (or an object whose only key is `$entries`) crosses
//   as `{"$entries": [[key, value], ...]}` in both directions, so no key is merged or replaced.
'use strict'

const KEY = Symbol.for('rust-anything.storage.StorageError')
const PORT_FAILURE = /^StorageError\(([a-z-]+)\): ([\s\S]*)$/

const isPlain = v => v !== null && typeof v === 'object' && !Array.isArray(v) && (Object.getPrototypeOf(v) === Object.prototype || Object.getPrototypeOf(v) === null)
const needsEntries = keys => keys.some(k => !k.isWellFormed()) || (keys.length === 1 && keys[0] === '$entries')

/**
 * Copy a value tree bottom-up with a heap stack (no recursion, so a deep record crosses):
 * `open(v)` returns `[children, finish]` for a container, or undefined for a leaf.
 */
function walkTree(root, open) {
  const done = []
  const stack = [{ value: root, state: undefined }]
  while (stack.length > 0) {
    const top = stack[stack.length - 1]
    if (top.state === undefined) {
      const opened = open(top.value)
      if (opened === undefined) { stack.pop(); done.push(top.value); continue }
      top.state = { children: opened[0], finish: opened[1], at: 0, out: [] }
    }
    const state = top.state
    if (state.at > 0) state.out.push(done.pop())
    if (state.at < state.children.length) {
      stack.push({ value: state.children[state.at++], state: undefined })
      continue
    }
    stack.pop()
    done.push(state.finish(state.out))
  }
  return done.pop()
}

const ownObject = pairs => {
  const out = {}
  for (const [k, x] of pairs) Object.defineProperty(out, k, { value: x, enumerable: true, writable: true, configurable: true })
  return out
}

/** Arguments with lone-surrogate keys in the `$entries` form (Maps and arrays walked). */
function encodeKeys(root) {
  return walkTree(root, v => {
    if (Array.isArray(v)) return [v, out => out]
    if (v instanceof Map) { const ks = [...v.keys()]; return [[...v.values()], out => new Map(ks.map((k, i) => [k, out[i]]))] }
    if (!isPlain(v)) return undefined
    const keys = Object.keys(v)
    if (needsEntries(keys)) return [keys.map(k => v[k]), out => ({ $entries: keys.map((k, i) => [k, out[i]]) })]
    return [keys.map(k => v[k]), out => ownObject(keys.map((k, i) => [k, out[i]]))]
  })
}

/** Results: `$entries` forms back to objects (own properties, `__proto__` included). */
function decodeKeys(root) {
  return walkTree(root, v => {
    if (Array.isArray(v)) return [v, out => out]
    if (v instanceof Map) { const ks = [...v.keys()]; return [[...v.values()], out => new Map(ks.map((k, i) => [k, out[i]]))] }
    if (!isPlain(v)) return undefined
    const keys = Object.keys(v)
    const pairs = keys.length === 1 && keys[0] === '$entries' && Array.isArray(v.$entries) ? v.$entries : keys.map(k => [k, v[k]])
    return [pairs.map(p => p[1]), out => ownObject(pairs.map((p, i) => [p[0], out[i]]))]
  })
}

/** What JSON.stringify serializes at a position with key `key`, `toJSON` applied there. */
function resolve(value, key, run, inArray) {
  // Past the first bigint JSON.stringify never looks: hand the port a placeholder, not a value
  // whose `toJSON` the bridge would call.
  if (run.stopped) return null
  if ((value !== null && typeof value === 'object') || typeof value === 'bigint') {
    if (typeof value.toJSON === 'function') value = value.toJSON(key)
  }
  if (typeof value === 'bigint') { run.stopped = true; return value }
  if (typeof value === 'function' || typeof value === 'symbol') return inArray ? null : undefined
  if (value === null || typeof value !== 'object') return value
  if (value instanceof Number || value instanceof String || value instanceof Boolean) return value.valueOf()
  if (Array.isArray(value)) return value.map((x, i) => resolve(x, String(i), run, true))
  const out = {}
  for (const k of Object.keys(value)) {
    const x = resolve(value[k], k, run, false)
    if (x === undefined) continue
    Object.defineProperty(out, k, { value: x, enumerable: true, writable: true, configurable: true })
  }
  return out
}

/** Own property order of an ordinary object: array-index keys ascending, then the rest as inserted. */
function propertyOrder(keys) {
  const isIndex = k => { const n = Number(k) >>> 0; return String(n) === k && n !== 2 ** 32 - 1 }
  const unique = [...new Set(keys)]
  return [...unique.filter(isIndex).sort((a, b) => Number(a) - Number(b)), ...unique.filter(k => !isIndex(k))]
}

const prepare = {
  // `serialize` builds `{unit: {name, version}, global, tables}` first (each table through
  // `Object.fromEntries`; a table named `__proto__` is assigned as the prototype and never
  // written), then JSON.stringify walks it in property order. Values are resolved in that order;
  // a record value that a later duplicate key replaces is never reached.
  serialize(name, state) {
    if (state === null || typeof state !== 'object' || !(state.tables instanceof Map)) return [name, state]
    const run = { stopped: false }
    const unitName = resolve(name, 'name', run, false)
    const version = resolve(state.version, 'version', run, false)
    const global = resolve(state.global, 'global', run, false)
    const lastTables = new Map()
    for (const [t, records] of state.tables) lastTables.set(String(t), records)
    const resolved = new Map()
    for (const table of propertyOrder([...lastTables.keys()])) {
      const records = lastTables.get(table)
      if (table === '__proto__' || !(records instanceof Map)) continue
      const lastRecords = new Map()
      for (const [k, v] of records) lastRecords.set(String(k), v)
      const values = new Map()
      for (const key of propertyOrder([...lastRecords.keys()])) values.set(key, resolve(lastRecords.get(key), key, run, false))
      resolved.set(table, values)
    }
    // Unreached positions (a replaced table, the `__proto__` table) cross as null placeholders.
    const tables = new Map([...state.tables].map(([t, records]) => {
      if (!(records instanceof Map)) return [t, records]
      const values = lastTables.get(String(t)) === records ? resolved.get(String(t)) : undefined
      return [t, new Map([...records].map(([k]) => [k, values === undefined ? null : values.get(String(k))]))]
    }))
    return [unitName, { ...state, version, global, tables }]
  },
  serializeRecord(version, value) {
    const run = { stopped: false }
    return [resolve(version, 'version', run, false), resolve(value, 'record', run, false)]
  },
}

function install(exports) {
  const StorageError = globalThis[KEY]
  if (typeof StorageError !== 'function') throw new Error('storage-error-hook.mjs did not load StorageError')
  if (exports.StorageError === StorageError) return exports
  for (const [name, f] of Object.entries(exports)) {
    if (typeof f !== 'function' || /^[A-Z]/.test(name)) continue
    exports[name] = { [name](...args) {
      if (prepare[name]) args = prepare[name](...args)
      try {
        return decodeKeys(f.apply(this, args.map(encodeKeys)))
      } catch (e) {
        const m = PORT_FAILURE.exec(typeof e?.message === 'string' ? e.message : '')
        if (!m) throw e
        const { message, cause } = JSON.parse(m[2])
        const options = cause === null ? undefined : { cause: new SyntaxError(cause.replace(/^SyntaxError: /, '')) }
        throw new StorageError(m[1], message, options)
      }
    } }[name]
  }
  exports.StorageError = StorageError
  return exports
}

module.exports = { install }
