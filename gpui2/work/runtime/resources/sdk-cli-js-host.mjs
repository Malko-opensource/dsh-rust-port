// Host for local JavaScript plugins named by path in a profile patch.
// The Rust runtime owns every service; this host imports plugin modules,
// applies each with its own context proxy, records its event handlers, and
// forwards service calls. Protocol: one JSON object per line on stdin (from
// Rust) and on the saved stdout writer (to Rust). Plugin output written to
// stdout or the console goes to stderr, so it cannot corrupt the channel.
import { AsyncLocalStorage } from 'node:async_hooks'
import { registerHooks } from 'node:module'
import { createInterface } from 'node:readline'
import { pathToFileURL } from 'node:url'

const channel = process.stdout.write.bind(process.stdout)
process.stdout.write = (chunk, ...rest) => process.stderr.write(chunk, ...rest)
for (const level of ['log', 'info', 'debug', 'warn', 'error']) {
  console[level] = (...args) => process.stderr.write(`${args.map(String).join(' ')}\n`)
}

// `@deepseek-ai/dsh-tools` for a plugin that cannot resolve an installed
// build: the original's tool-definition helpers, bundled with the runtime
// (`sdk-cli-dsh-tools.js`). The host also validates JavaScript tools' values
// with it.
const DSH_TOOLS = process.env.DSH_JS_HOST_DSH_TOOLS
const DSH_TOOLS_URL = DSH_TOOLS === undefined || DSH_TOOLS === '' ? undefined : pathToFileURL(DSH_TOOLS).href
if (DSH_TOOLS_URL !== undefined) {
  registerHooks({
    resolve(specifier, context, next) {
      try {
        return next(specifier, context)
      } catch (error) {
        if (specifier !== '@deepseek-ai/dsh-tools' || error?.code !== 'ERR_MODULE_NOT_FOUND') throw error
        return { url: DSH_TOOLS_URL, format: 'module', shortCircuit: true }
      }
    },
  })
}
let toolHelpers
async function toolsHelpers() {
  if (DSH_TOOLS_URL === undefined) throw new Error('tools.register() needs the runtime\'s dsh-tools helpers (DSH_JS_HOST_DSH_TOOLS is unset)')
  toolHelpers ??= import(DSH_TOOLS_URL)
  return toolHelpers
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
// Keys of commands and tools a plugin registered (one sequence: Rust keeps
// both in one table).
let nextRegistration = 0

// `Date.now` is process-wide in the original: a plugin that replaces it
// (snapshots/sdk/*/clock.mjs pins it from an effect) changes the clock of
// every package. The property stays as plugins see it; before each frame
// to Rust the host reports whether it is replaced, and Rust reads this
// process's Date.now() while it is.
const nativeDateNow = Date.now
let clockReplaced = false

function send(frame) {
  const replaced = Date.now !== nativeDateNow
  if (replaced !== clockReplaced) {
    clockReplaced = replaced
    if (replaced && typeof Date.now !== 'function') {
      process.stderr.write('dsh: a local plugin replaced Date.now with a non-function; Rust clock reads will fail\n')
    }
    channel(`${JSON.stringify({ type: 'clock', replaced })}\n`)
  }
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
    // `agent.cancel(cause, { keepInbox })` is synchronous. Inside a
    // `tools/result` listener Rust applies it right after the listeners
    // return, before the pipeline hands the result on (the original's emit
    // runs it in place). Elsewhere it would land after the caller moved on,
    // so it fails loudly.
    cancel(cause, options = {}) {
      const active = invocation.getStore()
      if (active?.effects === undefined || active.closed) {
        throw new Error('agent.cancel() is bridged to JavaScript plugins only inside a synchronous tools/result listener')
      }
      active.effects.push({ agent: snapshot.id, cancel: cause ?? null, keepInbox: options?.keepInbox === true })
    },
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
      const key = ++nextRegistration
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

// Definition members whose host behaviour is not bridged: registering a tool
// that carries one fails loudly instead of dropping it.
const UNBRIDGED_TOOL_MEMBERS = ['finalizeContent', 'projectContent', 'presentCall', 'presentResult', 'isConcurrencySafe', 'timeoutMs', 'guidance']

function toolsFor(index, plugin) {
  const forward = method => (...args) =>
    call(index, 'tools', method, args.filter(arg => !(arg instanceof AbortSignal)))
  return new Proxy({
    register(definition) {
      if (!plugin.applying) {
        throw new Error('tools.register() is bridged to JavaScript plugins only while they apply')
      }
      const name = definition?.name
      if (typeof name !== 'string' || name === '') throw new TypeError('tool name must be a non-empty string')
      if (typeof definition.execute !== 'function') throw new TypeError(`tool "${name}" execute must be a function`)
      if (typeof definition.output?.render !== 'function') throw new TypeError(`tool "${name}" output.render must be a function`)
      for (const member of UNBRIDGED_TOOL_MEMBERS) {
        if (definition[member] !== undefined) throw new Error(`tool "${name}": ${member} is not bridged to JavaScript plugins yet`)
      }
      if (definition.output.presentationMeta !== undefined) {
        throw new Error(`tool "${name}": output.presentationMeta is not bridged to JavaScript plugins yet`)
      }
      if (DSH_TOOLS_URL === undefined) throw new Error(`tool "${name}": tools.register() needs the runtime's dsh-tools helpers (DSH_JS_HOST_DSH_TOOLS is unset)`)
      const key = ++nextRegistration
      plugin.toolDefinitions.set(key, definition)
      plugin.toolRegistrations.push({
        key,
        name,
        description: definition.description ?? '',
        parameters: definition.parameters ?? { type: 'object', properties: {} },
        ...definition.deferLoading === true ? { deferLoading: true } : {},
        ...definition.output.schema === undefined ? {} : { outputSchema: definition.output.schema },
      })
      let released = false
      return () => {
        if (released) return
        released = true
        plugin.toolDefinitions.delete(key)
        const unsent = plugin.toolRegistrations.findIndex(entry => entry.key === key)
        if (unsent !== -1) plugin.toolRegistrations.splice(unsent, 1)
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
    // Tools registered during apply, sent with the apply result.
    toolRegistrations: [],
    toolDefinitions: new Map(),
    executionTokens: new Map(),
    applying: false,
    releasing: undefined,
  }
  const serviceProxy = service => new Proxy({}, {
    get: (_target, method) => typeof method === 'string'
      ? (...args) => call(index, service, method, args.filter(arg => !(arg instanceof AbortSignal)))
      : undefined,
  })
  const commands = commandsFor(index, plugin)
  const tools = toolsFor(index, plugin)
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
        : key === 'tools' ? tools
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
    plugin.toolDefinitions.clear()
    plugin.executionTokens.clear()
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
  return {
    events: [...plugin.handlers.keys()],
    commands: plugin.registrations.splice(0),
    tools: plugin.toolRegistrations.splice(0),
  }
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

function toolErrorMessage(error) {
  try {
    if (error instanceof Error) return error.message
    if (typeof error === 'object' && error !== null && typeof error.message === 'string') return error.message
    return String(error)
  } catch {
    return '<unprintable thrown value>'
  }
}

// `{ name, code }` of a thrown HarnessError (any copy of the class), else undefined.
function errorInfo(error) {
  try {
    for (let proto = Object.getPrototypeOf(error); proto !== null && proto !== undefined; proto = Object.getPrototypeOf(proto)) {
      if (proto.constructor?.name === 'HarnessError') return { name: error.name, code: error.code }
    }
  } catch {}
  return undefined
}

// The failure of a JavaScript tool body: `toolErrorResult` of the original
// pipeline, an unclassified cancellation after the caller's abort included.
function toolFailure(error, signal) {
  let info = errorInfo(error)
  if (info === undefined && signal.aborted) {
    try {
      if (error === signal.reason || (error instanceof Error && error.name === 'AbortError')) info = { name: 'AbortError', code: 'ABORTED' }
    } catch {}
  }
  return { message: toolErrorMessage(error), ...info === undefined ? {} : { info } }
}

function lossless(value) {
  try {
    const text = JSON.stringify(value)
    return text === undefined ? undefined : JSON.parse(text)
  } catch {
    return undefined
  }
}

function deepFreeze(value) {
  if (value !== null && typeof value === 'object') {
    for (const item of Object.values(value)) deepFreeze(item)
    Object.freeze(value)
  }
  return value
}

// `exec.token` / `exec.parent`: one Symbol per call id among the executions
// a plugin's `tools/result` listeners have seen, until that call's own
// result (every pipeline call ends in one) or the plugin's release.
function tokenOf(tokens, callId) {
  if (callId === undefined || callId === null) return undefined
  return tokens?.get(callId) ?? Symbol('dsh.tool.execution')
}

// Members of the original execution the bridge does not carry: reading one
// fails loudly instead of reading as undefined.
const UNBRIDGED_EXEC_MEMBERS = new Set(['deferContext', 'toolStep', 'definition', 'schema'])

function execOf(snapshot, agent, signal, tokens) {
  const exec = {
    callId: snapshot.callId,
    rootCallId: snapshot.rootCallId,
    name: snapshot.name,
    arguments: deepFreeze(structuredClone(snapshot.arguments ?? null)),
    ...agent === undefined ? {} : { agent },
    ...snapshot.parent === undefined ? {} : { parent: tokenOf(tokens, snapshot.parent) },
    token: tokenOf(tokens, snapshot.callId),
    signal,
  }
  return new Proxy(Object.freeze(exec), {
    get: (target, key) => {
      if (typeof key === 'string' && UNBRIDGED_EXEC_MEMBERS.has(key)) {
        throw new Error(`exec.${key} is not bridged to JavaScript plugins yet`)
      }
      return target[key]
    },
  })
}

// The original pipeline's `createSuccessResult`: snapshot, validate against
// output.schema, render.
async function toolSuccess(definition, args, candidate) {
  const { __dshValidateJsonSchemaValue: validate, __dshToolOutputError: ToolOutputError } = await toolsHelpers()
  const value = lossless(candidate)
  if (value === undefined) throw new ToolOutputError(definition.name, ['value is not lossless JSON'])
  const violations = validate(definition.output.schema, value, 'value')
  if (violations.length > 0) throw new ToolOutputError(definition.name, violations)
  deepFreeze(value)
  let rendered
  try {
    rendered = definition.output.render(args, value)
  } catch (error) {
    throw new ToolOutputError(definition.name, [`output.render failed: ${toolErrorMessage(error)}`])
  }
  const content = lossless(rendered)
  if (content === undefined) throw new ToolOutputError(definition.name, ['output.render returned non-lossless JSON'])
  // The Rust result carries content blocks only: anything else fails loudly.
  if (!Array.isArray(content)) throw new ToolOutputError(definition.name, ['output.render must return an array of content blocks'])
  return { content, value }
}

// One call of a tool a plugin registered: `{ content, value }` or
// `{ error: { message, info? } }`.
function tool(frame) {
  return invoke(frame, async (plugin, agent, signal) => {
    const definition = plugin.toolDefinitions.get(frame.key)
    if (definition === undefined) throw new Error(`tool "${frame.name}" is no longer registered`)
    const exec = execOf(frame.payload, agent, signal)
    try {
      const value = await definition.execute(exec.arguments, exec)
      return await toolSuccess(definition, exec.arguments, value)
    } catch (error) {
      return { error: toolFailure(error, signal) }
    }
  })
}

// `tools/result` (emit): the plugin's listeners run synchronously, as the
// original runs emit listeners; a returned promise is not awaited (its
// rejection is reported). Synchronous effects (agent.cancel) and listener
// failures go back to Rust, which applies and reports them in order.
async function emitToolsResult(frame) {
  const plugin = plugins.get(frame.plugin)
  if (plugin === undefined) throw new Error(`plugin ${frame.plugin} is not loaded`)
  const current = {
    id: frame.id,
    messages: [],
    agentId: frame.agent?.id,
    commands: frame.commands,
    effects: [],
    closed: false,
  }
  const agent = frame.agent === undefined ? undefined : agentOf(frame.agent, current, frame.plugin)
  const signal = frame.exec.aborted ? AbortSignal.abort() : new AbortController().signal
  const tokens = plugin.executionTokens
  if (frame.exec.parent !== undefined && !tokens.has(frame.exec.parent)) {
    tokens.set(frame.exec.parent, Symbol('dsh.tool.execution'))
  }
  const exec = execOf(frame.exec, agent, signal, tokens)
  const result = deepFreeze({
    content: frame.result.content,
    isError: frame.result.isError,
    ...frame.result.value === undefined ? {} : { value: frame.result.value },
    ...frame.result.meta === undefined ? {} : { meta: frame.result.meta },
    ...frame.result.error === undefined ? {} : { error: frame.result.error },
  })
  const errors = []
  const report = error => process.stderr.write(`tools/result listener failed: ${toolErrorMessage(error)}\n`)
  invocation.run(current, () => {
    for (const handler of (plugin.handlers.get('tools/result') ?? []).slice()) {
      try {
        const returned = handler.call(plugin.ctx, exec, result)
        void Promise.resolve(returned).catch(report)
      } catch (error) {
        errors.push(toolErrorMessage(error))
      }
    }
  })
  current.closed = true
  tokens.delete(frame.exec.callId)
  return { effects: current.effects, errors }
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
  if (frame.type === 'now') {
    let reply
    try {
      reply = { type: 'done', id: frame.id, result: Date.now() ?? null }
    } catch (error) {
      reply = { type: 'done', id: frame.id, error: toolErrorMessage(error) }
    }
    send(reply)
    return
  }
  const run = frame.type === 'import' ? importPlugin(frame)
    : frame.type === 'apply' ? applyPlugin(frame)
      : frame.type === 'command' ? command(frame)
        : frame.type === 'pull' ? pull(frame)
          : frame.type === 'tool' ? tool(frame)
            : frame.type === 'emit' ? emitToolsResult(frame)
          : hook(frame)
  run.then(
    result => send({ type: 'done', id: frame.id, result: result ?? null }),
    error => send({ type: 'done', id: frame.id, error: error instanceof Error ? error.message : String(error) }),
  )
})
lines.on('close', () => process.exit(0))
