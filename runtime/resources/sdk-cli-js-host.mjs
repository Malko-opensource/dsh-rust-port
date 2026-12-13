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
// Scoped plugins (`agent.ctx.plugin(...)`): their apply until Rust applies them.
const definitions = new Map()
// Open `llm/stream` interceptors by stream id.
const streams = new Map()
const aborts = new Map()
// Marks the handler of a definition `commands.find` returned: the token of
// its native handler.
const NATIVE = Symbol('dsh.nativeCommand')
let nextCall = 0
let nextDefinition = 0
let nextCommand = 0

function send(frame) {
  channel(`${JSON.stringify(frame)}\n`)
}

function call(plugin, service, method, args) {
  const id = ++nextCall
  const current = invocation.getStore()
  send({ type: 'call', id, plugin, invocation: current?.id ?? null, service, method, args })
  return new Promise((resolve, reject) => pending.set(id, { resolve, reject, current }))
}

function injectOf(inject) {
  if (inject === undefined || inject === null) return []
  return Array.isArray(inject) ? inject : Object.keys(inject)
}

// `agent.ctx`: only `plugin()` is bridged; any other member fails loudly
// instead of reading as undefined.
function agentContext(owner, agentId) {
  const bridged = {
    plugin(definition) {
      const apply = typeof definition === 'function' ? definition : definition?.apply
      if (typeof apply !== 'function') throw new TypeError('agent.ctx.plugin() needs a plugin with apply()')
      const token = ++nextDefinition
      definitions.set(token, apply)
      const described = {
        name: typeof definition.name === 'string' ? definition.name : 'anonymous',
        inject: injectOf(definition.inject),
      }
      return call(owner, '$agent', 'plugin', [agentId, described, token])
        .finally(() => definitions.delete(token))
    },
  }
  return new Proxy(bridged, {
    get: (target, key) => {
      if (key in target) return target[key]
      if (typeof key !== 'string' || key === 'then' || key === 'toJSON') return undefined
      throw new Error(`agent.ctx.${key} is not bridged to JavaScript plugins yet`)
    },
  })
}

function agentOf(snapshot, current, owner) {
  current.messages = snapshot.messages
  return {
    id: snapshot.id,
    toJSON: () => ({ id: snapshot.id }),
    ctx: agentContext(owner, snapshot.id),
    session: {
      id: snapshot.id,
      header: snapshot.header,
      deriveMessages: () => structuredClone(current.messages),
    },
  }
}

// The definition `commands.find` returns: the command's own fields and a
// handler that only the Rust registry runs (registering it again reuses it).
// One object per native definition, so repeated finds compare equal.
const nativeDefinitions = new Map()

function nativeDefinition(view) {
  const key = JSON.stringify(view)
  const known = nativeDefinitions.get(key)
  if (known !== undefined) return known
  const handler = () => {
    throw new Error(`calling the native handler of command "${view.name}" directly is not bridged to JavaScript plugins yet; run it through commands.execute()`)
  }
  Object.defineProperty(handler, NATIVE, { value: view.handler })
  const definition = Object.freeze({
    ...view.definitionId === undefined ? {} : { definitionId: view.definitionId },
    name: view.name,
    description: view.description,
    ...view.input === undefined ? {} : { input: view.input },
    ...view.recordInput === undefined ? {} : { recordInput: view.recordInput },
    handler,
  })
  nativeDefinitions.set(key, definition)
  return definition
}

function commandsFor(index, plugin) {
  const forward = method => (...args) =>
    call(index, 'commands', method, args.filter(arg => !(arg instanceof AbortSignal)))
  return new Proxy({
    // Synchronous as in the original: answered from the agent's command
    // view that Rust sends with each hook and refreshes with each reply.
    find(agent, name) {
      const current = invocation.getStore()
      if (current?.commands === undefined || current.agentId !== agent?.id) {
        throw new Error('commands.find() is bridged to JavaScript plugins only for the agent of the running hook')
      }
      const view = current.commands.find(command => command.name === name)
      return view === undefined ? undefined : nativeDefinition(view)
    },
    register(definition) {
      if (!plugin.applying) {
        throw new Error('commands.register() is bridged to JavaScript plugins only while they apply')
      }
      const handler = definition?.handler
      if (typeof handler !== 'function') {
        throw new TypeError(`command "${definition?.name}" handler must be a function`)
      }
      const key = ++nextCommand
      const native = handler[NATIVE]
      if (native === undefined) plugin.commandHandlers.set(key, handler)
      plugin.registrations.push({
        key,
        name: definition.name,
        description: definition.description,
        ...definition.definitionId === undefined ? {} : { definitionId: definition.definitionId },
        ...definition.recordInput === undefined ? {} : { recordInput: definition.recordInput },
        attachments: definition.input?.attachments === true,
        ...native === undefined ? {} : { native },
      })
      let released = false
      return () => {
        if (released) return
        released = true
        plugin.commandHandlers.delete(key)
        // Disposed while still applying: never sent to Rust.
        const unsent = plugin.registrations.findIndex(entry => entry.key === key)
        if (unsent !== -1) plugin.registrations.splice(unsent, 1)
        // An unloading plugin's registrations end with its Rust fiber.
        else if (plugin.releasing === undefined) send({ type: 'unregister', plugin: index, key })
      }
    },
  }, {
    get: (target, key) => key in target ? target[key] : typeof key === 'string' ? forward(key) : undefined,
  })
}

function contextFor(index) {
  const plugin = {
    handlers: new Map(),
    disposers: [],
    // Manual releases still settling: an unload waits for them too.
    settling: new Set(),
    // Commands registered during apply, sent with the apply result.
    registrations: [],
    commandHandlers: new Map(),
    applying: false,
    releasing: undefined,
  }
  const serviceProxy = service => new Proxy({}, {
    get: (_target, method) => typeof method === 'string'
      ? (...args) => call(index, service, method, args.filter(arg => !(arg instanceof AbortSignal)))
      : undefined,
  })
  const commands = commandsFor(index, plugin)
  plugin.ctx = new Proxy({
    on(event, handler) {
      const list = plugin.handlers.get(event) ?? []
      list.push(handler)
      plugin.handlers.set(event, list)
      return () => list.splice(list.indexOf(handler), 1)
    },
    effect(factory) {
      const dispose = factory()
      // Runs at most once: a manual release leaves the unload list.
      let released = false
      const release = () => {
        if (released) return undefined
        released = true
        const index = plugin.disposers.indexOf(release)
        if (index !== -1) plugin.disposers.splice(index, 1)
        const result = typeof dispose === 'function' ? dispose() : undefined
        if (result !== null && typeof result?.then === 'function') {
          const settled = Promise.resolve(result).catch(() => {}).finally(() => plugin.settling.delete(settled))
          plugin.settling.add(settled)
        }
        return result
      }
      plugin.disposers.push(release)
      return release
    },
    logger: {
      info() {},
      debug() {},
      warn: (...args) => process.stderr.write(`${args.join(' ')}\n`),
      error: (...args) => process.stderr.write(`${args.join(' ')}\n`),
    },
  }, {
    get: (target, key) => key in target ? target[key]
      : key === 'commands' ? commands
        : typeof key === 'string' ? serviceProxy(key) : undefined,
  })
  return plugin
}

async function importPlugin(frame) {
  const module = await import(pathToFileURL(frame.path).href)
  const apply = module.apply ?? module.default?.apply ?? module.default
  if (typeof apply !== 'function') throw new Error(`${frame.path}: no apply() export`)
  const inject = module.inject ?? module.default?.inject ?? []
  plugins.set(frame.plugin, Object.assign(contextFor(frame.plugin), { apply }))
  return {
    name: module.name ?? frame.path,
    inject: injectOf(inject),
  }
}

async function releasePlugin(plugin) {
  if (plugin === undefined) return
  // One release per activation: an unload and a reactivation share it.
  plugin.releasing ??= (async () => {
    for (const release of plugin.disposers.slice().reverse()) {
      try { await release() } catch (error) { process.stderr.write(`${error}\n`) }
    }
    await Promise.all([...plugin.settling])
    plugin.handlers.clear()
    plugin.commandHandlers.clear()
  })()
  await plugin.releasing
}

async function applyPlugin(frame) {
  // Each activation starts from a fresh context: handlers and effects of an
  // earlier activation of the same plugin are released first. A scoped
  // plugin's first activation takes its apply from `agent.ctx.plugin()`.
  const previous = plugins.get(frame.plugin)
  const apply = previous?.apply ?? definitions.get(frame.define)
  if (typeof apply !== 'function') throw new Error(`plugin ${frame.plugin} is not loaded`)
  await releasePlugin(previous)
  const plugin = Object.assign(contextFor(frame.plugin), { apply })
  plugins.set(frame.plugin, plugin)
  plugin.applying = true
  try {
    await plugin.apply(plugin.ctx, frame.config ?? {})
  } finally {
    plugin.applying = false
  }
  return { events: [...plugin.handlers.keys()], commands: plugin.registrations.splice(0) }
}

// Run `body` as invocation `frame.id` for the frame's agent; the Rust side
// sends an abort frame when the signal fires.
async function invoke(frame, body) {
  const plugin = plugins.get(frame.plugin)
  if (plugin === undefined) throw new Error(`plugin ${frame.plugin} is not loaded`)
  const current = { id: frame.id, messages: [], agentId: frame.agent.id, commands: frame.commands }
  const agent = agentOf(frame.agent, current, frame.plugin)
  const controller = new AbortController()
  aborts.set(frame.id, controller)
  try {
    return await invocation.run(current, () => body(plugin, agent, controller.signal))
  } finally {
    aborts.delete(frame.id)
  }
}

function hook(frame) {
  return invoke(frame, async (plugin, agent, signal) => {
    for (const handler of plugin.handlers.get(frame.event) ?? []) {
      await handler({ ...frame.payload, agent, signal })
    }
  })
}

function command(frame) {
  return invoke(frame, (plugin, agent, signal) => {
    const handler = plugin.commandHandlers.get(frame.key)
    if (handler === undefined) throw new Error(`command "${frame.name}" is no longer registered`)
    return handler({
      commandId: frame.payload.commandId,
      agent,
      rawInput: frame.payload.rawInput,
      attachments: frame.payload.attachments ?? [],
      signal,
    })
  })
}

// `llm/stream` (waterfall): the plugin's handlers wrap each other in
// registration order around the Rust downstream, which is pulled one chunk
// at a time through `$stream.next` while a pull is outstanding.
function openStream(frame) {
  const plugin = plugins.get(frame.plugin)
  if (plugin === undefined) throw new Error(`plugin ${frame.plugin} is not loaded`)
  const current = { id: frame.stream, messages: [] }
  let opened = false
  const downstream = () => {
    if (opened) throw new Error('llm/stream: next() opens the downstream once')
    opened = true
    return {
      [Symbol.asyncIterator]() {
        return {
          next: async () => {
            const chunk = await call(frame.plugin, '$stream', 'next', [frame.stream])
            return chunk === null ? { done: true, value: undefined } : { done: false, value: chunk }
          },
        }
      },
    }
  }
  const handlers = plugin.handlers.get('llm/stream') ?? []
  const options = frame.options
  const chain = index => index === handlers.length
    ? downstream()
    : handlers[index].call(plugin.ctx, options, () => chain(index + 1))
  const iterable = invocation.run(current, () => chain(0))
  const stream = { iterator: iterable[Symbol.asyncIterator](), current }
  streams.set(frame.stream, stream)
  return stream
}

async function pull(frame) {
  try {
    const stream = streams.get(frame.stream) ?? openStream(frame)
    const step = await invocation.run(stream.current, () => stream.iterator.next())
    if (!step.done) return step.value ?? null
    streams.delete(frame.stream)
    return null
  } catch (error) {
    streams.delete(frame.stream)
    throw error
  }
}

function closeStream(frame) {
  const stream = streams.get(frame.stream)
  streams.delete(frame.stream)
  if (stream === undefined || typeof stream.iterator.return !== 'function') return
  Promise.resolve(invocation.run(stream.current, () => stream.iterator.return()))
    .catch(error => process.stderr.write(`${error}\n`))
}

const lines = createInterface({ input: process.stdin })
lines.on('line', (line) => {
  const frame = JSON.parse(line)
  if (frame.type === 'reply') {
    const waiter = pending.get(frame.id)
    pending.delete(frame.id)
    if (waiter?.current !== undefined) {
      if (frame.messages !== undefined) waiter.current.messages = frame.messages
      if (frame.commands !== undefined) waiter.current.commands = frame.commands
    }
    if (frame.error !== undefined) waiter?.reject(new Error(frame.error))
    else waiter?.resolve(frame.result)
    return
  }
  if (frame.type === 'unload') {
    // Acknowledged once the activation's effects have settled.
    const released = releasePlugin(plugins.get(frame.plugin))
    released.then(() => send({ type: 'done', id: frame.id, result: null }))
    return
  }
  if (frame.type === 'abort') {
    aborts.get(frame.id)?.abort(frame.reason ?? new Error('turn aborted'))
    return
  }
  if (frame.type === 'close') {
    closeStream(frame)
    return
  }
  const run = frame.type === 'import' ? importPlugin(frame)
    : frame.type === 'apply' ? applyPlugin(frame)
      : frame.type === 'command' ? command(frame)
        : frame.type === 'pull' ? pull(frame)
          : hook(frame)
  run.then(
    result => send({ type: 'done', id: frame.id, result: result ?? null }),
    error => send({ type: 'done', id: frame.id, error: error instanceof Error ? error.message : String(error) }),
  )
})
lines.on('close', () => process.exit(0))
