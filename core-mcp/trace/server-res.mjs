import { McpServer } from '../../original-841f76d/node_modules/.pnpm/@modelcontextprotocol+server@2.2.0/node_modules/@modelcontextprotocol/server/dist/index.mjs'
import { serveStdio } from '../../original-841f76d/node_modules/.pnpm/@modelcontextprotocol+server@2.2.0/node_modules/@modelcontextprotocol/server/dist/stdio.mjs'
serveStdio(() => {
  const s = new McpServer({ name: 'fixture-server', version: '1.0.0' }, { capabilities: { resources: {} } })
  s.registerResource('note', 'mem://note', {}, async uri => ({ contents: [{ uri: uri.href, text: 'hello' }] }))
  return s
})
