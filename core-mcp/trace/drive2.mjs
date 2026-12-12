import { client as C, stdio as S } from './paths.mjs'
const { Client } = await import(C); const { StdioClientTransport } = await import(S)
const [log, server] = process.argv.slice(2)
const client = new Client({ name: 'dsh-mcp-client', version: '0.0.1' }, { capabilities: {}, versionNegotiation: { mode: 'auto' },
  listChanged: { tools: { autoRefresh: false, debounceMs: 0, onChanged: () => console.error('changed') } } })
const t = new StdioClientTransport({ command: 'node', args: ['proxy.mjs', log, 'node', server], env: { PATH: process.env.PATH }, cwd: '' })
await client.connect(t, { timeout: 30000 })
console.error('version', client.getServerVersion(), 'instr', client.getInstructions())
console.error(JSON.stringify(await client.listTools(undefined, { cacheMode: 'refresh' })))
try { await client.callTool({ name: 'a', arguments: {} }) } catch (e) { console.error('err:', e.name, e.code, JSON.stringify(e.message), JSON.stringify(e.data), String(e)) }
await client.ping({ timeout: 1000 })
try { await client.listResources() } catch (e) { console.error('res:', e.name, e.code, e.message) }
await client.close()
