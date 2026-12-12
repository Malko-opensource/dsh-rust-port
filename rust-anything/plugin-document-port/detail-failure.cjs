// Throws the original's own `DetailFailure` at the port's JS boundary. The Rust port reports a
// failure as `DetailFailure(<reason>): <message as a JSON string>`; `install` wraps the
// generated exports so such a failure is thrown as `new DetailFailure(reason, message)`, with the
// class the pinned caller imports (put on globalThis by detail-failure-hook.mjs, which also runs
// `install`). The generated index.cjs is never edited.
'use strict'

const KEY = Symbol.for('rust-anything.plugin-detail.DetailFailure')
const PORT_FAILURE = /^DetailFailure\((\w[\w-]*)\): ([\s\S]*)$/

function install(exports) {
  const DetailFailure = globalThis[KEY]
  if (typeof DetailFailure !== 'function') throw new Error('detail-failure-hook.mjs did not load DetailFailure')
  if (exports.DetailFailure === DetailFailure) return exports
  for (const [name, f] of Object.entries(exports)) {
    if (typeof f !== 'function' || /^[A-Z]/.test(name)) continue
    exports[name] = { [name](...args) {
      try {
        return f.apply(this, args)
      } catch (e) {
        const m = PORT_FAILURE.exec(typeof e?.message === 'string' ? e.message : '')
        if (m) throw new DetailFailure(m[1], JSON.parse(m[2]))
        throw e
      }
    } }[name]
  }
  exports.DetailFailure = DetailFailure
  return exports
}

module.exports = { install }
