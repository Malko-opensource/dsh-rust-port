import { createInterface } from 'node:readline'
const out = m => process.stdout.write(JSON.stringify(m) + '\n')
createInterface({ input: process.stdin }).on('line', (line) => {
  const r = JSON.parse(line)
  if (r.id === undefined) return
  if (r.method === 'server/discover') return out({ jsonrpc: '2.0', id: r.id, error: { code: -32601, message: 'Method not found' } })
  if (r.method === 'initialize') return out({ jsonrpc: '2.0', id: r.id, result: { protocolVersion: r.params.protocolVersion, capabilities: { tools: { listChanged: true } }, serverInfo: { name: 'legacy', version: '2' }, instructions: 'legacy hint' } })
  if (r.method === 'tools/list') {
    if (r.params?.cursor === undefined) return out({ jsonrpc: '2.0', id: r.id, result: { tools: [{ name: 'a', inputSchema: { type: 'object' } }], nextCursor: 'p2' } })
    return out({ jsonrpc: '2.0', id: r.id, result: { tools: [{ name: 'b', inputSchema: { type: 'object' } }] } })
  }
  if (r.method === 'tools/call') return out({ jsonrpc: '2.0', id: r.id, error: { code: -32602, message: 'bad args', data: { x: 1 } } })
  if (r.method === 'ping') return out({ jsonrpc: '2.0', id: r.id, result: {} })
  out({ jsonrpc: '2.0', id: r.id, error: { code: -32601, message: 'nope' } })
})
