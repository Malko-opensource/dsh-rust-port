import readline from 'node:readline'
const bodies = { a: { toolResult: 'x' }, b: { task: {} }, c: { content: [], toolResult: 1 }, d: {}, e: { inputRequests: {} }, f: { requestState: 's', content: [] }, g: { extra: 1 } }
const rl = readline.createInterface({ input: process.stdin })
const send = m => process.stdout.write(JSON.stringify(m) + '\n')
rl.on('line', line => {
  const m = JSON.parse(line)
  if (m.id === undefined) return
  if (m.method === 'server/discover') return send({ jsonrpc: '2.0', id: m.id, error: { code: -32601, message: 'Method not found' } })
  if (m.method === 'initialize') return send({ jsonrpc: '2.0', id: m.id, result: { protocolVersion: '2025-11-25', capabilities: { tools: {} }, serverInfo: { name: 's', version: '1' } } })
  if (m.method === 'tools/call') return send({ jsonrpc: '2.0', id: m.id, result: bodies[m.params.name] })
  send({ jsonrpc: '2.0', id: m.id, result: {} })
})
