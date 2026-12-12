import { client as C, stdio as S } from './paths.mjs'
const { Client } = await import(C); const { StdioClientTransport } = await import(S)
const [log, server] = process.argv.slice(2)
const client = new Client({ name: 'dsh-mcp-client', version: '0.0.1' }, { capabilities: {}, versionNegotiation: { mode: 'auto' },
  listChanged: { tools: { autoRefresh: false, debounceMs: 0, onChanged: () => console.error('changed') } } })
const t = new StdioClientTransport({ command: 'node', args: ['proxy.mjs', log, 'node', server], env: { PATH: process.env.PATH }, cwd: '' })
await client.connect(t, { timeout: 30000 })
const tools = await client.listTools(undefined, { cacheMode: 'refresh' })
for (const [n, a] of [['add', { a: 2, b: 3 }], ['greet', { name: 'World' }], ['fail', {}], ['image', {}], ['admin.reset', {}], ['add', { a: 'x' }], ['nope', {}]]) {
  try { console.error(n, JSON.stringify(await client.callTool({ name: n, arguments: a }, { timeout: 5000 }))) } catch (e) { console.error(n, 'ERR', e.name, e.code, e.message) }
}
await client.close()
