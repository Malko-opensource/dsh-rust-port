// Records tool-terminal's six tools through the original's real tools pipeline (defineTool, validation,
// finalizeContent, toolErrorResult) over a scripted recording `terminals` service and a recording `jobs` service.
import { createRequire } from 'node:module'
import { pathToFileURL } from 'node:url'
import { writeFileSync } from 'node:fs'
import {realpathSync as factoryRealpath} from 'node:fs';
import {fileURLToPath as factoryFilePath} from 'node:url';
const FACTORY=factoryRealpath(factoryFilePath(import.meta.url).replace(/\/[^/]*$/,'')+'/../../..');  // parent folder of dsh-rust-port and dsh-rust-port-checks
const PKG = FACTORY+'/dsh-rust-port-checks/original-841f76d/packages/experimental/tool-terminal/package.json'
const req = createRequire(PKG)
const load = async spec => import(pathToFileURL(req.resolve(spec)).href)
const { Context } = await load('@deepseek-ai/cordis')
const { executeToolFixture } = await load('@deepseek-ai/dsh-tool-testkit')
const { provideWorkingDirectoryFixture, unsupportedModel, createInboxStub } = await load('@deepseek-ai/dsh-agent-loop-testkit')
const { Session } = await load('@deepseek-ai/dsh-session')
const AgentRegistry = (await load('@deepseek-ai/dsh-agent')).default
const SystemPrompt = (await load('@deepseek-ai/dsh-system-prompt')).default
const ToolRuntime = (await load('@deepseek-ai/dsh-tools')).default
const NativeToolRegistry = await load('@deepseek-ai/dsh-tool-registry-native')
const SessionProjectionRegistry = (await load('@deepseek-ai/dsh-session-projection')).default
const ToolPty = await import(pathToFileURL(FACTORY+'/dsh-rust-port-checks/original-841f76d/packages/experimental/tool-terminal/lib/index.js').href)

const CWD = '/work/space'
let log = []
let script = {}
const fake = {
  async spawn(owner, request, signal) {
    log.push({ op: 'spawn', owner: owner.id, request, signal: signal !== undefined })
    if (script.spawnError) throw script.spawnError
    return script.spawn
  },
  startSend(owner, id, request) {
    log.push({ op: 'startSend', owner: owner.id, id, request: { text: request.text, submit: request.submit }, signal: request.signal !== undefined })
    if (script.startError) throw script.startError
    const reads = [...(script.reads ?? [])]
    return {
      done: (async () => {
        await null
        if (script.abortDuring) script.abortDuring.abort()
        if (script.doneError) throw script.doneError
        return script.send
      })(),
      readOutput: () => reads.shift() ?? { delta: '', truncated: false },
      cancel: () => { log.push({ op: 'cancel' }); return true },
    }
  },
  read(owner, id, request) {
    log.push({ op: 'read', owner: owner.id, id, request })
    if (script.readError) throw script.readError
    return script.read
  },
  async signal(owner, id, signal) {
    log.push({ op: 'signal', owner: owner.id, id, signal })
    if (script.signalError) throw script.signalError
    return { delivered: true, targetPgid: 4321 }
  },
  async kill(owner, id) {
    log.push({ op: 'kill', owner: owner.id, id })
    if (script.killError) throw script.killError
    return script.kill
  },
  list(owner) {
    log.push({ op: 'list', owner: owner.id })
    return script.list
  },
}
let jobSeq = 0
const fakeJobs = {
  start(spec) {
    const jobId = `job-${++jobSeq}`
    const entry = { op: 'jobs.start', kind: spec.kind, label: spec.label, toolCall: spec.toolCall, owner: spec.owner, outputLimitBytes: spec.outputLimitBytes, sources: spec.output.length }
    log.push(entry)
    if (script.jobsError) throw script.jobsError
    const source = spec.output[0]
    entry.readBefore = source.read(0)
    const hooks = spec.run({})
    entry.reads = []
    let offset = 0
    for (let i = 0; i < (script.reads?.length ?? 0) + 1; i++) { const r = source.read(offset); entry.reads.push(r); offset = r.nextOffset }
    if (script.cancelJob) hooks.cancel()
    pending.push(hooks.done.then(outcome => { entry.outcome = outcome }))
    return jobId
  },
}
const pending = []
const sections = []

async function setup(config, jobs) {
  const ctx = new Context()
  provideWorkingDirectoryFixture(ctx, CWD)
  await ctx.plugin(SessionProjectionRegistry)
  await ctx.plugin(SystemPrompt)
  await ctx.plugin(ToolRuntime)
  await ctx.plugin(NativeToolRegistry)
  await ctx.plugin(AgentRegistry)
  ctx.provide('terminals', fake)
  if (jobs) ctx.provide('jobs', fakeJobs)
  const section = ctx.systemPrompt.section.bind(ctx.systemPrompt)
  ctx.systemPrompt.section = (spec) => { sections.push({ name: spec.name, order: spec.order, text: spec.text, retirement: spec.retirement }); return section(spec) }
  await ctx.plugin(ToolPty, config)
  const scope = ctx.plugin(() => {})
  const id = 'agent-1'
  const agent = { id, options: {}, session: Session.create(id), model: unsupportedModel(), inbox: createInboxStub(), status: 'idle', ctx: scope.ctx,
    send() {}, followup() {}, steer() {}, inject() {}, cancel() {}, runMaintenance: job => job(new AbortController().signal), whenIdle: () => Promise.resolve() }
  await ctx.agents.register(agent)
  return { ctx, agent }
}

const out = { node: process.version, definitions: {}, prompt: null, configErrors: [], calls: [] }
for (const bg of [true, false]) {
  const { ctx } = await setup({ enableRunInBackground: bg }, false)
  out.definitions[bg] = ['terminal_open', 'terminal_send', 'terminal_read', 'terminal_signal', 'terminal_close', 'terminal_list'].map(name => {
    const tool = ctx.tools.get(name)
    return { name, description: tool.description, parameters: tool.parameters, output: tool.output.schema }
  })
  if (bg) out.prompt = sections[0]
}
for (const maxResultBytes of [0, 63, 64.5, -1, Number.MAX_SAFE_INTEGER + 1, NaN, '100', 64, 1000]) {
  const ctx = new Context()
  try { ToolPty.apply(new Proxy({}, { get: () => () => {} }), { maxResultBytes }); out.configErrors.push({ maxResultBytes: String(maxResultBytes), ok: true }) }
  catch (error) { out.configErrors.push({ maxResultBytes: String(maxResultBytes), error: String(error.message) }) }
}

const running = { kind: 'running' }
const exited = { kind: 'exited', exitCode: 3, signal: null }
const killed = { kind: 'exited', exitCode: null, signal: 'SIGKILL' }
const spawned = (extra = {}) => ({ sessionId: 'pty-1', type: 'shell', pid: 42, status: running, motd: '$ ', ...extra })
const sent = (extra = {}) => ({ viewport: 'command output', waitReason: 'stdin_read', sessionStatus: running, truncated: false, ...extra })
const page = (extra = {}) => ({ text: 'history', totalLines: 1, lineBegin: 0, lineEnd: 1, truncated: false, ...extra })
class TerminalError extends Error { constructor(message, code) { super(message); this.name = 'TerminalError'; this.code = code } }
const longKo = '한국어 출력 '.repeat(40)
const cases = []
const add = (name, args, s = {}, opts = {}) => cases.push({ name, args, script: s, ...opts })
// terminal_open
add('terminal_open', { type: 'shell' }, { spawn: spawned() })
add('terminal_open', { type: 'shell', name: 'main', cwd: 'sub/dir' }, { spawn: spawned({ name: 'main' }) })
add('terminal_open', { type: 'shell', cwd: '/abs/../root' }, { spawn: spawned({ motd: '' }) })
add('terminal_open', { type: 'shell', cwd: '../up' }, { spawn: spawned({ motd: longKo }) })
add('terminal_open', { type: 'shell', name: '빌드' }, { spawn: spawned({ name: '빌드', motd: longKo, status: exited }) }, { config: { maxResultBytes: 64 } })
add('terminal_open', { type: 'shell' }, { spawn: spawned({ motd: 'x'.repeat(300) }) }, { config: { maxResultBytes: 100 } })
add('terminal_open', { type: '' }, {})
add('terminal_open', {}, {})
add('terminal_open', { type: 1 }, {})
add('terminal_open', { type: 'shell', bogus: true }, { spawn: spawned() })
add('terminal_open', { type: 'shell', name: 5 }, {})
add('terminal_open', { type: 'shell' }, {}, { noAgent: true })
add('terminal_open', { type: 'shell' }, { spawnError: new TerminalError('unknown terminal type "shell"', 'TERMINAL_UNKNOWN_TYPE') })
add('terminal_open', { type: 'shell' }, { spawnError: new TerminalError('E'.repeat(200), 'X') }, { config: { maxResultBytes: 64 } })
add('terminal_open', 'not an object', {})
add('terminal_open', null, {})
// terminal_send
add('terminal_send', { sessionId: 'pty-1', text: 'ls' }, { send: sent() })
add('terminal_send', { sessionId: 'pty-1', text: 'ls', submit: false }, { send: sent({ viewport: '', waitReason: 'inferred_idle' }) })
add('terminal_send', { sessionId: 'pty-1', text: 'exit' }, { send: sent({ waitReason: 'session_exit', sessionStatus: exited, truncated: true }) })
add('terminal_send', { sessionId: 'pty-1', text: 'k' }, { send: sent({ waitReason: 'timeout', sessionStatus: killed, viewport: longKo }) }, { config: { maxResultBytes: 120 } })
add('terminal_send', { sessionId: 'pty-1', text: 'k' }, { send: sent({ viewport: longKo, truncated: true }) }, { config: { maxResultBytes: 64 } })
add('terminal_send', { sessionId: '', text: 'x' }, {})
add('terminal_send', { sessionId: 1, text: 'x' }, {})
add('terminal_send', { sessionId: 'pty-1', text: 1 }, {})
add('terminal_send', { sessionId: 'pty-1' }, {})
add('terminal_send', { sessionId: 'pty-1', text: 'x', submit: 'yes' }, {})
add('terminal_send', { sessionId: 'pty-1', text: 'x' }, { startError: new TerminalError('terminal session pty-1 is not owned by this agent', 'TERMINAL_NOT_FOUND') })
add('terminal_send', { sessionId: 'pty-1', text: 'x' }, { doneError: new TerminalError('send failed', 'TERMINAL_SEND_FAILED') })
add('terminal_send', { sessionId: 'pty-1', text: 'x' }, { send: sent(), abortDuring: true })
add('terminal_send', { sessionId: 'pty-1', text: 'x' }, {}, { noAgent: true })
add('terminal_send', { sessionId: 'pty-1', text: 'x', run_in_background: false }, { send: sent() })
add('terminal_send', { sessionId: 'pty-1', text: 'x', run_in_background: true }, {}, { config: { enableRunInBackground: false } })
add('terminal_send', { sessionId: 'pty-1', text: 'x', run_in_background: false }, { send: sent() }, { config: { enableRunInBackground: false } })
add('terminal_send', { sessionId: 'pty-1', text: 'x', run_in_background: true }, {})
add('terminal_send', { sessionId: 'pty-1', text: 'make', run_in_background: true }, { send: sent({ waitReason: 'inferred_idle' }), reads: [{ delta: 'building 界', truncated: false }, { delta: 'done\n', truncated: true }] }, { jobs: true })
add('terminal_send', { sessionId: 'pty-1', text: '', run_in_background: true }, { send: sent({ sessionStatus: exited }) }, { jobs: true })
add('terminal_send', { sessionId: 'pty-1', text: 'q', run_in_background: true }, { send: sent({ sessionStatus: killed }) }, { jobs: true })
add('terminal_send', { sessionId: 'pty-1', text: 'q', run_in_background: true }, { send: sent({ sessionStatus: { kind: 'exited', exitCode: null, signal: null } }) }, { jobs: true })
add('terminal_send', { sessionId: 'pty-1', text: 'q', run_in_background: true }, { send: sent(), cancelJob: true }, { jobs: true })
add('terminal_send', { sessionId: 'pty-1', text: 'q', run_in_background: true }, { doneError: new TerminalError('boom', 'X') }, { jobs: true })
add('terminal_send', { sessionId: 'pty-1', text: 'q', run_in_background: true }, { startError: new TerminalError('busy', 'TERMINAL_BUSY') }, { jobs: true })
add('terminal_send', { sessionId: 'pty-1', text: 'q', run_in_background: true }, { jobsError: new Error('job limit reached') }, { jobs: true })
add('terminal_send', { sessionId: 'pty-1', text: 'q', run_in_background: true }, { send: sent() }, { jobs: true, config: { maxResultBytes: 64 } })
add('terminal_send', { sessionId: '', text: 'q', run_in_background: true }, {}, { jobs: true })
add('terminal_send', { sessionId: 'pty-1', text: 'q', run_in_background: 'yes' }, {}, { jobs: true })
// terminal_read
add('terminal_read', { sessionId: 'pty-1' }, { read: page() })
add('terminal_read', { sessionId: 'pty-1', offset: 2, count: 3 }, { read: page({ text: '', totalLines: 0, lineBegin: 0, lineEnd: 0 }) })
add('terminal_read', { sessionId: 'pty-1', offset: 1.5 }, { read: page({ truncated: true, text: longKo }) }, { config: { maxResultBytes: 80 } })
add('terminal_read', { sessionId: 'pty-1', count: -4 }, { read: page() })
add('terminal_read', { sessionId: 'pty-1', offset: '2' }, {})
add('terminal_read', { sessionId: '' }, {})
add('terminal_read', { sessionId: 'pty-1' }, { readError: new TerminalError('terminal session pty-1 not found', 'TERMINAL_NOT_FOUND') })
add('terminal_read', { sessionId: 'pty-1' }, {}, { noAgent: true })
// terminal_signal
for (const signal of ['SIGINT', 'SIGTERM', 'SIGKILL', 'SIGTSTP', 'SIGHUP']) add('terminal_signal', { sessionId: 'pty-1', signal }, {})
add('terminal_signal', { sessionId: 'pty-1', signal: 'SIGUSR1' }, {})
add('terminal_signal', { sessionId: 'pty-1' }, {})
add('terminal_signal', { sessionId: '', signal: 'SIGINT' }, {})
add('terminal_signal', { sessionId: 'pty-1', signal: 'SIGKILL' }, { signalError: new TerminalError('SIGKILL targets the shell; use terminal_close', 'TERMINAL_SIGNAL_REFUSED') })
// terminal_close
add('terminal_close', { sessionId: 'pty-1' }, { kill: true })
add('terminal_close', { sessionId: 'pty-1' }, { kill: false })
add('terminal_close', { sessionId: '' }, {})
add('terminal_close', { sessionId: 'pty-1' }, { killError: new TerminalError('cleanup failed', 'TERMINAL_CLEANUP_FAILED') })
// terminal_list
add('terminal_list', {}, { list: [] })
add('terminal_list', {}, { list: [{ sessionId: 'pty-1', name: 'main', type: 'shell', pid: 42, status: running }, { sessionId: 'pty-2', type: 'python', status: exited }, { sessionId: 'pty-3', type: 'shell', pid: 7, status: killed }] })
add('terminal_list', {}, { list: Array.from({ length: 6 }, (_, i) => ({ sessionId: `pty-${i}`, type: 'shell', pid: i, status: running })) }, { config: { maxResultBytes: 64 } })
add('terminal_list', { extra: 1 }, { list: [] })
add('terminal_list', {}, {}, { noAgent: true })

let n = 0
for (const c of cases) {
  const config = c.config ?? {}
  const { ctx, agent } = await setup(config, c.jobs === true)
  log = []; script = { ...c.script }; pending.length = 0
  const controller = new AbortController()
  if (script.abortDuring) script.abortDuring = controller
  const result = await executeToolFixture(ctx, { signal: controller.signal, callId: `call-${++n}`, name: c.name, arguments: c.args, ...c.noAgent ? {} : { agent } })
  await Promise.all(pending)
  out.calls.push({ name: c.name, args: c.args === undefined ? null : c.args, config, jobs: c.jobs === true, noAgent: c.noAgent === true,
    script: Object.fromEntries(Object.entries(c.script).map(([k, v]) => [k, v instanceof Error ? { error: v.message, name: v.name } : v === true ? true : v])),
    callId: `call-${n}`, isError: result.isError, content: result.content, info: result.error?.info ?? null, value: result.value === undefined ? null : result.value, log })
  await ctx.fiber?.dispose?.()
}
writeFileSync(process.argv[2], JSON.stringify(out, null, 1))
console.log(process.version, out.calls.length)
