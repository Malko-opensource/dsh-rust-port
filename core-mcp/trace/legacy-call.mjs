import { client as C, stdio as S } from './paths.mjs'
const { Client } = await import(C); const { StdioClientTransport } = await import(S)
const client = new Client({ name: 'c', version: '1' }, { capabilities: {}, versionNegotiation: { mode: 'auto' } })
await client.connect(new StdioClientTransport({ command: 'node', args: ['legacy-call-server.mjs'], env: { PATH: process.env.PATH }, cwd: '' }))
for (const n of ['a', 'b', 'c', 'd', 'e', 'f', 'g']) {
  try { console.log(n, JSON.stringify(await client.callTool({ name: n, arguments: {} }))) } catch (e) { console.log(n, 'ERR', e.name, e.code, e.message.slice(0, 300)) }
}
await client.close()
