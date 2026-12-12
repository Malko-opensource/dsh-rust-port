// Host for local JavaScript plugins named by path in a profile patch.
// The Rust runtime owns every service; this host imports plugin modules,
// applies each with its own context proxy, records its event handlers, and
// forwards service calls. Protocol: one JSON object per line on stdin (from
// Rust) and on the saved stdout writer (to Rust). Plugin output written to
// stdout or the console goes to stderr, so it cannot corrupt the channel.
import { AsyncLocalStorage } from 'node:async_hooks'
import { createInterface } from 'node:readline'
import { pathToFileURL } from 'node:url'

const channel = process.stdout.write.bind(process.stdout)
process.stdout.write = (chunk, ...rest) => process.stderr.write(chunk, ...rest)
for (const level of ['log', 'info', 'debug', 'warn', 'error']) {
  console[level] = (...args) => process.stderr.write(`${args.map(String).join(' ')}\n`)
}

const plugins = new Map()
const pending = new Map()
const invocation = new AsyncLocalStorage()
let nextCall = 0

function send(frame) {
  channel(`${JSON.stringify(frame)}\n`)
}

function call(plugin, service, method, args) {
  const id = ++nextCall
  const current = invocation.getStore()
  send({ type: 'call', id, plugin, invocation: current?.id ?? null, service, method, args })
  return new Promise((resolve, reject) => pending.set(id, { resolve, reject, current }))
}

function agentOf(snapshot, current) {
  current.messages = snapshot.messages
  return {
    id: snapshot.id,
    toJSON: () => ({ id: snapshot.id }),
    session: {
      id: snapshot.id,
      header: snapshot.header,
      deriveMessages: () => structuredClone(current.messages),
    },
  }
}

function contextFor(index) {
  const handlers = new Map()
  const disposers = []
  // Manual releases still settling: an unload waits for them too.
  const settling = new Set()
  const serviceProxy = service => new Proxy({}, {
    get: (_target, method) => typeof method === 'string'
      ? (...args) => call(index, service, method, args.filter(arg => !(arg instanceof AbortSignal)))
      : undefined,
  })
  const ctx = new Proxy({
    on(event, handler) {
      const list = handlers.get(event) ?? []
      list.push(handler)
      handlers.set(event, list)
      return () => list.splice(list.indexOf(handler), 1)
    },
    effect(factory) {
      const dispose = factory()
      // Runs at most once: a manual release leaves the unload list.
      let released = false
      const release = () => {
        if (released) return undefined
        released = true
        const index = disposers.indexOf(release)
        if (index !== -1) disposers.splice(index, 1)
        const result = typeof dispose === 'function' ? dispose() : undefined
        if (result !== null && typeof result?.then === 'function') {
          const settled = Promise.resolve(result).catch(() => {}).finally(() => settling.delete(settled))
          settling.add(settled)
        }
        return result
      }
      disposers.push(release)
      return release
    },
    logger: {
      info() {},
      debug() {},
      warn: (...args) => process.stderr.write(`${args.join(' ')}\n`),
      error: (...args) => process.stderr.write(`${args.join(' ')}\n`),
    },
  }, {
    get: (target, key) => key in target ? target[key] : typeof key === 'string' ? serviceProxy(key) : undefined,
  })
  return { ctx, handlers, disposers, settling }
}

async function importPlugin(frame) {
  const module = await import(pathToFileURL(frame.path).href)
  const apply = module.apply ?? module.default?.apply ?? module.default
  if (typeof apply !== 'function') throw new Error(`${frame.path}: no apply() export`)
  const inject = module.inject ?? module.default?.inject ?? []
  plugins.set(frame.plugin, { apply, ...contextFor(frame.plugin) })
  return {
    name: module.name ?? frame.path,
    inject: Array.isArray(inject) ? inject : Object.keys(inject),
  }
}

async function releasePlugin(plugin) {
  // One release per activation: an unload and a reactivation share it.
  plugin.releasing ??= (async () => {
    for (const release of plugin.disposers.slice().reverse()) {
      try { await release() } catch (error) { process.stderr.write(`${error}\n`) }
    }
    await Promise.all([...plugin.settling])
    plugin.handlers.clear()
  })()
  await plugin.releasing
}

async function applyPlugin(frame) {
  // Each activation starts from a fresh context: handlers and effects of an
  // earlier activation of the same plugin are released first.
  const previous = plugins.get(frame.plugin)
  await releasePlugin(previous)
  const plugin = { apply: previous.apply, ...contextFor(frame.plugin) }
  plugins.set(frame.plugin, plugin)
  await plugin.apply(plugin.ctx, frame.config ?? {})
  return { events: [...plugin.handlers.keys()] }
}

async function hook(frame) {
  const plugin = plugins.get(frame.plugin)
  const current = { id: frame.id, messages: [] }
  const agent = agentOf(frame.agent, current)
  // The Rust side sends an abort frame when the turn's signal fires.
  const controller = new AbortController()
  aborts.set(frame.id, controller)
  const signal = controller.signal
  try {
    await invocation.run(current, async () => {
      for (const handler of plugin.handlers.get(frame.event) ?? []) {
        await handler({ ...frame.payload, agent, signal })
      }
    })
  } finally {
    aborts.delete(frame.id)
  }
}

const aborts = new Map()

const lines = createInterface({ input: process.stdin })
lines.on('line', (line) => {
  const frame = JSON.parse(line)
  if (frame.type === 'reply') {
    const waiter = pending.get(frame.id)
    pending.delete(frame.id)
    if (frame.messages !== undefined && waiter?.current !== undefined) waiter.current.messages = frame.messages
    if (frame.error !== undefined) waiter?.reject(new Error(frame.error))
    else waiter?.resolve(frame.result)
    return
  }
  if (frame.type === 'unload') {
    // Acknowledged once the activation's effects have settled.
    const plugin = plugins.get(frame.plugin)
    const released = plugin === undefined ? Promise.resolve() : releasePlugin(plugin)
    released.then(() => send({ type: 'done', id: frame.id, result: null }))
    return
  }
  if (frame.type === 'abort') {
    aborts.get(frame.id)?.abort(frame.reason ?? new Error('turn aborted'))
    return
  }
  const run = frame.type === 'import' ? importPlugin(frame) : frame.type === 'apply' ? applyPlugin(frame) : hook(frame)
  run.then(
    result => send({ type: 'done', id: frame.id, result: result ?? null }),
    error => send({ type: 'done', id: frame.id, error: error instanceof Error ? error.message : String(error) }),
  )
})
lines.on('close', () => process.exit(0))
