import { client as C, stdio as S } from './paths.mjs'
const { Client } = await import(C); const { StdioClientTransport } = await import(S)
const client = new Client({ name: 'dsh-mcp-client', version: '0.0.1' }, { capabilities: {}, versionNegotiation: { mode: 'auto' } })
const t = new StdioClientTransport({ command: 'node', args: ['proxy.mjs', 'res.log', 'node', 'server-res.mjs'], env: { PATH: process.env.PATH }, cwd: '' })
await client.connect(t, { timeout: 30000 })
console.log(JSON.stringify(await client.listResources()))
console.log(JSON.stringify(await client.readResource({ uri: 'mem://note' })))
await client.close()
