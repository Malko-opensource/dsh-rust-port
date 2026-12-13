// Host-side Node services of the PTC port (not model code): the original's
// host process calls node:module stripTypeScriptTypes (execution.ts
// stripTypeScript, quietRuntimeCall) and compiles workflow bodies with
// new vm.Script (workflow-ptc assertBodyParses). The Rust host asks this
// one long-lived child for both over newline-delimited JSON on stdio.
import { stripTypeScriptTypes } from 'node:module'
import * as vm from 'node:vm'
import { createInterface } from 'node:readline'

const RUNTIME_WARNINGS = new Set([
  'vm.USE_MAIN_CONTEXT_DEFAULT_LOADER is an experimental feature and might change at any time',
  'stripTypeScriptTypes is an experimental feature and might change at any time',
])
const emitWarning = process.emitWarning
process.emitWarning = function (warning, ...rest) {
  const message = typeof warning === 'string' ? warning : warning instanceof Error ? warning.message : undefined
  if (message !== undefined && RUNTIME_WARNINGS.has(message)) return
  Reflect.apply(emitWarning, this, [warning, ...rest])
}
const messageOf = error => error instanceof Error ? error.message : String(error)

for await (const line of createInterface({ input: process.stdin, crlfDelay: Infinity })) {
  let request
  try { request = JSON.parse(line) } catch { continue }
  const { id, op } = request
  let reply
  try {
    if (op === 'strip') reply = { id, ok: stripTypeScriptTypes(request.source) }
    else if (op === 'parse') {
      void new vm.Script(request.source, { filename: request.filename, lineOffset: -1 })
      reply = { id, ok: null }
    } else reply = { id, error: `unknown operation ${String(op)}` }
  } catch (error) {
    reply = { id, error: op === 'parse' ? String(error) : messageOf(error) }
  }
  process.stdout.write(`${JSON.stringify(reply)}\n`)
}
