// Records what the `ws` client the gateway worker uses (ws 8.21.3, src/owner-gateway/worker.ts)
// emits against a scripted raw TCP server, for the Rust Relay socket (relay_socket.rs). The Rust
// test runs the same server script with its own raw server and compares the client events and the
// frames the server received. Run from packages/experimental/liveshare:
//   OUT_DIR=... node tests/rust-port/record-relay-socket.mjs
import { createHash } from 'node:crypto'
import { writeFileSync } from 'node:fs'
import { createServer } from 'node:net'
import { WebSocket } from 'ws'

const GUID = '258EAFA5-E914-47DA-95CA-C5AB0DC85B11'

const scenarios = [
  { name: 'open, text, server close', server: [['respond', 101], ['text', 'hello'], ['close', 1000, 'bye'], ['expect', 1], ['end']] },
  { name: 'headers and path', headers: { authorization: 'Bearer t', 'x-liveshare-owner-credential': 'cred' }, server: [['respond', 101], ['close', 1001, ''], ['expect', 1], ['end']] },
  { name: 'refused 401', server: [['respond', 401]], onUnexpected: [['terminate']] },
  { name: 'refused 503', server: [['respond', 503]], onUnexpected: [['terminate']] },
  { name: 'bad accept', server: [['badAccept']] },
  { name: 'terminate while connecting', server: [['delay', 300], ['respond', 101]], atStart: [200, ['terminate']] },
  { name: 'close while connecting', server: [['delay', 300], ['respond', 101]], atStart: [200, ['close', 1000, 'share removed']] },
  { name: 'client close handshake', server: [['respond', 101], ['expect', 1], ['close', 1000, 'ok'], ['end']], onOpen: [['close', 1000, 'share removed']] },
  { name: 'client send and ping', server: [['respond', 101], ['expect', 2], ['pong', 'p'], ['text', 'after'], ['close', 1000, ''], ['expect', 3], ['end']], onOpen: [['send', '{"a":1}'], ['ping', '']] },
  { name: 'server ping gets a pong', server: [['respond', 101], ['ping', 'xy'], ['expect', 1], ['close', 1000, ''], ['expect', 2], ['end']] },
  { name: 'fragmented text and binary', server: [['respond', 101], ['fragments', ['ab', 'cd']], ['binary', 'ff00'], ['close', 1000, ''], ['expect', 1], ['end']] },
  { name: 'close without code', server: [['respond', 101], ['frame', '8800'], ['expect', 1], ['end']] },
  { name: 'tcp drop', server: [['respond', 101], ['text', 'x'], ['destroy']] },
  { name: 'terminate when open', server: [['respond', 101], ['text', 'x']], onMessage: [['terminate']] },
  { name: 'masked server frame', server: [['respond', 101], ['frame', '818400000000616263'], ['expect', 1], ['end']] },
  { name: 'invalid utf-8', server: [['respond', 101], ['frame', '8102c328'], ['expect', 1], ['end']] },
  { name: 'reserved opcode', server: [['respond', 101], ['frame', '8300'], ['expect', 1], ['end']] },
  { name: 'close then data ignored', server: [['respond', 101], ['close', 4000, 'custom'], ['text', 'late'], ['expect', 1], ['end']] },
  { name: 'too many fragments', server: [['respond', 101], ['manyFragments', 16385], ['expect', 1], ['end']] },
  { name: 'many fragments under the cap', server: [['respond', 101], ['manyFragments', 16384], ['close', 1000, ''], ['expect', 1], ['end']] },
  { name: 'protocol error half-closes', server: [['respond', 101], ['frame', '8300'], ['expect', 1], ['expectEnd', 2000], ['end']] },
  { name: 'ping while closing is not answered', server: [['respond', 101], ['expect', 1], ['ping', 'z'], ['delay', 200], ['close', 1000, ''], ['end']], onOpen: [['close', 1000, 'bye']] },
]

function frame(opcode, payload, fin = true) {
  const head = [(fin ? 0x80 : 0) | opcode]
  if (payload.length < 126) head.push(payload.length)
  else head.push(126, payload.length >> 8, payload.length & 255)
  return Buffer.concat([Buffer.from(head), payload])
}

function closePayload(code, reason) {
  if (code === null) return Buffer.alloc(0)
  const b = Buffer.alloc(2)
  b.writeUInt16BE(code)
  return Buffer.concat([b, Buffer.from(reason)])
}

/** Decode masked client frames from `buffer`; returns [frames, rest]. */
function decode(buffer) {
  const frames = []
  let at = 0
  for (;;) {
    if (buffer.length - at < 2) break
    const b0 = buffer[at], b1 = buffer[at + 1]
    let len = b1 & 127, off = at + 2
    if (len === 126) { if (buffer.length - off < 2) break; len = buffer.readUInt16BE(off); off += 2 }
    else if (len === 127) { if (buffer.length - off < 8) break; len = Number(buffer.readBigUInt64BE(off)); off += 8 }
    const masked = (b1 & 128) !== 0
    const mask = masked ? buffer.subarray(off, off + 4) : Buffer.alloc(4)
    if (masked) off += 4
    if (buffer.length - off < len) break
    const payload = Buffer.from(buffer.subarray(off, off + len))
    for (let i = 0; i < payload.length; i++) payload[i] ^= mask[i % 4]
    frames.push({ fin: (b0 & 128) !== 0, opcode: b0 & 15, masked, payload: payload.toString('hex') })
    at = off + len
  }
  return [frames, buffer.subarray(at)]
}

async function run(scenario) {
  const received = []
  const request = {}
  const events = []
  let done
  const finished = new Promise(resolve => { done = resolve })
  const server = createServer((socket) => {
    let buffer = Buffer.alloc(0)
    let handshakeDone = false
    let waiter
    let ended = false
    let onEnd
    socket.on('end', () => { ended = true; onEnd?.() })
    socket.on('error', () => {})
    socket.on('data', async (chunk) => {
      buffer = Buffer.concat([buffer, chunk])
      if (!handshakeDone) {
        const end = buffer.indexOf('\r\n\r\n')
        if (end < 0) return
        const head = buffer.subarray(0, end).toString('latin1').split('\r\n')
        buffer = buffer.subarray(end + 4)
        handshakeDone = true
        request.line = head[0]
        const headers = Object.fromEntries(head.slice(1).map(l => [l.slice(0, l.indexOf(':')).toLowerCase(), l.slice(l.indexOf(':') + 1).trim()]))
        request.authorization = headers.authorization ?? null
        request.credential = headers['x-liveshare-owner-credential'] ?? null
        request.upgrade = headers.upgrade ?? null
        request.version = headers['sec-websocket-version'] ?? null
        void script(socket, headers['sec-websocket-key'])
      }
      const [frames, rest] = decode(buffer)
      buffer = rest
      received.push(...frames)
      waiter?.()
    })
    const until = (n) => new Promise((resolve) => {
      const check = () => { if (received.length >= n) { waiter = undefined; resolve() } }
      waiter = check
      check()
    })
    async function script(socket, key) {
      for (const [kind, a, b] of scenario.server) {
        if (kind === 'respond') {
          if (a === 101) {
            const accept = createHash('sha1').update(key + GUID).digest('base64')
            socket.write(`HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: ${accept}\r\n\r\n`)
          } else {
            socket.write(`HTTP/1.1 ${String(a)} Refused\r\ncontent-length: 0\r\nconnection: close\r\n\r\n`)
          }
        } else if (kind === 'badAccept') {
          socket.write('HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: AAAAAAAAAAAAAAAAAAAAAAAAAAA=\r\n\r\n')
        } else if (kind === 'delay') await new Promise(r => setTimeout(r, a))
        else if (kind === 'text') socket.write(frame(1, Buffer.from(a)))
        else if (kind === 'binary') socket.write(frame(2, Buffer.from(a, 'hex')))
        else if (kind === 'ping') socket.write(frame(9, Buffer.from(a)))
        else if (kind === 'pong') socket.write(frame(10, Buffer.from(a)))
        else if (kind === 'close') socket.write(frame(8, closePayload(a, b)))
        else if (kind === 'frame') socket.write(Buffer.from(a, 'hex'))
        else if (kind === 'fragments') {
          a.forEach((part, i) => { socket.write(frame(i === 0 ? 1 : 0, Buffer.from(part), i === a.length - 1)) })
        } else if (kind === 'expect') await Promise.race([until(a), new Promise(r => setTimeout(r, 2000))])
        else if (kind === 'manyFragments') {
          // `a` text frames without FIN: the first opens the message, the rest continue it.
          const parts = [frame(1, Buffer.from('a'), false)]
          for (let i = 1; i < a; i++) parts.push(frame(0, Buffer.alloc(0), false))
          socket.write(Buffer.concat(parts))
        } else if (kind === 'expectEnd') {
          await Promise.race([new Promise(r => { if (ended) r(); else onEnd = r }), new Promise(r => setTimeout(r, a))])
          received.push({ fin: true, opcode: -1, masked: false, payload: ended ? 'ended' : 'open' })
        } else if (kind === 'end') socket.end()
        else if (kind === 'destroy') socket.destroy()
      }
    }
  })
  await new Promise(r => server.listen(0, '127.0.0.1', r))
  const port = server.address().port
  const ws = new WebSocket(`ws://127.0.0.1:${String(port)}/__tunnel_gateway__?shareId=s&x=%E2%9C%93`, { headers: scenario.headers ?? {} })
  const act = (actions) => {
    for (const [kind, a, b] of actions) {
      if (kind === 'send') ws.send(a)
      else if (kind === 'ping') ws.ping(a)
      else if (kind === 'close') ws.close(a, b)
      else if (kind === 'terminate') ws.terminate()
    }
  }
  ws.on('open', () => { events.push(['open']); if (scenario.onOpen) act(scenario.onOpen) })
  let first = true
  ws.on('message', (data, isBinary) => {
    events.push(['message', Buffer.from(data).toString('hex'), isBinary])
    if (first && scenario.onMessage) { first = false; act(scenario.onMessage) }
  })
  ws.on('pong', (data) => { events.push(['pong', Buffer.from(data).toString('hex')]) })
  ws.on('error', (error) => { events.push(['error', error.message]) })
  ws.on('unexpected-response', (_req, res) => { events.push(['unexpected-response', res.statusCode]); act(scenario.onUnexpected ?? []) })
  ws.on('close', (code, reason) => { events.push(['close', code, reason.toString()]); setTimeout(done, 100) })
  if (scenario.atStart) setTimeout(() => { act(scenario.atStart.slice(1)) }, scenario.atStart[0])
  await Promise.race([finished, new Promise(r => setTimeout(r, 40_000))])
  server.close()
  return { ...scenario, events, received: received.map(f => [f.opcode, f.fin, f.masked, f.payload]), request }
}

const out = []
for (const scenario of scenarios) out.push(await run(scenario))
writeFileSync(`${process.env.OUT_DIR}/relay_socket.json`, JSON.stringify(out, null, 1))
for (const r of out) console.log(r.name, JSON.stringify(r.events), JSON.stringify(r.received.map(f => f[0])))
process.exit(0)
