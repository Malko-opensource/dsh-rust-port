// Records the ORIGINAL session-reference behaviour (src copy with the typert
// base and one parameter property stripped) for the Rust port's tests.
import { writeFileSync } from 'node:fs'
const M = await import('./src/index.ts')
const { compactCheckpointSource } = await import('@deepseek-ai/dsh-compaction')
const { createUserMessage, LlmError } = await import('@deepseek-ai/dsh-llm')

const out = { uri: [], parse: [], prepare: [] }
const err = e => ({ code: e.code ?? null, name: e.name, message: e.message })

// --- URI ---
for (const id of ['plain', 'unicode/引号"/slash\\/line\n', 'a]b\\c', '😀', '']) {
  const uri = M.encodeSessionReferenceUri(id)
  out.uri.push({ id, uri, mention: M.formatSessionReferenceMention({ sessionId: id }), labelled: M.formatSessionReferenceMention({ sessionId: id, label: '源]会话\\x' }), decoded: M.decodeSessionReferenceUri(uri) })
}
const u = M.encodeSessionReferenceUri('unicode/引号"/slash\\/line\n')
const texts = [
  `compare ${M.formatSessionReferenceMention({ sessionId: 'unicode/引号"/slash\\/line\n', label: '源]会话' })} and ${u}`,
  `see ${u}. and \`${u}\``,
  'what is a dsh-session: URI?', 'see dsh-session:%%%', 'see dsh-session:IiJ', '@[bad](dsh-session:%%%)',
  `dsh-session:${Buffer.from(JSON.stringify({ id: 'x' })).toString('base64url')}`,
  `@[multi\nline](${M.encodeSessionReferenceUri('s1')}) x@[a\\]b](${M.encodeSessionReferenceUri('s2')})y`,
  `@[](${M.encodeSessionReferenceUri('s3')})`, `@[x](dsh-session:)`, `@[\\\n](${M.encodeSessionReferenceUri('s4')})`,
  `${M.encodeSessionReferenceUri('s5')}${M.encodeSessionReferenceUri('s6')}`,
  'https://example.test', `dsh-session:${Buffer.from('"x"').toString('base64')}`,
]
for (const text of texts) {
  try { out.parse.push({ text, result: M.parseSessionReferenceText(text) }) } catch (e) { out.parse.push({ text, error: err(e) }) }
}
for (const uri of ['https://example.test', 'dsh-session:IiJ', 'dsh-session:Ing']) {
  try { out.parse.push({ decode: uri, result: M.decodeSessionReferenceUri(uri) }) } catch (e) { out.parse.push({ decode: uri, error: err(e) }) }
}

// --- prepare through the pre-step listener ---
let seq = 0
const user = (text, kind = 'user') => ({ type: 'user/message', seq: seq++, data: { role: 'user', id: 'u' + seq, content: [{ type: 'text', text }], source: { kind } } })
const userBlocks = (content, source) => ({ type: 'user/message', seq: seq++, data: { role: 'user', id: 'u' + seq, content, source } })
const assistant = content => ({ type: 'assistant/message', seq: seq++, data: { turn: 1, step: 1, stream: [], message: { role: 'assistant', id: 'a' + seq, content, source: { kind: 'model', provider: 'mock', model: 'mock' } } } })
const other = type => ({ type, seq: seq++, data: { turn: 1, step: 1, message: { role: 'x', content: [{ type: 'text', text: type + ' secret' }] } } })
const surface = (id, events, extra = {}) => ({ session: { id, cwd: extra.cwd ?? '/w/' + id, version: extra.version ?? 4, createdAt: 1 }, inheritedEventCount: 0, capturedThroughSeq: events.length === 0 ? null : events.at(-1).seq, events })

function conversation() {
  seq = 0
  return [
    other('system/message'),
    userBlocks([{ type: 'text', text: '<compacted-summary>checkpoint</compacted-summary>' }], compactCheckpointSource('conversation')),
    user('recent user'), user('workspace secret', 'workspace'), user('human steer'), user('plugin steer', 'test'),
    other('tool/result'), other('developer/message'),
    assistant([{ type: 'reasoning', text: 'private reasoning' }, { type: 'text', text: 'visible answer' }, { type: 'text', text: 'second <block>' }]),
    userBlocks([{ type: 'reasoning', text: 'empty projected user' }], { kind: 'user' }),
    assistant([{ type: 'reasoning', text: 'empty projected assistant' }]),
    userBlocks([{ type: 'text', text: 'a' }, { type: 'image', data: 'x' }, { type: 'text', text: 'b' }], { kind: 'user' }),
  ]
}
const texted = texts => { seq = 0; return texts.map(t => user(t)) }

async function run(name, { config = {}, surfaces, store = 'recording', saveFails = false, llm, messages, agentId = 'target', reject = false, route = { provider: 'seed', model: 'seed' } }) {
  const listeners = []
  const saves = []
  const services = {}
  if (store === 'recording') services.spillStore = { async saveText(input) {
    saves.push(input)
    if (saveFails) throw new Error('disk full')
    return { locator: `memory:${input.suggestedName}`, bytes: Buffer.byteLength(input.content), retrievalHint: 'Read the captured transcript.' }
  } }
  if (llm !== undefined) services.llm = llm
  const reads = []
  const ctx = {
    on(_name, listener) { listeners.push(listener); return () => {} },
    get(n) { return services[n] },
    sessionQuery: { async readSurface(id) { reads.push(id); if (!(id in surfaces)) throw new Error(`session ${id} not found`); return structuredClone(surfaces[id]) } },
  }
  const record = { name, config, surfaces, store, saveFails, messages, agentId, reject, route }
  try { new M.SessionReferenceResolver(ctx, config) } catch (e) { out.prepare.push({ ...record, error: err(e) }); return }
  const agent = { id: agentId, session: { id: agentId, header: { cwd: '/w/target' } } }
  try {
    const decision = await listeners[0]({ agent, messages, modelSelection: route, signal: new AbortController().signal, turn: 1, step: 1 },
      async () => reject ? { kind: 'reject', reason: 'no' } : { kind: 'enter', messages })
    out.prepare.push({ ...record, reads, saves, decision })
  } catch (e) { out.prepare.push({ ...record, reads, saves, error: err(e) }) }
}

const mention = (id, label) => M.formatSessionReferenceMention(label === undefined ? { sessionId: id } : { sessionId: id, label })
const ask = (text, kind = 'user') => ({ role: 'user', id: 'q', content: [{ type: 'text', text }, { type: 'image', data: 'img' }], source: { kind } })

await run('intact', { surfaces: { source: surface('source', texted(['complete fact'])) }, messages: [ask(`look at ${mention('source')} please`)] })
for (const [n, t, b] of [
  ['huge single message', ['head\n' + '界😀'.repeat(2000) + '\ntail'], 360],
  ['whole dropped messages', ['old ' + '界'.repeat(300), 'new fact'], 180],
  ['tiny preview', ['😀'.repeat(300)], 140],
  ['escaped controls', [String.fromCharCode(0, 10, 13, 9, 34, 92, 60).repeat(100)], 180],
]) await run(n, { config: { maxReferenceBytes: b }, surfaces: { source: surface('source', texted(t)) }, messages: [ask(mention('source', 'Src <label>'))] })
await run('three with one intact', { config: { maxReferenceBytes: 180 }, surfaces: Object.fromEntries(['one', 'two', 'three'].map((id, i) => [id, surface(id, texted([i === 1 ? 'intact' : 'large'.repeat(300)]))])), messages: [ask(`${mention('one')} ${mention('two')} ${mention('three')}`)] })
await run('storage missing', { store: 'none', config: { maxReferenceBytes: 180 }, surfaces: { source: surface('source', texted(['界'.repeat(500)])) }, messages: [ask(mention('source'))] })
await run('storage failure', { saveFails: true, config: { maxReferenceBytes: 180 }, surfaces: { source: surface('source', texted(['界'.repeat(500)])) }, messages: [ask(mention('source'))] })
await run('conversation projection', { surfaces: { source: surface('source', conversation(), { cwd: null, version: 3 }) }, messages: [ask(mention('source'))] })
await run('conversation at 240', { config: { maxReferenceBytes: 240 }, surfaces: { source: surface('source', conversation()) }, messages: [ask(mention('source'))] })
await run('empty surface', { surfaces: { source: surface('source', []) }, messages: [ask(mention('source'))] })
await run('dedupe', { surfaces: { a: surface('a', texted(['A'])) }, messages: [ask(`${mention('a', 'first')} ${mention('a', 'second')}`)] })
await run('too many', { config: { maxReferences: 2 }, surfaces: {}, messages: [ask(`${mention('a')} ${mention('b')} ${mention('c')}`)] })
await run('self', { surfaces: {}, messages: [ask(mention('target'))] })
await run('read failure', { surfaces: {}, messages: [ask(mention('missing'))] })
await run('cannot fit', { config: { maxReferenceBytes: 20 }, surfaces: { source: surface('source', texted(['x'])) }, messages: [ask(mention('source'))] })
await run('non-user and plain messages', { surfaces: { a: surface('a', texted(['A'])) }, messages: [ask('no mention'), ask(mention('a'), 'test'), ask(`two ${mention('a')}`), ask(`again ${mention('a')}`)] })
await run('rejected', { reject: true, surfaces: {}, messages: [ask(mention('a'))] })
await run('malformed mention', { surfaces: {}, messages: [ask('see dsh-session:IiJ')] })
await run('llm context window', { llm: { async resolveModelInfo() { return { context: { contextWindow: 1000 } } } }, config: {}, surfaces: { source: surface('source', texted(['y'.repeat(70000)])) }, messages: [ask(mention('source'))] })
await run('llm large window', { llm: { async resolveModelInfo() { return { context: { contextWindow: 100000 } } } }, config: { referenceContextFraction: 0.5 }, surfaces: { source: surface('source', texted(['y'.repeat(70000)])) }, messages: [ask(mention('source'))] })
await run('llm no adapter', { llm: { async resolveModelInfo() { throw new LlmError('no adapter', 'NO_ADAPTER') } }, surfaces: { source: surface('source', texted(['y'.repeat(70000)])) }, messages: [ask(mention('source'))] })
await run('llm other error', { llm: { async resolveModelInfo() { throw new LlmError('boom', 'PROVIDER') } }, surfaces: { source: surface('source', texted(['y'])) }, messages: [ask(mention('source'))] })
for (const config of [{ maxReferences: 4 }, { maxReferences: 0 }, { candidateLimit: 1.5 }, { maxReferenceBytes: -1 }, { referenceContextFraction: 1.1 }, { referenceContextFraction: NaN }]) {
  await run('config', { config, surfaces: {}, messages: [] })
}
writeFileSync(process.argv[2], JSON.stringify(out, null, 1))
console.log(out.prepare.map(p => `${p.name}: ${p.error ? 'ERR ' + p.error.message : p.decision?.kind + ' ' + (p.decision?.messages?.length) + ' saves=' + p.saves.length}`).join('\n'))
