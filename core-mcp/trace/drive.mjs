import { client as C, stdio as S } from './paths.mjs'
const { Client } = await import(C); const { StdioClientTransport } = await import(S)
const [log, server] = process.argv.slice(2)
const client = new Client({ name: 'dsh-mcp-client', version: '0.0.1' }, { capabilities: {}, versionNegotiation: { mode: 'auto' },
  listChanged: { tools: { autoRefresh: false, debounceMs: 0, onChanged: () => console.error('changed') } } })
const t = new StdioClientTransport({ command: 'node', args: ['proxy.mjs', log, 'node', server], env: { PATH: process.env.PATH }, cwd: '' })
await client.connect(t, { timeout: 30000 })
console.error('version', client.getServerVersion(), 'instr', client.getInstructions(), 'caps', JSON.stringify(client.getServerCapabilities()))
const tools = await client.listTools(undefined, { cacheMode: 'refresh' })
console.error(JSON.stringify(tools))
console.error(JSON.stringify(await client.callTool({ name: 'add', arguments: { a: 1, b: 2 } }, { timeout: 5000 })))
const ac = new AbortController(); setTimeout(() => ac.abort(new Error('stop')), 300)
try { await client.callTool({ name: 'slow', arguments: {} }, { signal: ac.signal, timeout: 5000 }) } catch (e) { console.error('abort:', e.name, e.code, e.message) }
try { await client.callTool({ name: 'slow', arguments: {} }, { timeout: 200 }) } catch (e) { console.error('timeout:', e.name, e.code, e.message) }
await client.ping({ timeout: 1000 })
await client.close()
