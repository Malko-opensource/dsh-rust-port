// Host for local JavaScript plugins named by path in a profile patch.
// The Rust runtime owns every service; this host only loads the plugin
// module, records its event handlers, and forwards service calls.
// Protocol: one JSON object per line on stdin (from Rust) and stdout (to Rust).
import { createInterface } from 'node:readline'
import { pathToFileURL } from 'node:url'

const handlers = new Map()
const pending = new Map()
let nextCall = 0
let messages = []

function send(frame) {
  process.stdout.write(`${JSON.stringify(frame)}\n`)
}

function call(service, method, args) {
  const id = ++nextCall
  send({ type: 'call', id, service, method, args })
  return new Promise((resolve, reject) => pending.set(id, { resolve, reject }))
}

function agentOf(snapshot) {
  messages = snapshot.messages
  return {
    id: snapshot.id,
    toJSON: () => ({ id: snapshot.id }),
    session: {
      id: snapshot.id,
      header: snapshot.header,
      deriveMessages: () => structuredClone(messages),
    },
  }
}

function serviceProxy(service) {
  return new Proxy({}, {
    get: (_target, method) => typeof method === 'string'
      ? (...args) => call(service, method, args.filter(arg => !(arg instanceof AbortSignal)))
      : undefined,
  })
}

const ctx = new Proxy({
  on(event, handler) {
    const list = handlers.get(event) ?? []
    list.push(handler)
    handlers.set(event, list)
    return () => list.splice(list.indexOf(handler), 1)
  },
  effect(factory) {
    const dispose = factory()
    return () => (typeof dispose === 'function' ? dispose() : undefined)
  },
  logger: { info() {}, debug() {}, warn: (...args) => process.stderr.write(`${args.join(' ')}\n`), error: (...args) => process.stderr.write(`${args.join(' ')}\n`) },
}, {
  get: (target, key) => key in target ? target[key] : typeof key === 'string' ? serviceProxy(key) : undefined,
})

async function load(frame) {
  const plugin = await import(pathToFileURL(frame.path).href)
  const apply = plugin.apply ?? plugin.default?.apply ?? plugin.default
  if (typeof apply !== 'function') throw new Error(`${frame.path}: no apply() export`)
  await apply(ctx, frame.config ?? {})
  return { name: plugin.name ?? frame.path, events: [...handlers.keys()] }
}

async function hook(frame) {
  const agent = agentOf(frame.agent)
  const signal = new AbortController().signal
  for (const handler of handlers.get(frame.event) ?? []) {
    await handler({ ...frame.payload, agent, signal })
  }
}

const lines = createInterface({ input: process.stdin })
lines.on('line', (line) => {
  const frame = JSON.parse(line)
  if (frame.type === 'reply') {
    const waiter = pending.get(frame.id)
    pending.delete(frame.id)
    if (frame.messages !== undefined) messages = frame.messages
    if (frame.error !== undefined) waiter?.reject(new Error(frame.error))
    else waiter?.resolve(frame.result)
    return
  }
  const run = frame.type === 'load' ? load(frame) : hook(frame)
  run.then(
    result => send({ type: 'done', id: frame.id, result: result ?? null }),
    error => send({ type: 'done', id: frame.id, error: error instanceof Error ? error.message : String(error) }),
  )
})
lines.on('close', () => process.exit(0))
