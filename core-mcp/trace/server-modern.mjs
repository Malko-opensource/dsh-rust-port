import { McpServer } from '/Volumes/Backup/dsh-rust-port-checks/original-841f76d/node_modules/.pnpm/@modelcontextprotocol+server@2.2.0/node_modules/@modelcontextprotocol/server/dist/index.mjs'
import { serveStdio } from '/Volumes/Backup/dsh-rust-port-checks/original-841f76d/node_modules/.pnpm/@modelcontextprotocol+server@2.2.0/node_modules/@modelcontextprotocol/server/dist/stdio.mjs'
import { z } from '/Volumes/Backup/dsh-rust-port-checks/original-841f76d/node_modules/.pnpm/@modelcontextprotocol+server@2.2.0/node_modules/zod/index.js'
serveStdio(() => {
  const s = new McpServer({ name: 'fixture-server', version: '1.0.0' }, { capabilities: { tools: { listChanged: true } }, instructions: 'Use add.' })
  s.registerTool('add', { description: 'Adds two numbers.', inputSchema: z.object({ a: z.number(), b: z.number() }) }, async a => ({ content: [{ type: 'text', text: String(a.a + a.b) }] }))
  s.registerTool('slow', { description: 'slow', inputSchema: z.object({}) }, async (_a, ctx) => { await new Promise(r => setTimeout(r, 3000)); return { content: [{ type: 'text', text: 'done' }] } })
  return s
})
